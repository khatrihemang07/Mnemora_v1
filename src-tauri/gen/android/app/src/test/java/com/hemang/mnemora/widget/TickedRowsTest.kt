package com.hemang.mnemora.widget

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class TickedRowsTest {
    private val now = 1_000_000L

    private fun row(id: String) = TaskRow(id, "Task $id", "none", false)

    private fun snapshot(vararg ids: String) = Snapshot(
        view = "inbox",
        title = "Inbox",
        groups = listOf(Group(null, Tone.NORMAL, ids.map { row(it) })),
        empty = if (ids.isEmpty()) EmptyState("Inbox zero", "Everything has a List") else null,
    )

    private fun shown(snapshot: Snapshot) =
        snapshot.groups.flatMap { it.rows }.map { if (it.ticked) "${it.id}*" else it.id }

    private fun tick(before: Snapshot, id: String, at: Long = now) = TickedRows.capture(before, id, at)!!

    @Test
    fun aTickedRowStaysForThreeSecondsWhereItWas() {
        val ticked = listOf(tick(snapshot("a", "b", "c"), "b"))
        val after = snapshot("a", "c")
        assertEquals(listOf("a", "b*", "c"), shown(TickedRows.merge(after, ticked, now + 2_999)))
        assertEquals(listOf("a", "c"), shown(TickedRows.merge(after, ticked, now + 3_000)))
    }

    @Test
    fun severalTickedRowsKeepTheirPlacesAndEachExpiresOnItsOwn() {
        val first = tick(snapshot("a", "b", "c"), "b")
        val second = tick(TickedRows.merge(snapshot("a", "c"), listOf(first), now + 1_000), "a", now + 1_000)
        val both = listOf(first, second)
        val after = snapshot("c")
        assertEquals(listOf("a*", "b*", "c"), shown(TickedRows.merge(after, both, now + 1_500)))
        assertEquals(listOf("a*", "c"), shown(TickedRows.merge(after, both, now + 3_500)))
        assertEquals(listOf("c"), shown(TickedRows.merge(after, both, now + 4_000)))
    }

    @Test
    fun theRowAboveExpiringFirstLeavesTheOneBelowInPlace() {
        val first = tick(snapshot("a", "b", "c"), "a")
        val second = tick(TickedRows.merge(snapshot("b", "c"), listOf(first), now + 1_000), "b", now + 1_000)
        assertEquals(listOf("b*", "c"), shown(TickedRows.merge(snapshot("c"), listOf(first, second), now + 3_500)))
    }

    @Test
    fun aRepeatingTaskShowsAtItsNextDateOnlyAfterTheStruckRowGoes() {
        val ticked = listOf(tick(snapshot("a", "b"), "a"))
        // The same Task, moved to the end by its new date.
        val after = snapshot("b", "a")
        assertEquals(listOf("a*", "b"), shown(TickedRows.merge(after, ticked, now)))
        assertEquals(listOf("b", "a"), shown(TickedRows.merge(after, ticked, now + 3_000)))
    }

    @Test
    fun tickingTheLastTaskKeepsItInsteadOfTheEmptyState() {
        val ticked = listOf(tick(snapshot("a"), "a"))
        val merged = TickedRows.merge(snapshot(), ticked, now)
        assertNull(merged.empty)
        assertEquals(listOf("a*"), shown(merged))
        assertEquals("Inbox zero", TickedRows.merge(snapshot(), ticked, now + 3_000).empty?.title)
    }

    @Test
    fun aGroupThatEmptiedComesBackWhereItWas() {
        val before = Snapshot(
            "today", "Today",
            listOf(
                Group("Overdue", Tone.OVERDUE, listOf(row("a"))),
                Group("Today", Tone.NORMAL, listOf(row("b"))),
            ),
            null,
        )
        val after = before.copy(groups = before.groups.drop(1))
        val merged = TickedRows.merge(after, listOf(tick(before, "a")), now)
        assertEquals(listOf("Overdue", "Today"), merged.groups.map { it.heading })
        assertEquals(Tone.OVERDUE, merged.groups[0].tone)
        assertEquals(listOf("a*", "b"), shown(merged))
    }

    @Test
    fun anotherViewsTickedRowsAreNotShown() {
        val ticked = listOf(tick(snapshot("a"), "a"))
        val today = snapshot().copy(view = "today")
        assertEquals(today, TickedRows.merge(today, ticked, now))
    }

    @Test
    fun nothingIsCapturedForATaskThatIsNotShownOrAlreadyStruck() {
        assertNull(TickedRows.capture(snapshot("a"), "zz", now))
        val struck = TickedRows.merge(snapshot(), listOf(tick(snapshot("a"), "a")), now)
        assertNull(TickedRows.capture(struck, "a", now))
    }

    @Test
    fun theClockDecidesSoADeadProcessCannotLeaveARowStruck() {
        val until = tick(snapshot("a"), "a").until
        assertEquals(now + 3_000, until)
        assertTrue(TickedRows.isShown(until, now))
        assertFalse(TickedRows.isShown(until, now + 3_000))
        // A clock set back a day must not keep it either.
        assertFalse(TickedRows.isShown(until, now - 86_400_000L))
    }

    @Test
    fun theThreeSecondsRestartWhenTheRowIsDrawn() {
        val ticked = tick(snapshot("a"), "a")
        assertEquals(now + 1_400 + 3_000, ticked.startedAt(now + 1_400).until)
        val grace = ticked.startedAt(now, TickedRows.DIALOG_GRACE_MS)
        assertEquals(now + 3_500, grace.until)
        assertTrue(TickedRows.isShown(grace.until, now))
    }

    @Test
    fun theNextRedrawIsAtTheEarliestExpiryStillToCome() {
        val one = tick(snapshot("a", "b"), "a", now)
        val two = tick(snapshot("a", "b"), "b", now + 1_000)
        assertEquals(now + 3_000, TickedRows.nextExpiry(listOf(two, one), now + 500))
        assertEquals(now + 4_000, TickedRows.nextExpiry(listOf(two, one), now + 3_000))
        assertNull(TickedRows.nextExpiry(listOf(two, one), now + 4_000))
    }

    @Test
    fun tickedRowsRoundTripThroughJson() {
        val before = Snapshot(
            "upcoming", "Upcoming",
            listOf(
                Group(
                    "Today", Tone.NORMAL,
                    listOf(
                        TaskRow("a", "A", "p1", true, RowDate("Today", DateTone.TODAY), true, true, 2, RowList("Home", "🏠", false), childDone = 1, childTotal = 3, parentTitle = "Trip"),
                        row("b").copy(date = RowDate("09:30", DateTone.NORMAL, timeOnly = true)),
                    ),
                ),
            ),
            null,
        )
        val ticked = listOf(tick(before, "a"), tick(before, "b"))
        assertEquals(ticked, TickedRows.fromJson(TickedRows.toJson(ticked)))
        for (bad in listOf(null, "", "nope", "{}")) assertTrue(TickedRows.fromJson(bad).isEmpty())
    }

    @Test
    fun aRowStruckAtOnceIsNotYetDone() {
        // The open-steps dialog strikes the row before the write: that write must still happen.
        val marked = listOf(tick(snapshot("a", "b"), "a"))
        assertEquals(marked, TickedRows.live(marked, "a", now))
        assertFalse(TickedRows.isDone(marked, "a", now))
        val done = marked.map { it.copy(done = true) }
        assertTrue(TickedRows.isDone(done, "a", now))
        assertFalse(TickedRows.isDone(done, "b", now))
        assertFalse(TickedRows.isDone(done, "a", now + 3_000))
        assertTrue(TickedRows.live(done, "a", now + 3_000).isEmpty())
        assertEquals(done, TickedRows.fromJson(TickedRows.toJson(done)))
    }

    @Test
    fun onlyATaskThatMayStillHaveOpenStepsWaitsForTheAnswer() {
        val plain = listOf(tick(snapshot("a"), "a"))
        val noted = plain.map { it.copy(row = it.row.copy(hasNotes = true)) }
        assertTrue(TickedRows.canMark(plain, null))
        assertFalse(TickedRows.canMark(noted, null))
        // The dialog's answer is given: nothing left to ask.
        assertTrue(TickedRows.canMark(noted, true))
        assertTrue(TickedRows.canMark(noted, false))
        assertFalse(TickedRows.canMark(emptyList(), true))
    }

    @Test
    fun nothingIsKeptAheadOfTheWriteWhileTheTaskMayStillAsk() {
        val plain = listOf(tick(snapshot("a"), "a"))
        val noted = plain.map { it.copy(row = it.row.copy(hasNotes = true)) }
        // Kept rows show on any redraw, so a Task that may ask about open steps keeps none.
        assertTrue(TickedRows.toStrike(noted, null, now).isEmpty())
        val kept = plain.map { it.startedAt(now, TickedRows.DIALOG_GRACE_MS) }
        assertEquals(kept, TickedRows.toStrike(plain, null, now))
        assertEquals(1, TickedRows.toStrike(noted, false, now).size)
    }
}
