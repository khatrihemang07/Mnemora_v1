package com.hemang.mnemora.widget

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ViewChoicesTest {
    private val lists = listOf(ListChoice("a", "Home", "🏠", "🏠 Home"), ListChoice("b", "Work", null, "Work"))

    @Test
    fun theDefaultViewsAreInTheAppsOrder() {
        assertEquals(listOf("inbox", "today", "upcoming", "all"), ViewChoices.defaults.map { it.view })
        assertEquals(listOf("Inbox", "Today", "Upcoming", "All"), ViewChoices.defaults.map { it.label })
    }

    @Test
    fun aViewIsNamedByItsLabelAndAGoneListHasNone() {
        assertEquals("Upcoming", ViewChoices.label("upcoming", lists))
        assertEquals("🏠 Home", ViewChoices.label("list:a", lists))
        assertNull(ViewChoices.label("list:zz", lists))
    }

    @Test
    fun theCollapsedListsSectionNamesThem() {
        assertEquals("🏠 Home, Work", ViewChoices.listNames(lists))
    }

    @Test
    fun theListsSectionStartsOpenWhenTheViewIsAList() {
        assertTrue(ViewChoices.listsStartOpen("list:a"))
        assertFalse(ViewChoices.listsStartOpen("today"))
    }
}
