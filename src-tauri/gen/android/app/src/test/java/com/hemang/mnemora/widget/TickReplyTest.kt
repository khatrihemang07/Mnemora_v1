package com.hemang.mnemora.widget

import org.junit.Assert.assertEquals
import org.junit.Test

class TickReplyTest {
    @Test
    fun readsACompletion() {
        assertEquals(TickReply.Completed, ReplyParser.parseTick("""{"ok":{"kind":"completed"}}"""))
    }

    @Test
    fun readsTheOpenStepsQuestion() {
        val reply = ReplyParser.parseTick("""{"ok":{"kind":"open_steps","task_id":"t1","title":"Pack","count":2}}""")
        assertEquals(TickReply.OpenSteps("t1", "Pack", 2), reply)
    }

    @Test
    fun anythingElseIsAFailure() {
        for (json in listOf(null, "", "nope", """{"err":{"code":"not_found","message":"x"}}""", """{"status":"needs_update"}""", """{"ok":{"kind":"?"}}""")) {
            assertEquals(json, TickReply.Failed, ReplyParser.parseTick(json))
        }
    }
}
