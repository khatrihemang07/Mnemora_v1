package com.hemang.mnemora.widget.tasksheet

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class TickQueueTest {
    private val queue = TickQueue()

    @Test
    fun aSecondTickWaitsAndIsBasedOnTheNotesTheFirstLeft() {
        assertEquals(TickSend(0, true, "v1"), queue.tap(line = 0, checked = true, notes = "v1"))
        assertNull(queue.tap(line = 1, checked = true, notes = "v1"))
        assertEquals(TickSend(1, true, "v2"), queue.answered("v2"))
        assertNull(queue.answered("v3"))
        assertEquals(TickSend(2, true, "v3"), queue.tap(line = 2, checked = true, notes = "v3"))
    }

    @Test
    fun aSecondTapOnABoxStillBeingTickedUnticksIt() {
        queue.tap(line = 0, checked = true, notes = "v1")
        // The box still shows unticked, so the tap asks to tick again.
        queue.tap(line = 0, checked = true, notes = "v1")
        assertEquals(TickSend(0, false, "v2"), queue.answered("v2"))
    }

    @Test
    fun aStaleOrFailedTickDropsWhatWaited() {
        queue.tap(line = 0, checked = true, notes = "v1")
        queue.tap(line = 1, checked = true, notes = "v1")
        assertNull(queue.answered(null))
        assertEquals(TickSend(1, true, "v9"), queue.tap(line = 1, checked = true, notes = "v9"))
    }
}
