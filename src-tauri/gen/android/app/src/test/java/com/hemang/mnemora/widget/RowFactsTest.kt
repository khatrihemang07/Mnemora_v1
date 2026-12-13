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

    @Test
    fun aDateThatIsOnlyATimeGetsTheClock() {
        for (time in listOf("09:30", "23:05", "9:30 AM", "12:00 PM")) assertTrue(time, RowFacts.isTimeOnly(time))
        for (date in listOf("Today", "Today 09:30", "9 Dec", "9 Dec 09:30", "Friday 9:30 PM", "18 Dec 2027")) {
            assertFalse(date, RowFacts.isTimeOnly(date))
        }
    }
}
