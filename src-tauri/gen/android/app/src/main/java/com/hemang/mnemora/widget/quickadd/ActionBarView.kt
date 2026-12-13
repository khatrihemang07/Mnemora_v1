package com.hemang.mnemora.widget.quickadd

import android.animation.ValueAnimator
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.Palette

/**
 * The app's `ActionBar` under the card: "Added to “Inbox”" and Show, in inverse colours. It slides
 * open and goes on the next keystroke or after five seconds.
 */
class ActionBarView(private val ui: Ui) : FrameLayout(ui.context) {
    private val message = ui.oneLine(ui.text("", 14f, ui.palette.pop))
    private val action = ui.text(ui.context.getString(R.string.widget_quick_add_show), 14f, Palette.blend(ui.palette.todo, ui.palette.pop, 0.65f), bold = true)
    private val hideLater = Runnable { hide() }
    private var up = false
    private var slide: ValueAnimator? = null

    init {
        visibility = View.GONE
        setPadding(0, ui.dp(8), 0, 0)
        val bar = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            background = ui.round(ui.palette.ink, 8)
            minimumHeight = ui.dp(48)
            setPadding(ui.dp(14), 0, ui.dp(4), 0)
            isClickable = true
        }
        action.apply {
            gravity = Gravity.CENTER
            minHeight = ui.dp(40)
            setPadding(ui.dp(12), 0, ui.dp(12), 0)
        }
        bar.addView(message, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        bar.addView(action, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
        addView(bar, LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
    }

    /** Shows [words]; each call starts the five seconds again. [onShow] null leaves Show out. */
    fun show(words: String, onShow: (() -> Unit)?) {
        message.text = words
        action.visibility = if (onShow == null) View.GONE else View.VISIBLE
        action.setOnClickListener { onShow?.invoke() }
        removeCallbacks(hideLater)
        postDelayed(hideLater, SHOWN_MS)
        if (up) return
        up = true
        visibility = View.VISIBLE
        val wide = (parent as View).width
        measure(MeasureSpec.makeMeasureSpec(wide, MeasureSpec.EXACTLY), MeasureSpec.makeMeasureSpec(0, MeasureSpec.UNSPECIFIED))
        resize(0, measuredHeight) { layoutParams = layoutParams.apply { height = WRAP_CONTENT } }
    }

    fun hide() {
        if (!up) return
        up = false
        removeCallbacks(hideLater)
        resize(height, 0) { visibility = View.GONE }
    }

    private fun resize(from: Int, to: Int, then: () -> Unit) {
        slide?.removeAllListeners()
        slide?.cancel()
        slide = ValueAnimator.ofInt(from, to).apply {
            duration = SLIDE_MS
            addUpdateListener { layoutParams = layoutParams.apply { height = it.animatedValue as Int } }
            addListener(object : android.animation.AnimatorListenerAdapter() {
                override fun onAnimationEnd(animation: android.animation.Animator) = then()
            })
            start()
        }
    }

    private companion object {
        const val SHOWN_MS = 5000L
        const val SLIDE_MS = 220L
    }
}
