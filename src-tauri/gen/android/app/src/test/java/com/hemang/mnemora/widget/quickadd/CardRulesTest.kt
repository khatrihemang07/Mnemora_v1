package com.hemang.mnemora.widget.quickadd

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class CardRulesTest {
    @Test
    fun `an empty card closes without asking, a draft asks`() {
        assertFalse(CardRules.hasDraft(text = "", notes = ""))
        assertFalse(CardRules.hasDraft(text = "   ", notes = " \n "))
        assertTrue(CardRules.hasDraft(text = "Buy", notes = ""))
        assertTrue(CardRules.hasDraft(text = "", notes = "call back"))
    }

    @Test
    fun `add is off while empty, busy or over the limit`() {
        assertFalse(CardRules.canAdd(text = " ", busy = false))
        assertFalse(CardRules.canAdd(text = "Buy", busy = true))
        assertTrue(CardRules.canAdd(text = "a".repeat(500), busy = false))
        assertFalse(CardRules.canAdd(text = "a".repeat(501), busy = false))
        // Characters, not UTF-16 units, and after trimming, as Rust counts.
        assertTrue(CardRules.canAdd(text = "  " + "😀".repeat(500) + "  ", busy = false))
    }

    @Test
    fun `a pull of 64 closes, and a shorter fast flick`() {
        assertTrue(CardRules.swipeCloses(dy = 64f, velocity = 0f))
        assertFalse(CardRules.swipeCloses(dy = 63f, velocity = 0f))
        assertTrue(CardRules.swipeCloses(dy = 24f, velocity = 0.5f))
        assertFalse(CardRules.swipeCloses(dy = 23f, velocity = 2f))
    }

    @Test
    fun `the title grows to 40 percent of the screen above the keyboard, less the rest of the card`() {
        assertEquals(218, CardRules.titleMaxHeight(screenAboveKeyboard = 800))
        assertEquals(72, CardRules.titleMaxHeight(screenAboveKeyboard = 300))
    }

    @Test
    fun `an unset date chip reads Date`() {
        assertEquals("Date", CardRules.dateLabel(QuickFields(null, null, 4, null), "When"))
    }

    @Test
    fun `a set date, time or repeat keeps its label`() {
        assertEquals("Tomorrow", CardRules.dateLabel(QuickFields("2026-12-16", null, 4, null), "Tomorrow"))
        assertEquals("9:00", CardRules.dateLabel(QuickFields(null, "09:00", 4, null), "9:00"))
        assertEquals("Every day", CardRules.dateLabel(QuickFields(null, null, 4, null, repeat = "{}"), "Every day"))
    }

    private val reading = Reading(
        spans = listOf(MarkedWord("date:tom", "date", 4, 7, "tom", "Tomorrow")),
        alternatives = listOf(MarkedWord("date:fri", "date", 8, 11, "fri", "Fri")),
        ignored = listOf(MarkedWord("prio:p1", "prio", 12, 14, "p1", "P1")),
        fields = QuickFields(null, null, 4, null),
        listLabel = "Inbox",
        listIsNew = false,
        whenLabel = "When",
    )

    @Test
    fun `a tap on a highlighted word dismisses it`() {
        assertEquals(CaptureWords(listOf("date:tom")), CardRules.tapWord(CaptureWords(), reading, 5))
        assertEquals(CaptureWords(listOf("date:tom")), CardRules.tapWord(CaptureWords(), reading, 6))
        // The caret of a tap on the left half of the first letter sits at the word's start.
        assertEquals(CaptureWords(listOf("date:tom")), CardRules.tapWord(CaptureWords(), reading, 4))
    }

    @Test
    fun `a tap on a word that lost or was dismissed does nothing`() {
        assertNull(CardRules.tapWord(CaptureWords(), reading, 9))
        assertNull(CardRules.tapWord(CaptureWords(listOf("prio:p1")), reading, 13))
    }

    @Test
    fun `a tap elsewhere or past a highlight's end changes nothing`() {
        assertNull(CardRules.tapWord(CaptureWords(), reading, 1))
        // The end edge is where the caret goes to type on.
        assertNull(CardRules.tapWord(CaptureWords(), reading, 7))
    }

    @Test
    fun `the date chip takes the room left of the strip, so a long one ends in an ellipsis`() {
        assertEquals(138, CardRules.dateChipMaxWidth(strip = 253, listChip = 107, gap = 8))
        // Never wider than a chip gets, never too narrow to read.
        assertEquals(220, CardRules.dateChipMaxWidth(strip = 700, listChip = 100, gap = 8))
        assertEquals(96, CardRules.dateChipMaxWidth(strip = 253, listChip = 220, gap = 8))
    }
}
