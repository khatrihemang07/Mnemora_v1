package com.hemang.mnemora.widget.quickadd

import android.graphics.Rect
import android.view.View
import android.view.animation.DecelerateInterpolator

/** The window's starting rectangle as a scale and a position of the full-screen root. */
data class GrowFrom(val scaleX: Float, val scaleY: Float, val x: Float, val y: Float)

object OpeningGeometry {
    /** The window grows to full screen in about 225 ms, fast out and slow in. */
    const val GROW_MS = 225L

    /** The card is not in the first frames of the reference: it appears whole, with no fade, at 90 ms. */
    const val CARD_AFTER_MS = 90L

    /** Null when there is nothing to grow from: no rectangle, or one that is the whole screen. */
    fun from(left: Int, top: Int, right: Int, bottom: Int, width: Int, height: Int): GrowFrom? {
        val w = right - left
        val h = bottom - top
        if (w <= 0 || h <= 0 || width <= 0 || height <= 0 || (w >= width && h >= height)) return null
        return GrowFrom(w.toFloat() / width, h.toFloat() / height, left.toFloat(), top.toFloat())
    }
}

/**
 * Quick add opens the way the reference's does: the whole window, with its 50% dim, grows from the
 * rectangle of what was tapped to full screen, decelerating. The card then appears whole, low, and
 * rides up with the keyboard.
 */
object Opening {
    /** Grows [root] from [bounds] (the tapped widget, from the launcher); [card] appears at 90 ms. */
    fun play(root: View, card: View, bounds: Rect?) {
        val from = bounds?.let { OpeningGeometry.from(it.left, it.top, it.right, it.bottom, screenWidth(root), screenHeight(root)) }
        if (from == null) return
        card.visibility = View.INVISIBLE
        root.pivotX = 0f
        root.pivotY = 0f
        root.scaleX = from.scaleX
        root.scaleY = from.scaleY
        root.translationX = from.x
        root.translationY = from.y
        root.animate()
            .scaleX(1f).scaleY(1f).translationX(0f).translationY(0f)
            .setDuration(OpeningGeometry.GROW_MS)
            .setInterpolator(DecelerateInterpolator(0.9f))
            .withEndAction { card.visibility = View.VISIBLE }
        card.postDelayed({ card.visibility = View.VISIBLE }, OpeningGeometry.CARD_AFTER_MS)
    }

    private fun screenWidth(root: View) = root.resources.displayMetrics.widthPixels
    private fun screenHeight(root: View) = root.resources.displayMetrics.heightPixels
}
