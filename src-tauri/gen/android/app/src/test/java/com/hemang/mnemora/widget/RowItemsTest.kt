package com.hemang.mnemora.widget

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class RowItemsTest {
    private fun row(id: String) = TaskRow(id, "Task $id", "none", false)

    @Test
    fun headingsPrecedeTheirRows() {
        val items = RowItems.flatten(
            "upcoming",
            listOf(
                Group("Overdue", Tone.OVERDUE, listOf(row("a"))),
                Group("Today", Tone.NORMAL, listOf(row("b"), row("c"))),
            ),
        )
        assertEquals(5, items.size)
        assertEquals(Item.Heading("Overdue", Tone.OVERDUE, dimmed = false), items[0])
        assertEquals(Item.Task(row("a")), items[1])
        assertEquals(Item.Heading("Today", Tone.NORMAL, dimmed = false), items[2])
        assertEquals(Item.Task(row("c")), items[4])
    }

    @Test
    fun theOverdueHeadingKeepsItsRescheduleLinkAndOtherHeadingsHaveNone() {
        val items = RowItems.flatten(
            "today",
            listOf(
                Group("Overdue", Tone.OVERDUE, listOf(row("a")), reschedule = true),
                Group("Today", Tone.NORMAL, listOf(row("b"))),
            ),
        )
        assertEquals(Item.Heading("Overdue", Tone.OVERDUE, dimmed = false, reschedule = true), items[0])
        assertEquals(Item.Heading("Today", Tone.NORMAL, dimmed = false), items[2])
    }

    @Test
    fun anEmptyDaysHeadingIsDimmed() {
        val items = RowItems.flatten("upcoming", listOf(Group("Monday, 14 Dec", Tone.NORMAL, emptyList())))
        assertEquals(listOf<Item>(Item.Heading("Monday, 14 Dec", Tone.NORMAL, dimmed = true)), items)
    }

    @Test
    fun aTodayWithNothingOverdueNeedsNoHeading() {
        val today = listOf(Group("Today", Tone.NORMAL, listOf(row("a"))))
        assertEquals(listOf<Item>(Item.Task(row("a"))), RowItems.flatten("today", today))
        val both = listOf(Group("Overdue", Tone.OVERDUE, listOf(row("b")))) + today
        assertEquals(4, RowItems.flatten("today", both).size)
    }

    @Test
    fun aGroupWithoutAHeadingAddsOnlyRows() {
        val items = RowItems.flatten("inbox", listOf(Group(null, Tone.NORMAL, listOf(row("a")))))
        assertEquals(listOf<Item>(Item.Task(row("a"))), items)
    }

    @Test
    fun isCutAtTheCapWithAMoreLineSayingHowManyAreLeftOff() {
        val rows = (1..200).map { row("t$it") }
        val items = RowItems.flatten("all", listOf(Group("Inbox", Tone.NORMAL, rows)))
        assertEquals(RowItems.MAX_ITEMS, items.size)
        // The heading and 78 Tasks stay, the More line takes the last place.
        assertEquals(Item.More(200 - 78), items.last())
        assertEquals(78, items.count { it is Item.Task })
    }

    @Test
    fun exactlyTheCapNeedsNoMoreLine() {
        val rows = (1..RowItems.MAX_ITEMS - 1).map { row("t$it") }
        val items = RowItems.flatten("all", listOf(Group("Inbox", Tone.NORMAL, rows)))
        assertEquals(RowItems.MAX_ITEMS, items.size)
        assertTrue(items.none { it is Item.More })
    }

    @Test
    fun theMoreLineNeverFollowsAHeadingWithNothingUnderIt() {
        val first = (1..RowItems.MAX_ITEMS - 3).map { row("a$it") }
        val groups = listOf(
            Group("Overdue", Tone.OVERDUE, first),
            Group("Today", Tone.NORMAL, listOf(row("b1"), row("b2"), row("b3"))),
        )
        val items = RowItems.flatten("upcoming", groups)
        assertTrue(items.last() is Item.More)
        assertTrue(items[items.size - 2] is Item.Task)
        assertEquals(3, (items.last() as Item.More).hidden)
    }
}
