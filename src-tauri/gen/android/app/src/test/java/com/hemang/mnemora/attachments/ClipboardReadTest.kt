package com.hemang.mnemora.attachments

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class ClipboardReadTest {
    private val copy = AttachmentFiles.Picked("/c/a.png", "a.png", 12)

    @Test
    fun urisFoundButNoneReadableIsUnreadable() {
        val read = ClipboardRead.of(2, emptyList())
        assertEquals(ClipboardRead.UNREADABLE, read.reason)
        assertEquals("unreadable", read.reason)
    }

    @Test
    fun nothingFoundIsNotAFailure() {
        assertNull(ClipboardRead.of(0, emptyList()).reason)
    }

    @Test
    fun aReadableCopyHasNoReason() {
        val read = ClipboardRead.of(2, listOf(copy))
        assertNull(read.reason)
        assertEquals(listOf(copy), read.files)
    }
}
