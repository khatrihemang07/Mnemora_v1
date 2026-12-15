package com.hemang.mnemora.widget.quickadd

import android.animation.ValueAnimator
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.Palette

/**
 * The app's `ActionBar` under the card: "Added to “Inbox”" and Show, on the card's own surface (it follows the widget's theme). It
 * is a window of its own height that [QuickAddActivity] places under the card, above the keyboard;
 * it fades and scales in with the card's lift, and fades out on the first keystroke. No timer.
 */
class ActionBarView(private val ui: Ui) : FrameLayout(ui.context) {
    private val message = ui.oneLine(ui.text("", 16f, ui.palette.ink))
    private val action = ui.text(
        ui.context.getString(R.string.widget_quick_add_show),
        16f,
        Palette.blend(ui.palette.todo, ui.palette.ink, 0.65f),
        bold = true,
    )
    private var anim: ValueAnimator? = null

    init {
        visibility = View.GONE
        val bar = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            background = ui.round(ui.palette.pop, 4)
            setPadding(ui.dp(16), 0, ui.dp(8), 0)
            isClickable = true
        }
        action.apply {
            gravity = Gravity.CENTER
            minHeight = ui.dp(40)
            setPadding(ui.dp(8), 0, ui.dp(8), 0)
        }
        bar.addView(message, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        bar.addView(action, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
        addView(bar, LayoutParams(LayoutParams.MATCH_PARENT, ui.dp(BarMotion.BAR_DP)))
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
    }

    /** Words for the bar; [onShow] null leaves Show out. Safe to call while it is up. */
    fun setText(words: String, onShow: (() -> Unit)?) {
        message.text = words
        action.visibility = if (onShow == null) View.GONE else View.VISIBLE
        action.setOnClickListener { onShow?.invoke() }
    }

    /** Fades and scales in over the card's lift. */
    fun appear() {
        anim?.cancel()
        // Gone, it starts from nothing: from a fresh view's alpha of 1 it would pop in.
        val from = if (visibility == View.VISIBLE) alpha else 0f
        set(from)
        visibility = View.VISIBLE
        anim = ValueAnimator.ofFloat(from, 1f).apply {
            duration = BarMotion.FADE_IN_MS
            interpolator = Ui.fastOutSlowIn()
            addUpdateListener { set(it.animatedValue as Float) }
            start()
        }
    }

    /** Fades out on the first keystroke. */
    fun leave() {
        anim?.cancel()
        anim = ValueAnimator.ofFloat(alpha, 0f).apply {
            duration = BarMotion.FADE_OUT_MS
            addUpdateListener { alpha = it.animatedValue as Float }
            addListener(object : android.animation.AnimatorListenerAdapter() {
                private var cancelled = false
                override fun onAnimationCancel(animation: android.animation.Animator) {
                    cancelled = true
                }

                override fun onAnimationEnd(animation: android.animation.Animator) {
                    if (!cancelled) visibility = View.GONE
                }
            })
            start()
        }
    }

    /** Fades away with the card as it closes. */
    fun fadeAway(ms: Long) {
        anim?.cancel()
        animate().alpha(0f).setDuration(ms)
    }

    /** Gone at once: the card closed or went away. */
    fun vanish() {
        anim?.cancel()
        alpha = 0f
        visibility = View.GONE
    }

    private fun set(progress: Float) {
        alpha = progress
        val scale = BarMotion.scale(progress)
        scaleX = scale
        scaleY = scale
    }
}
