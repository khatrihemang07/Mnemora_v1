package com.hemang.mnemora.widget.quickadd

import android.view.View
import android.view.WindowInsets
import android.view.WindowInsetsAnimation
import androidx.annotation.RequiresApi

/** The space taken at the screen's edges, in px: the status bar, and the keyboard or navigation bar. */
data class ScreenEdges(val top: Int, val bottom: Int, val keyboardUp: Boolean)

/** Tells [onEdges] about the keyboard frame by frame as it slides, so the card and sheets ride on it. */
@RequiresApi(31)
object WindowInsetsFollower {
    fun follow(root: View, onEdges: (ScreenEdges) -> Unit) {
        var sliding = false
        fun report(insets: WindowInsets) {
            val ime = insets.getInsets(WindowInsets.Type.ime()).bottom
            val bars = insets.getInsets(WindowInsets.Type.systemBars())
            onEdges(ScreenEdges(bars.top, maxOf(ime, bars.bottom), insets.isVisible(WindowInsets.Type.ime())))
        }
        root.setOnApplyWindowInsetsListener { _, insets ->
            // While it slides, the animation reports; this one already holds where it will end up.
            if (!sliding) report(insets)
            insets
        }
        root.setWindowInsetsAnimationCallback(object : WindowInsetsAnimation.Callback(DISPATCH_MODE_STOP) {
            override fun onPrepare(animation: WindowInsetsAnimation) {
                sliding = true
            }

            override fun onProgress(insets: WindowInsets, running: MutableList<WindowInsetsAnimation>): WindowInsets {
                report(insets)
                return insets
            }

            override fun onEnd(animation: WindowInsetsAnimation) {
                sliding = false
                root.rootWindowInsets?.let { report(it) }
            }
        })
    }
}
