package com.hemang.mnemora.widget.quickadd.datesheet

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The app's `await pending; if (bad) return` of `WhenSheet.svelte`. */
class SaveGateTest {
    private val day = SheetAction.Day("2026-12-16")
    private val typed = SheetAction.Typed("fri")
    private val time = SheetAction.Time("09:00")
    private val read = SheetAnswer.Read(typedUnreadable = false)
    private val unread = SheetAnswer.Read(typedUnreadable = true)

    private fun gate(vararg asked: SheetAction) = SaveGate().also { g -> asked.forEach(g::asked) }

    @Test
    fun `with nothing in flight, Save saves at once`() {
        assertTrue(SaveGate().press())
    }

    @Test
    fun `Save waits for the reply to a tapped day`() {
        val g = gate(day)
        assertFalse(g.press())
        assertTrue(g.answered(day, read))
    }

    @Test
    fun `Save waits for the latest reply, not the first`() {
        val g = gate(typed, typed)
        assertFalse(g.press())
        assertFalse(g.answered(typed, SheetAnswer.Superseded))
        assertTrue(g.answered(typed, read))
    }

    @Test
    fun `a waiting Save is dropped when the typed text turns out unreadable`() {
        val g = gate(typed)
        assertFalse(g.press())
        assertFalse(g.answered(typed, unread))
        assertTrue(g.unreadable)
        assertFalse(g.press())
    }

    @Test
    fun `a change that failed is never saved over`() {
        val g = gate(day)
        g.press()
        assertFalse(g.answered(day, SheetAnswer.Failed))
        // Nothing is waiting any more, and the pick on show can still be saved.
        assertTrue(g.press())
    }

    @Test
    fun `a time or Repeat keeps the warning and Save blocked, a day clears both`() {
        val g = gate(typed)
        g.answered(typed, unread)
        g.asked(time)
        g.answered(time, read)
        assertTrue(g.unreadable)
        assertFalse(g.press())
        g.asked(day)
        g.answered(day, read)
        assertEquals(false, g.unreadable)
        assertTrue(g.press())
    }

    @Test
    fun `typing is pending until its reply`() {
        val g = gate(typed)
        assertTrue(g.typedPending)
        g.answered(typed, read)
        assertFalse(g.typedPending)
    }
}
