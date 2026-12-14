package com.hemang.mnemora.widget.quickadd

/**
 * Where the docked card is drawn against where it is laid out, in px from the screen's bottom.
 * The card is laid out once, at the keyboard's end position; while the keyboard slides, only
 * `translationY` follows it, so nothing relayouts per frame. Each call returns the translationY.
 */
class CardDock(private var shown: Int) {
    private var target = shown

    /** The insets the layout is placed at. Sliding keeps the card drawn where it was. */
    fun target(next: Int, sliding: Boolean): Float {
        target = next
        if (!sliding) shown = next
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
