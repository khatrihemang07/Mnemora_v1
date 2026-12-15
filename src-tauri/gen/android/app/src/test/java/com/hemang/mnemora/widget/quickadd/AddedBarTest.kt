package com.hemang.mnemora.widget.quickadd

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class AddedBarTest {
    @Test
    fun `the first add shows the bar and lifts the card`() {
        val bar = AddedBarState()
        assertEquals(BarStep.SHOW, bar.added())
        assertTrue(bar.isUp)
    }

    @Test
    fun `a second add while the bar is up only updates its text`() {
        val bar = AddedBarState()
        bar.added()
        assertEquals(BarStep.UPDATE_TEXT, bar.added())
        assertEquals(BarStep.UPDATE_TEXT, bar.added())
    }

    @Test
    fun `the first keystroke starts the bar leaving and the next ones do nothing`() {
        val bar = AddedBarState()
        bar.added()
        assertEquals(BarStep.LEAVE, bar.typed())
        assertEquals(BarStep.NOTHING, bar.typed())
    }

    @Test
    fun `typing with no bar up does nothing`() {
        assertEquals(BarStep.NOTHING, AddedBarState().typed())
    }

    @Test
    fun `an add while the bar is leaving lifts the card again`() {
        val bar = AddedBarState()
        bar.added()
        bar.typed()
        assertEquals(BarStep.SHOW, bar.added())
        assertTrue(bar.isUp)
    }

    @Test
    fun `once the card has dropped, the next add shows the bar anew`() {
        val bar = AddedBarState()
        bar.added()
        bar.typed()
        bar.dropped()
        assertEquals(BarStep.NOTHING, bar.typed())
        assertEquals(BarStep.SHOW, bar.added())
    }

    @Test
    fun `closing resets the bar`() {
        val bar = AddedBarState()
        bar.added()
        bar.closed()
        assertEquals(BarStep.SHOW, bar.added())
    }

    @Test
    fun `an add that arrives after the card started closing shows nothing`() {
        val bar = AddedBarState()
        bar.shut()
        assertEquals(BarStep.NOTHING, bar.added())
        assertEquals(false, bar.isUp)
    }

    @Test
    fun `the lift is the bar and its gap, matching the reference`() {
        assertEquals(48, BarMotion.BAR_DP)
        assertEquals(16, BarMotion.GAP_DP)
        assertEquals(64, BarMotion.LIFT_DP)
        assertEquals(300L, BarMotion.LIFT_MS)
    }

    @Test
    fun `the card drops 150 ms after the bar has gone`() {
        assertEquals(100L, BarMotion.FADE_OUT_MS)
        assertEquals(250L, BarMotion.DROP_AFTER_KEY_MS)
        assertEquals(300L, BarMotion.DROP_MS)
    }

    @Test
    fun `the bar scales in from 92 percent`() {
        assertEquals(0.92f, BarMotion.scale(0f), 0.0001f)
        assertEquals(0.96f, BarMotion.scale(0.5f), 0.0001f)
        assertEquals(1f, BarMotion.scale(1f), 0.0001f)
    }

    @Test
    fun `the lift in px follows the progress`() {
        assertEquals(0f, BarMotion.lift(0f, 2.8f), 0.01f)
        assertEquals(-179.2f, BarMotion.lift(1f, 2.8f), 0.01f)
        assertEquals(-89.6f, BarMotion.lift(0.5f, 2.8f), 0.01f)
    }
}
