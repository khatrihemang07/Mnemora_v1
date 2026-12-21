package com.hemang.mnemora.widget

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class RowFactsTest {
    private val bare = TaskRow("a", "Task", "none", false)

    @Test
    fun aRowWithNothingToSayHasNoSecondLine() {
        assertFalse(RowFacts.hasSecondLine(bare))
    }

    @Test
    fun anyOneFactGivesASecondLine() {
        assertTrue(RowFacts.hasSecondLine(bare.copy(date = RowDate("Today", DateTone.TODAY))))
        assertTrue(RowFacts.hasSecondLine(bare.copy(repeats = true)))
        assertTrue(RowFacts.hasSecondLine(bare.copy(hasNotes = true)))
        assertTrue(RowFacts.hasSecondLine(bare.copy(comments = 1)))
        assertTrue(RowFacts.hasSecondLine(bare.copy(list = RowList("Home", null, false))))
        assertTrue(RowFacts.hasSecondLine(bare.copy(childTotal = 2)))
        assertTrue(RowFacts.hasSecondLine(bare.copy(parentTitle = "Trip")))
    }

    @Test
    fun aParentShowsItsDoneOverTotalAndATaskWithoutSubtasksShowsNone() {
        assertEquals("1/3", RowFacts.childCount(bare.copy(childDone = 1, childTotal = 3)))
        assertNull(RowFacts.childCount(bare))
    }

    @Test
    fun aListShowsItsEmojiElseTheInboxOrListGlyph() {
        assertEquals(ListGlyph.Emoji("🏠"), RowFacts.glyph(RowList("Home", "🏠", false)))
        assertEquals(ListGlyph.Inbox, RowFacts.glyph(RowList("Inbox", null, true)))
        assertEquals(ListGlyph.PlainList, RowFacts.glyph(RowList("Work", null, false)))
    }

    @Test
    fun onlyAPriorityGetsACompactBar() {
        assertEquals("p1", RowFacts.bar(bare.copy(ring = "p1")))
        assertEquals("p3", RowFacts.bar(bare.copy(ring = "p3")))
        assertNull(RowFacts.bar(bare))
        assertNull(RowFacts.bar(bare.copy(overdue = true)))
    }
}
