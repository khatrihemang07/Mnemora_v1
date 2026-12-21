package com.hemang.mnemora.attachments

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Shares wait in order, and a page that asks mid-copy is owed an answer. */
class ShareQueueTest {
    @Test
    fun twoSharesAreBothKeptAndTakenInOrder() {
        val queue = ShareQueue<String>()
        queue.begin()
        queue.begin()
        assertTrue(queue.finish("first"))
        assertTrue(queue.finish("second"))
        assertEquals("first", queue.take())
        assertEquals("second", queue.take())
        assertNull(queue.take())
    }

    @Test
    fun aPageThatAsksWhileACopyIsRunningIsMarkedWaitingUntilItFinishes() {
        val queue = ShareQueue<String>()
        queue.begin()
        assertNull(queue.take())
        assertTrue(queue.waiting)
        assertTrue("the page is told when the copy is done", queue.finish("shared"))
        assertFalse(queue.waiting)
        assertEquals("shared", queue.take())
    }

    @Test
    fun aShareWithNothingToTakeTellsNobodyAndAnIdlePageIsNotWaiting() {
        val queue = ShareQueue<String>()
        assertNull(queue.take())
        assertFalse(queue.waiting)
        queue.begin()
        assertFalse(queue.finish(null))
    }
}
