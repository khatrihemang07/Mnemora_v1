package com.hemang.mnemora.widget.quickadd

import org.junit.Assert.assertEquals
import org.junit.Test

/** The cases of `phone-menu.test.ts`, in px. */
class MenuPlacementTest {
    private fun place(top: Int, bottom: Int) = MenuPlacement.place(top, bottom, safeTop = 40, viewBottom = 500, edge = 8, gap = 4, roomy = 208, min = 96)

    @Test
    fun `opens above when there is room for four rows`() {
        assertEquals(MenuPlacement.Placed(above = true, maxHeight = 348), place(400, 440))
    }

    @Test
    fun `opens below when above is cramped and below is roomier`() {
        assertEquals(MenuPlacement.Placed(above = false, maxHeight = 348), place(100, 140))
    }

    @Test
    fun `never shorter than the least height`() {
        assertEquals(MenuPlacement.Placed(above = true, maxHeight = 96), MenuPlacement.place(60, 480, 40, 500, 8, 4, 208, 96))
    }

    @Test
    fun `the left edge follows the alignment and stays on the screen`() {
        assertEquals(100, MenuPlacement.left(MenuPlacement.Align.START, 100, 140, 200, screen = 400, edge = 8))
        assertEquals(20, MenuPlacement.left(MenuPlacement.Align.CENTER, 100, 140, 200, screen = 400, edge = 8))
        assertEquals(192, MenuPlacement.left(MenuPlacement.Align.END, 300, 400, 200, screen = 400, edge = 8))
        assertEquals(8, MenuPlacement.left(MenuPlacement.Align.CENTER, 0, 40, 200, screen = 400, edge = 8))
    }
}
