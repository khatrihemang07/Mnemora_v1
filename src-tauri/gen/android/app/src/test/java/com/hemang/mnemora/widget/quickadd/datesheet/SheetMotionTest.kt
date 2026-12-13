package com.hemang.mnemora.widget.quickadd.datesheet

import org.junit.Assert.assertEquals
import org.junit.Test

/** The cases of `sheet-drag.test.ts` that the Date sheet needs: positions in px, speed in px/ms. */
class SheetMotionTest {
    private val g = SheetMotion.Geometry(openH = 500f, full = 800f, maxScroll = 300f)

    @Test
    fun `a finger up raises the sheet, then scrolls`() {
        assertEquals(SheetMotion.State(600f, 0f), SheetMotion.drag(SheetMotion.State(500f, 0f), -100f, g))
        assertEquals(SheetMotion.State(800f, 100f), SheetMotion.drag(SheetMotion.State(700f, 0f), -200f, g))
        assertEquals(SheetMotion.State(800f, 300f), SheetMotion.drag(SheetMotion.State(800f, 200f), -500f, g))
    }

    @Test
    fun `a finger down scrolls back first, then lowers`() {
        assertEquals(SheetMotion.State(800f, 50f), SheetMotion.drag(SheetMotion.State(800f, 150f), 100f, g))
        assertEquals(SheetMotion.State(750f, 0f), SheetMotion.drag(SheetMotion.State(800f, 50f), 100f, g))
        assertEquals(SheetMotion.State(0f, 0f), SheetMotion.drag(SheetMotion.State(50f, 0f), 100f, g))
    }

    @Test
    fun `a release settles on the nearest stop of where it is heading`() {
        fun to(v: Float, velocity: Float, startV: Float = 500f) = SheetMotion.release(v, 0f, velocity, startV, g)
        assertEquals(SheetMotion.Stop.CLOSED, to(200f, 0f))
        assertEquals(SheetMotion.Stop.OPEN, to(300f, 0f))
        assertEquals(SheetMotion.Stop.OPEN, to(600f, 0f))
        assertEquals(SheetMotion.Stop.FULL, to(700f, 0f))
        assertEquals(SheetMotion.Stop.CLOSED, to(450f, 2f))
        assertEquals(SheetMotion.Stop.FULL, to(550f, -2f))
    }

    @Test
    fun `a fling from full stops at the opening height`() {
        assertEquals(SheetMotion.Stop.OPEN, SheetMotion.release(700f, 0f, 10f, startV = 800f, g))
    }

    @Test
    fun `scrolled content keeps its own momentum`() {
        assertEquals(null, SheetMotion.release(800f, 40f, -2f, startV = 800f, g))
    }

    @Test
    fun `it opens through the week row plus the footer, at most 90 percent`() {
        assertEquals(706f, SheetMotion.dateOpenHeight(viewportH = 1000f, weekBottom = 600f, footerH = 100f, air = 6f), 0f)
        assertEquals(900f, SheetMotion.dateOpenHeight(viewportH = 1000f, weekBottom = 900f, footerH = 100f, air = 6f), 0f)
    }

    @Test
    fun `it follows the quick rows, and never a Repeat`() {
        assertEquals(true, SheetMotion.dateResizes(shownRows = 3, rows = 4, byRepeat = false))
        assertEquals(true, SheetMotion.dateResizes(shownRows = 4, rows = 3, byRepeat = false))
        assertEquals(false, SheetMotion.dateResizes(shownRows = 4, rows = 4, byRepeat = false))
        assertEquals(false, SheetMotion.dateResizes(shownRows = 4, rows = 3, byRepeat = true))
    }

    @Test
    fun `a quick row moves the height by itself, up to 90 percent and back`() {
        fun height(weekBottom: Float) = SheetMotion.dateOpenHeight(viewportH = 1000f, weekBottom, footerH = 100f, air = 6f)
        assertEquals(54f, height(654f) - height(600f), 0f)
        assertEquals(900f, height(774f + 54f), 0f)
        assertEquals(880f, height(774f), 0f)
    }

    @Test
    fun `a settle takes 180 to 280 ms`() {
        assertEquals(180L, SheetMotion.settleMs(0f, density = 1f))
        assertEquals(280L, SheetMotion.settleMs(2000f, density = 1f))
        assertEquals(200L, SheetMotion.settleMs(600f, density = 3f))
    }

    @Test
    fun revealingRaisesTheSheetThenScrolls() {
        val g = SheetMotion.Geometry(openH = 600f, full = 900f, maxScroll = 500f)
        // Already in view: nothing moves.
        assertEquals(SheetMotion.State(600f, 0f), SheetMotion.reveal(SheetMotion.State(600f, 0f), 300f, 400f, 20f, 100f, g))
        // 200 under the footer: the sheet rises by it.
        assertEquals(SheetMotion.State(800f, 0f), SheetMotion.reveal(SheetMotion.State(600f, 0f), 600f, 700f, 20f, 100f, g))
        // Further than full reaches: the content scrolls the rest.
        assertEquals(SheetMotion.State(900f, 200f), SheetMotion.reveal(SheetMotion.State(600f, 0f), 900f, 1000f, 20f, 100f, g))
    }

    @Test
    fun revealingKeepsTheTopClearOfWhatIsPinned() {
        val g = SheetMotion.Geometry(openH = 900f, full = 900f, maxScroll = 2000f)
        // Scrolled past it: back up until its top is under the heading.
        assertEquals(SheetMotion.State(900f, 80f), SheetMotion.reveal(SheetMotion.State(900f, 600f), 200f, 300f, 120f, 100f, g))
        // Too tall to show whole: its top stays.
        assertEquals(SheetMotion.State(900f, 880f), SheetMotion.reveal(SheetMotion.State(900f, 0f), 1000f, 2200f, 120f, 100f, g))
    }
}
