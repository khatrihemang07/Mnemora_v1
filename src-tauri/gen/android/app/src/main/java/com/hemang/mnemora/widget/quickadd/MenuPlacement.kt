package com.hemang.mnemora.widget.quickadd

/** Where a phone menu goes: the app's `phone-menu.ts`, in px. */
object MenuPlacement {
    enum class Align { START, CENTER, END }

    data class Placed(val above: Boolean, val maxHeight: Int)

    /**
     * Above the anchor when four rows fit there or there is more room than below, else below. It
     * fits its side; past that its rows scroll.
     */
    fun place(top: Int, bottom: Int, safeTop: Int, viewBottom: Int, edge: Int, gap: Int, roomy: Int, min: Int): Placed {
        val over = top - safeTop - edge - gap
        val under = viewBottom - bottom - edge - gap
        val above = over >= roomy || over >= under
        return Placed(above, maxOf(min, if (above) over else under))
    }

    /** The menu's left edge for an anchor from [anchorLeft] to [anchorRight], kept [edge] inside the screen. */
    fun left(align: Align, anchorLeft: Int, anchorRight: Int, width: Int, screen: Int, edge: Int): Int {
        val wanted = when (align) {
            Align.START -> anchorLeft
            Align.CENTER -> (anchorLeft + anchorRight - width) / 2
            Align.END -> anchorRight - width
        }
        return wanted.coerceIn(edge, maxOf(edge, screen - width - edge))
    }
}
