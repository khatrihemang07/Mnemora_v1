package com.hemang.mnemora.widget.quickadd

import android.annotation.SuppressLint
import android.content.Context
import android.view.MotionEvent
import android.view.VelocityTracker
import android.view.View
import android.view.ViewConfiguration
import android.widget.EditText
import android.widget.LinearLayout

/**
 * The card's frame: a swipe down on it (not on a text field, which scrolls its own text) asks to
 * close, the card following the finger and dropping back before anything else happens.
 */
class SwipeCard(context: Context, private val onSwipeClose: () -> Unit) : LinearLayout(context) {
    private val slop = ViewConfiguration.get(context).scaledTouchSlop
    private val density = context.resources.displayMetrics.density
    private var startX = 0f
    private var startY = 0f
    private var watching = false
    private var tracker: VelocityTracker? = null

    override fun onInterceptTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> start(event)
            MotionEvent.ACTION_MOVE -> if (watching) {
                tracker?.addMovement(screen(event))
                val dy = event.rawY - startY
                if (dy > slop && dy > Math.abs(event.rawX - startX)) return true
            }
        }
        return false
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent): Boolean {
        if (!watching) return true
        when (event.actionMasked) {
            MotionEvent.ACTION_MOVE -> {
                tracker?.addMovement(screen(event))
                follow(maxOf(0f, event.rawY - startY))
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                tracker?.computeCurrentVelocity(1)
                val speed = (tracker?.yVelocity ?: 0f) / density
                val dy = maxOf(0f, event.rawY - startY) / density
                tracker?.recycle()
                tracker = null
                watching = false
                animate().translationY(0f).alpha(1f).setDuration(SETTLE_MS)
                if (event.actionMasked == MotionEvent.ACTION_UP && CardRules.swipeCloses(dy, speed)) onSwipeClose()
            }
        }
        return true
    }

    private fun start(event: MotionEvent) {
        startX = event.rawX
        startY = event.rawY
        watching = !onField(this, event.rawX.toInt(), event.rawY.toInt())
        tracker?.recycle()
        tracker = VelocityTracker.obtain().also { it.addMovement(screen(event)) }
    }

    /** The event in screen coordinates: the card moves under the finger. */
    private fun screen(event: MotionEvent): MotionEvent = MotionEvent.obtain(event).apply { setLocation(event.rawX, event.rawY) }

    private fun follow(dy: Float) {
        translationY = dy
        alpha = maxOf(0f, 1f - dy / density / FADE_OVER)
    }

    private fun onField(view: View, x: Int, y: Int): Boolean {
        if (view.visibility != View.VISIBLE) return false
        if (view is EditText) {
            val at = IntArray(2).also { view.getLocationOnScreen(it) }
            return x >= at[0] && x < at[0] + view.width && y >= at[1] && y < at[1] + view.height
        }
        return view is android.view.ViewGroup && (0 until view.childCount).any { onField(view.getChildAt(it), x, y) }
    }

    private companion object {
        const val FADE_OVER = 240f
        const val SETTLE_MS = 180L
    }
}
