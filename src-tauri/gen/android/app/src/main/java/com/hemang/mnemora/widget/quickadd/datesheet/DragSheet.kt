package com.hemang.mnemora.widget.quickadd.datesheet

import android.animation.ValueAnimator
import android.annotation.SuppressLint
import android.graphics.drawable.GradientDrawable
import android.view.Gravity
import android.view.MotionEvent
import android.view.VelocityTracker
import android.view.View
import android.view.ViewConfiguration
import android.view.ViewGroup
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.animation.DecelerateInterpolator
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.core.view.OneShotPreDrawListener
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.quickadd.ScreenEdges
import com.hemang.mnemora.widget.quickadd.Ui

/**
 * The app's phone Sheet: a bottom sheet the finger moves ([SheetMotion]). It slides up to its
 * opening height, follows the finger to full, and past full the same drag scrolls its content.
 * A grab handle stays on top, a [footer] stays at the bottom above the keyboard and drops with the
 * sheet as it closes, and a tap above the sheet or a pull down closes it.
 */
@SuppressLint("ViewConstructor")
class DragSheet(
    private val ui: Ui,
    private val footer: View?,
    /** Dims what is behind. Off for the Date sheet, which opens over the card's own dim. */
    private val dimmed: Boolean,
    private val onDismiss: () -> Unit,
) : FrameLayout(ui.context) {
    /** Never taller than its opening height, as a menu or a picker. */
    var fitsContent = false

    /** A finger that starts on the footer is the footer's, not the sheet's (a composer scrolls). */
    var footerDrags = true

    val content = LinearLayout(ui.context).apply { orientation = LinearLayout.VERTICAL }
    private val scroll = ScrollView(ui.context).apply {
        isVerticalScrollBarEnabled = false
        overScrollMode = View.OVER_SCROLL_NEVER
        clipToPadding = false
        addView(content)
    }
    private val dim = View(ui.context).apply { setBackgroundColor(if (dimmed) ui.palette.scrim else 0) }
    private val panel = FrameLayout(ui.context)

    /** Painted behind the navigation bar or keyboard, which the panel stops above. */
    private val below = View(ui.context).apply { setBackgroundColor(ui.palette.pop) }

    /** What sticks under the grab handle once the content has scrolled that far. */
    val pinned = FrameLayout(ui.context)

    /** Told whenever the content has scrolled or been laid out again. */
    var onScrolled: () -> Unit = {}

    /** How tall the grab handle's strip is. */
    val gripHeight = ui.dp(GRIP)

    private val slop = ViewConfiguration.get(ui.context).scaledTouchSlop
    private var edges = ScreenEdges(0, 0, false)
    private var openH = 0f
    private var v = 0f

    /** Where the sheet last came to rest: what it goes back to when the keyboard changes the room. */
    private var rest = SheetMotion.Stop.OPEN
    private var opened = false
    private var closing = false
    private var slide: ValueAnimator? = null

    /** What [reveal] keeps in view, until the next touch. */
    private var sought: View? = null

    /** Sliding up for the first time: opaque, so what is under it does not show through. */
    private var rising = false

    /** The share of the opening height it starts at, fading in; 0 slides up from below, opaque. */
    private var fadeFrom = 0f

    /** How tall it opens, kept to work out again when the screen's size changes. */
    private var openHeightOf: (Float) -> Float = { it }

    /** With the keyboard up, what runs under the footer fades out instead of being sliced by it. */
    private val fade = View(ui.context).apply {
        background = GradientDrawable(
            GradientDrawable.Orientation.TOP_BOTTOM,
            intArrayOf(Palette.withAlpha(ui.palette.pop, 0f), ui.palette.pop),
        )
        visibility = GONE
    }

    private var downX = 0f
    private var downY = 0f
    private var lastY = 0f
    private var startV = 0f
    private var dragging = false
    private var onFooter = false
    private var tracker: VelocityTracker? = null

    init {
        // Taking focus here keeps it off the card's title, which would bring the keyboard up.
        isFocusableInTouchMode = true
        defaultFocusHighlightEnabled = false
        addView(dim, LayoutParams(MATCH_PARENT, MATCH_PARENT))
        val corner = ui.dp(16).toFloat()
        panel.background = GradientDrawable().apply {
            setColor(ui.palette.pop)
            cornerRadii = floatArrayOf(corner, corner, corner, corner, 0f, 0f, 0f, 0f)
        }
        panel.clipToOutline = true
        panel.isClickable = true
        panel.addView(scroll, LayoutParams(MATCH_PARENT, MATCH_PARENT))
        panel.addView(pinned, LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { topMargin = gripHeight })
        val grip = FrameLayout(ui.context).apply { setBackgroundColor(ui.palette.pop) }
        grip.addView(
            View(ui.context).apply { background = ui.round(Palette.withAlpha(ui.palette.ink, 0.2f), 2) },
            LayoutParams(ui.dp(36), ui.dp(4), Gravity.CENTER),
        )
        panel.addView(grip, LayoutParams(MATCH_PARENT, gripHeight))
        content.setPadding(0, gripHeight, 0, 0)
        addView(panel, LayoutParams(MATCH_PARENT, 0, Gravity.BOTTOM))
        addView(below, LayoutParams(MATCH_PARENT, 0, Gravity.BOTTOM))
        addView(fade, LayoutParams(MATCH_PARENT, ui.dp(FADE), Gravity.BOTTOM))
        footer?.let {
            it.isClickable = true
            addView(it, LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.BOTTOM))
            it.addOnLayoutChangeListener { _, _, top, _, bottom, _, oldTop, _, oldBottom ->
                if (bottom - top != oldBottom - oldTop) {
                    post {
                        // The content keeps clear of a footer that grew.
                        if (opened) content.setPadding(0, gripHeight, 0, it.height)
                        place()
                        seek(animate = false)
                    }
                }
            }
        }
        scroll.setOnScrollChangeListener { _, _, _, _, _ ->
            cue()
            onScrolled()
        }
        dim.alpha = 0f
        visibility = INVISIBLE
    }

    val scrollY0: Int get() = scroll.scrollY

    /** The visible screen between the status bar and the keyboard or navigation bar. */
    private val room: Float get() = maxOf(0, height - edges.top - edges.bottom).toFloat()

    /** As tall as the sheet gets. */
    private val full: Float get() = if (fitsContent && openH > 0f) minOf(openH, room) else room

    fun setEdges(next: ScreenEdges) {
        edges = next
        place()
        post {
            if (opened && !closing && !dragging && slide?.isRunning != true) {
                v = SheetMotion.height(rest, geometry())
                apply()
            }
            seek(animate = false)
        }
    }

    /** The content's own scroller never takes a drag away from the sheet. */
    override fun requestDisallowInterceptTouchEvent(disallowIntercept: Boolean) = Unit

    private fun place() {
        if (height == 0) return
        panel.layoutParams = (panel.layoutParams as LayoutParams).apply {
            height = full.toInt()
            bottomMargin = edges.bottom
        }
        below.layoutParams = (below.layoutParams as LayoutParams).apply { height = edges.bottom }
        footer?.let { it.layoutParams = (it.layoutParams as LayoutParams).apply { bottomMargin = edges.bottom } }
        fade.layoutParams = (fade.layoutParams as LayoutParams).apply { bottomMargin = edges.bottom + (footer?.height ?: 0) }
        cue()
    }

    /** The fade over the bottom edge: more runs under it. */
    private fun cue() {
        val more = if (footer != null) edges.keyboardUp else fitsContent && scroll.scrollY < content.height - full.toInt()
        fade.visibility = if (more) VISIBLE else GONE
    }

    /** A rotation: the edges were placed against the old height. */
    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        if (!opened || closing) return
        post {
            place()
            post {
                measureOpenHeight()
                if (!dragging && slide?.isRunning != true) v = SheetMotion.height(rest, geometry())
                apply()
            }
        }
    }

    private fun measureOpenHeight() {
        // Not cut to the room there is now: the keyboard may still be on its way out.
        val tallest = maxOf(0, height - edges.top).toFloat()
        openH = openHeightOf(height.toFloat()).coerceIn(minOf(ui.dp(120).toFloat(), tallest), tallest)
    }

    /**
     * Slides up to [openHeight] (from the screen's height), worked out once the content is laid out
     * and then kept for this opening.
     */
    fun open(fadeFrom: Float = 0f, openHeight: (viewportH: Float) -> Float) {
        this.fadeFrom = fadeFrom
        openHeightOf = openHeight
        // Focus that moves from here on is someone's who is about to type: it is left there.
        val held = rootView.findFocus()
        fun ready() {
            place()
            post {
                content.setPadding(0, gripHeight, 0, footer?.height ?: 0)
                post {
                    measureOpenHeight()
                    rising = true
                    if (fitsContent) place()
                    v = fadeFrom * minOf(openH, full)
                    apply()
                    visibility = VISIBLE
                    opened = true
                    if (rootView.findFocus().let { it == null || it === held }) requestFocus()
                    settle(SheetMotion.Stop.OPEN, OPEN_MS) {
                        rising = false
                        apply()
                        onScrolled()
                        seek(animate = false)
                    }
                }
            }
        }
        if (isLaidOut && height > 0) {
            ready()
        } else {
            addOnLayoutChangeListener(object : OnLayoutChangeListener {
                override fun onLayoutChange(view: View, l: Int, t: Int, r: Int, b: Int, ol: Int, ot: Int, or: Int, ob: Int) {
                    removeOnLayoutChangeListener(this)
                    post { ready() }
                }
            })
        }
    }

    /** Works the opening height out again, once laid out, and moves there. A sheet at full stays full. */
    fun resize() {
        if (!opened || closing) return
        post {
            if (closing) return@post
            measureOpenHeight()
            if (fitsContent) place()
            if (dragging) {
                apply()
            } else {
                settle(rest, SheetMotion.settleMs(SheetMotion.height(rest, geometry()) - v, ui.density)) {
                    rising = false
                    apply()
                    onScrolled()
                }
            }
        }
    }

    fun close(then: () -> Unit) {
        if (closing) return
        closing = true
        rising = false
        val done = {
            (parent as? ViewGroup)?.removeView(this)
            then()
        }
        if (!opened) post { done() } else settle(SheetMotion.Stop.CLOSED, SheetMotion.settleMs(v, ui.density), done)
    }

    fun scrollToTop() = scroll.smoothScrollTo(0, 0)

    /** Back to its opening height, from the top. */
    fun toOpeningHeight() {
        if (!opened || closing || dragging) return
        sought = null
        scroll.scrollTo(0, 0)
        settle(SheetMotion.Stop.OPEN, SheetMotion.settleMs(minOf(openH, full) - v, ui.density)) { onScrolled() }
    }

    /** Slides to [stop], read from the room of each frame: the keyboard leaving mid-way moves it. */
    private fun settle(stop: SheetMotion.Stop, ms: Long, then: () -> Unit) {
        slide?.removeAllListeners()
        slide?.cancel()
        if (stop != SheetMotion.Stop.CLOSED) rest = stop
        val from = v
        slide = ValueAnimator.ofFloat(0f, 1f).apply {
            duration = ms
            interpolator = DecelerateInterpolator()
            addUpdateListener {
                v = from + (SheetMotion.height(stop, geometry()) - from) * it.animatedValue as Float
                apply()
            }
            addListener(object : android.animation.AnimatorListenerAdapter() {
                override fun onAnimationEnd(animation: android.animation.Animator) = then()
            })
            start()
        }
    }

    /** Follows the content to its end, as to a Comment just sent. */
    fun scrollToEnd() {
        // Before the next draw, so what was just added has been laid out.
        OneShotPreDrawListener.add(this) { scroll.smoothScrollTo(0, content.height) }
        invalidate()
    }

    /**
     * Raises the sheet, then scrolls, so [view] in the content shows between what is pinned on top
     * and the footer. It is kept there as the keyboard or the footer changes, until the next touch.
     */
    fun reveal(view: View) {
        sought = view
        seek(animate = true)
    }

    /** Before the next draw, so what has just changed has been laid out. */
    private fun seek(animate: Boolean) {
        if (sought == null) return
        OneShotPreDrawListener.add(this) {
            val view = sought
            if (view != null && view.isAttachedToWindow && opened && !closing && !dragging && !rising) moveTo(view, animate)
        }
        invalidate()
    }

    private fun moveTo(view: View, animate: Boolean) {
        var top = 0
        var at = view
        while (at !== content) {
            top += at.top
            at = at.parent as? View ?: return
        }
        val from = SheetMotion.State(v, scroll.scrollY.toFloat())
        val to = SheetMotion.reveal(
            from,
            top.toFloat(),
            (top + view.height).toFloat(),
            (gripHeight + pinned.height).toFloat(),
            (footer?.height ?: 0).toFloat(),
            geometry(),
        )
        rest = if (to.v >= full) SheetMotion.Stop.FULL else SheetMotion.Stop.OPEN
        slide?.removeAllListeners()
        slide?.cancel()
        fun step(share: Float) {
            v = from.v + (to.v - from.v) * share
            scroll.scrollTo(0, (from.scroll + (to.scroll - from.scroll) * share).toInt())
            apply()
        }
        if (!animate) return step(1f)
        slide = ValueAnimator.ofFloat(0f, 1f).apply {
            duration = SheetMotion.settleMs(maxOf(to.v - from.v, to.scroll - from.scroll), ui.density)
            interpolator = DecelerateInterpolator()
            addUpdateListener { step(it.animatedValue as Float) }
            start()
        }
    }

    private fun apply() {
        val open = minOf(openH, full)
        val shown = (v / maxOf(1f, open)).coerceIn(0f, 1f)
        val entering = if (fadeFrom > 0f) ((shown - fadeFrom) / (1f - fadeFrom)).coerceIn(0f, 1f) else shown
        dim.alpha = if (rising) entering else shown
        panel.translationY = full - v
        val solid = when {
            !rising -> (v / maxOf(1f, open * 0.3f)).coerceIn(0f, 1f)
            fadeFrom > 0f -> entering
            else -> 1f
        }
        panel.alpha = solid
        val drop = maxOf(0f, open - v)
        below.translationY = drop
        below.alpha = solid
        footer?.translationY = drop
        footer?.alpha = solid
        fade.translationY = drop
        fade.alpha = solid
        cue()
    }

    private fun geometry() = SheetMotion.Geometry(minOf(openH, full), full, maxOf(0f, content.height - full))

    override fun onInterceptTouchEvent(event: MotionEvent): Boolean {
        // Its rows are still on screen while it leaves: none may be tapped again.
        if (closing) return true
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                if (!footerDrags && footer != null && event.y >= footer.top + footer.translationY) {
                    dragging = false
                    tracker?.recycle()
                    tracker = null
                    downY = event.y
                    onFooter = true
                    return false
                }
                onFooter = false
                start(event)
                // A finger on a sheet still settling catches it.
                return slide?.isRunning == true
            }
            MotionEvent.ACTION_MOVE -> {
                if (onFooter) return false
                tracker?.addMovement(event)
                val dy = event.y - downY
                if (!dragging && Math.abs(dy) > slop && Math.abs(dy) > Math.abs(event.x - downX)) {
                    dragging = true
                    lastY = event.y
                    return true
                }
            }
        }
        return false
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent): Boolean {
        if (closing) return true
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> start(event)
            MotionEvent.ACTION_MOVE -> {
                tracker?.addMovement(event)
                if (!dragging && Math.abs(event.y - downY) > slop) {
                    dragging = true
                    lastY = event.y
                }
                if (dragging) {
                    val next = SheetMotion.drag(SheetMotion.State(v, scroll.scrollY.toFloat()), event.y - lastY, geometry())
                    lastY = event.y
                    v = next.v
                    scroll.scrollTo(0, next.scroll.toInt())
                    apply()
                }
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> release(event)
        }
        return true
    }

    private fun start(event: MotionEvent) {
        rising = false
        sought = null
        slide?.removeAllListeners()
        slide?.cancel()
        // Stops a fling: the second call within the scroller's own gap aborts what the first began.
        scroll.smoothScrollBy(0, 0)
        scroll.smoothScrollBy(0, 0)
        downX = event.x
        downY = event.y
        lastY = event.y
        startV = v
        dragging = false
        tracker?.recycle()
        tracker = VelocityTracker.obtain().also { it.addMovement(event) }
    }

    private fun release(event: MotionEvent) {
        tracker?.computeCurrentVelocity(1)
        val velocity = tracker?.yVelocity ?: 0f
        tracker?.recycle()
        tracker = null
        // A tap on the dim above the sheet closes it.
        if (!dragging && Math.abs(event.y - downY) <= slop && downY < height - edges.bottom - v && event.actionMasked == MotionEvent.ACTION_UP) {
            onDismiss()
            return
        }
        val g = geometry()
        val stop = SheetMotion.release(v, scroll.scrollY.toFloat(), velocity, startV, g)
        dragging = false
        when (stop) {
            null -> {
                rest = SheetMotion.Stop.FULL
                scroll.fling((-velocity * 1000).toInt())
            }
            SheetMotion.Stop.CLOSED -> onDismiss()
            else -> settle(stop, SheetMotion.settleMs(SheetMotion.height(stop, g) - v, ui.density)) {}
        }
    }

    private companion object {
        const val GRIP = 20
        const val FADE = 28
        const val OPEN_MS = 280L
    }
}
