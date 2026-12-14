package com.hemang.mnemora.widget.quickadd

/**
 * Where the docked card is drawn against where it is laid out, in px from the screen's bottom.
 * The card is laid out once, at the keyboard's end position; while the keyboard slides, only
 * `translationY` follows it, so nothing relayouts per frame. Each call returns the translationY.
 */
class CardDock(private var shown: Int) {
    private var target = shown
    private var seeded = false

    /** The insets the layout is placed at. Sliding keeps the card drawn where it was. */
    fun target(next: Int, sliding: Boolean): Float {
        target = next
        // The first real insets say where the card is; a slide cannot be measured against a guess.
        if (!sliding || !seeded) shown = next
        seeded = true
        return shift()
    }

    /** One frame of the slide, [current] being the inset it is at now. */
    fun frame(current: Int): Float {
        shown = current
        return shift()
    }

    /** The slide is over: the card sits on its layout. */
    fun end(): Float {
        shown = target
        return 0f
    }

    private fun shift(): Float = (target - shown).toFloat()
}

/**
 * When the card first shows. It stays invisible until the keyboard starts moving, jumps, or a short
 * wait with no keyboard passes, so it is never seen parked at the bottom first; then it fades in once.
 */
class CardReveal {
    private var shown = false

    /** True the first time only: the moment to start the fade. */
    fun reveal(): Boolean = !shown.also { shown = true }

    /** The card closed before it showed: it never shows. */
    fun cancel() {
        shown = true
    }

    /** An edge change with no animation: only one that lands the keyboard up is worth showing for. */
    fun jumped(keyboardUp: Boolean): Boolean = keyboardUp && reveal()
}
