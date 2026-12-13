package com.hemang.mnemora.widget

import android.view.View

/** How the dialogs over home arrive and leave: the dim fades, the card fades and scales. */
object DialogMotion {
    private const val FROM_SCALE = 0.92f
    private const val IN_MS = 180L
    private const val OUT_MS = 120L

    /** How dark the dim behind a dialog is. */
    const val DIM = 0.5f

    fun enter(scrim: View, card: View) {
        scrim.alpha = 0f
        card.alpha = 0f
        card.scaleX = FROM_SCALE
        card.scaleY = FROM_SCALE
        scrim.animate().alpha(1f).setDuration(IN_MS)
        card.animate().alpha(1f).scaleX(1f).scaleY(1f).setDuration(IN_MS)
    }

    fun leave(scrim: View, card: View, then: () -> Unit) {
        scrim.animate().alpha(0f).setDuration(OUT_MS)
        card.animate().alpha(0f).scaleX(FROM_SCALE).scaleY(FROM_SCALE).setDuration(OUT_MS).withEndAction(then)
    }
}
