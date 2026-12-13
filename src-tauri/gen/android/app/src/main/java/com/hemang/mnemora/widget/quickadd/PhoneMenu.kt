package com.hemang.mnemora.widget.quickadd

import android.animation.ValueAnimator
import android.annotation.SuppressLint
import android.graphics.Rect
import android.graphics.drawable.Drawable
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import com.hemang.mnemora.R

/**
 * The app's `PhoneMenu`: a short menu above the chip or row that opened it. It never takes focus,
 * so the keyboard stays up. A clear shield takes any outside tap, swipe or long press, which only
 * closes the menu. It unrolls from the anchor's side and fades out.
 */
class PhoneMenu(private val ui: Ui, private val layer: FrameLayout, private val edges: () -> ScreenEdges) {
    private var shield: View? = null
    private var panel: View? = null
    private var onClosed: (() -> Unit)? = null

    val isOpen: Boolean get() = shield != null

    /** One choice. [tick] is the colour of the tick shown when [checked], where the menu has one. */
    fun row(label: CharSequence, icon: Drawable?, ink: Int, checked: Boolean = false, tick: Int? = null, bold: Boolean = false, onPick: () -> Unit): View =
        ui.oneLine(ui.text(label, 17f, ink, bold)).apply {
            gravity = Gravity.CENTER_VERTICAL
            minHeight = ui.dp(48)
            setPadding(ui.dp(20), ui.dp(4), ui.dp(20), ui.dp(4))
            compoundDrawablePadding = ui.dp(14)
            val check = if (checked && tick != null) ui.icon(R.drawable.qa_check, tick, 16) else null
            setCompoundDrawablesRelative(icon, null, check, null)
            background = ui.pressable(ui.round(0, 0), 0)
            isSelected = checked
            setOnClickListener {
                // Still on screen while it fades: a second tap must not pick again.
                if (!isOpen) return@setOnClickListener
                close()
                onPick()
            }
        }

    fun separator(): View = View(ui.context).apply {
        setBackgroundColor(ui.palette.line)
        layoutParams = LinearLayout.LayoutParams(MATCH_PARENT, maxOf(1, ui.dp(1))).apply {
            setMargins(ui.dp(12), ui.dp(4), ui.dp(12), ui.dp(4))
        }
    }

    /**
     * Opens [rows] for [anchor], hung above [over] (the card) while lining up with the anchor.
     * [width] fixes the menu's width; otherwise it is as wide as its rows, from 208 dp.
     */
    @SuppressLint("ClickableViewAccessibility")
    fun show(anchor: View, over: View?, align: MenuPlacement.Align, rows: List<View>, width: Int? = null, onClose: () -> Unit) {
        dismissNow()
        onClosed = onClose
        val list = LinearLayout(ui.context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, ui.dp(8), 0, ui.dp(8))
            rows.forEach { addView(it, it.layoutParams ?: LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT)) }
        }
        val scroll = ScrollView(ui.context).apply {
            isFocusable = false
            descendantFocusability = ViewGroup.FOCUS_BLOCK_DESCENDANTS
            isVerticalScrollBarEnabled = false
            overScrollMode = View.OVER_SCROLL_NEVER
            background = ui.round(ui.palette.pop, 12, ui.palette.line)
            clipToOutline = true
            elevation = ui.dp(8).toFloat()
            isClickable = true
            addView(list)
        }
        val closer = View(ui.context).apply {
            val held = Runnable { close() }
            setOnTouchListener { v, event ->
                when (event.actionMasked) {
                    MotionEvent.ACTION_DOWN -> v.postDelayed(held, HELD_MS)
                    MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                        v.removeCallbacks(held)
                        close()
                    }
                }
                true
            }
        }
        layer.addView(closer, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))

        val edge = ui.dp(8)
        val at = IntArray(2).also { layer.getLocationInWindow(it) }
        fun boundsOf(view: View) = IntArray(2).let {
            view.getLocationInWindow(it)
            Rect(it[0] - at[0], it[1] - at[1], it[0] - at[0] + view.width, it[1] - at[1] + view.height)
        }
        val from = boundsOf(anchor)
        val placed = MenuPlacement.place(
            top = over?.let { boundsOf(it).top } ?: from.top,
            bottom = from.bottom,
            safeTop = edges().top,
            viewBottom = layer.height - edges().bottom,
            edge = edge,
            gap = ui.dp(4),
            roomy = ui.dp(208),
            min = ui.dp(96),
        )
        list.minimumWidth = width ?: ui.dp(208)
        scroll.measure(
            View.MeasureSpec.makeMeasureSpec(width ?: minOf(ui.dp(336), layer.width - 2 * edge), if (width != null) View.MeasureSpec.EXACTLY else View.MeasureSpec.AT_MOST),
            View.MeasureSpec.makeMeasureSpec(0, View.MeasureSpec.UNSPECIFIED),
        )
        val wide = scroll.measuredWidth
        val tall = minOf(scroll.measuredHeight, placed.maxHeight)
        val top = if (placed.above) (over?.let { boundsOf(it).top } ?: from.top) - ui.dp(4) - tall else from.bottom + ui.dp(4)
        layer.addView(
            scroll,
            FrameLayout.LayoutParams(wide, tall).apply {
                leftMargin = MenuPlacement.left(align, from.left, from.right, wide, layer.width, edge)
                topMargin = top
            },
        )
        shield = closer
        panel = scroll

        // Unroll: the panel is uncovered from the anchor's side over words that stand still.
        ValueAnimator.ofInt(0, tall).apply {
            duration = OPEN_MS
            addUpdateListener {
                val shown = it.animatedValue as Int
                scroll.clipBounds = if (placed.above) Rect(0, tall - shown, wide, tall) else Rect(0, 0, wide, shown)
            }
            start()
        }
        // It opens with the checked row in view.
        scroll.post {
            val checked = rows.firstOrNull { it.isSelected } ?: return@post
            scroll.scrollTo(0, checked.top - (tall - checked.height) / 2)
        }
    }

    fun close() {
        val gone = panel ?: return
        val cover = shield
        panel = null
        shield = null
        layer.removeView(cover)
        gone.animate().alpha(0f).setDuration(CLOSE_MS).withEndAction { layer.removeView(gone) }
        onClosed?.invoke()
        onClosed = null
    }

    private fun dismissNow() {
        close()
        layer.removeAllViews()
    }

    private companion object {
        const val OPEN_MS = 280L
        const val CLOSE_MS = 140L
        const val HELD_MS = 400L
    }
}
