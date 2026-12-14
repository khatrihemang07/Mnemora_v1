package com.hemang.mnemora.widget.quickadd

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class RescheduleRepliesTest {
    @Test
    fun readsHowManyMovedAndTheToastsWords() {
        val reply = RescheduleReplies.read("""{"ok":{"moved":3,"message":"Scheduled for Tue 15 Dec."}}""")
        assertEquals(QuickResult.Ok(Rescheduled(3, "Scheduled for Tue 15 Dec.")), reply)
    }

    @Test
    fun anErrorKeepsRustsWords() {
        val reply = RescheduleReplies.read("""{"err":{"code":"validation","message":"That date is in the past"}}""")
        assertEquals(QuickResult.Failed("That date is in the past"), reply)
    }

    @Test
    fun noReplyIsAFailureWithoutWords() {
        assertTrue(RescheduleReplies.read(null) is QuickResult.Failed)
    }
}
