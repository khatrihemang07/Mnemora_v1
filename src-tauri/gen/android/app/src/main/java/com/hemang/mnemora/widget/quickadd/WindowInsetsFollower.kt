package com.hemang.mnemora.widget.quickadd

import android.view.View
import android.view.WindowInsets
import android.view.WindowInsetsAnimation
import androidx.annotation.RequiresApi

/** The space taken at the screen's edges, in px: the status bar, and the keyboard or navigation bar. */
data class ScreenEdges(val top: Int, val bottom: Int, val keyboardUp: Boolean)

/** What a card docked on the keyboard needs: where it ends up, each frame on the way, and the end. */
@RequiresApi(31)
interface EdgesListener {
    /** The edges the layout is placed at: where the keyboard ends up. [sliding]: it is on its way there. */
    fun onTarget(edges: ScreenEdges, sliding: Boolean)

    /** The keyboard starts to slide (an IME that sends no animation never calls this). */
    fun onSlideStart() = Unit

    /** One frame of the slide. */
    fun onFrame(edges: ScreenEdges)

    /** The slide is over. */
    fun onEnd(edges: ScreenEdges)
}

/** Tells [onEdges] about the keyboard frame by frame as it slides, so the card and sheets ride on it. */
@RequiresApi(31)
object WindowInsetsFollower {
    fun follow(root: View, onEdges: (ScreenEdges) -> Unit) {
        follow(
            root,
            object : EdgesListener {
                override fun onTarget(edges: ScreenEdges, sliding: Boolean) = if (sliding) Unit else onEdges(edges)
                override fun onFrame(edges: ScreenEdges) = onEdges(edges)
                override fun onEnd(edges: ScreenEdges) = onEdges(edges)
            },
        )
    }

    fun follow(root: View, listener: EdgesListener) {
        var sliding = false
        var last = ScreenEdges(0, 0, false)
        fun edges(insets: WindowInsets): ScreenEdges {
            val ime = insets.getInsets(WindowInsets.Type.ime()).bottom
            val bars = insets.getInsets(WindowInsets.Type.systemBars())
            return ScreenEdges(bars.top, maxOf(ime, bars.bottom), insets.isVisible(WindowInsets.Type.ime()))
        }
        root.setOnApplyWindowInsetsListener { _, insets ->
            // While it slides, this one already holds where it will end up.
            last = edges(insets)
            listener.onTarget(last, sliding)
            insets
        }
        root.setWindowInsetsAnimationCallback(object : WindowInsetsAnimation.Callback(DISPATCH_MODE_STOP) {
            override fun onPrepare(animation: WindowInsetsAnimation) {
                sliding = true
                listener.onSlideStart()
            }

            override fun onProgress(insets: WindowInsets, running: MutableList<WindowInsetsAnimation>): WindowInsets {
                listener.onFrame(edges(insets))
                return insets
            }

            override fun onEnd(animation: WindowInsetsAnimation) {
                sliding = false
                // Always settle: with no insets to read, the last target is where it ended.
                listener.onEnd(root.rootWindowInsets?.let { edges(it) } ?: last)
            }
        })
    }
}
