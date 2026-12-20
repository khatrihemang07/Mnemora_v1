package com.hemang.mnemora.attachments

import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class AttachmentFilesTest {
    @Test
    fun aNameLosesFoldersAndControlCharactersButKeepsItsWords() {
        assertEquals("Trip photo.jpg", AttachmentFiles.safeName("DCIM/Camera/Trip photo.jpg"))
        assertEquals("evil.sh", AttachmentFiles.safeName("..\\..\\evil.sh"))
        assertEquals("ab", AttachmentFiles.safeName("a\u0000b"))
        assertEquals("file", AttachmentFiles.safeName(null))
        assertEquals("file", AttachmentFiles.safeName("  ..  "))
        assertEquals(150, AttachmentFiles.safeName("x".repeat(400)).length)
    }

    @Test
    fun aCopyStopsOnceItGoesOverTheCap() {
        val out = ByteArrayOutputStream()
        assertEquals(10L, AttachmentFiles.copyCapped(ByteArrayInputStream(ByteArray(10)), out, 10))
        assertEquals(10, out.size())
        assertEquals(-1L, AttachmentFiles.copyCapped(ByteArrayInputStream(ByteArray(11)), ByteArrayOutputStream(), 10))
    }

    @Test
    fun aFileOverTheLimitIsMarkedTooBigAndOneAtItIsNot() {
        assertTrue(AttachmentFiles.Picked("", "a", AttachmentFiles.MAX_BYTES + 1).tooBig)
        assertFalse(AttachmentFiles.Picked("/x", "a", AttachmentFiles.MAX_BYTES).tooBig)
    }

    @Test
    fun onlyAFileInsideTheRootCounts() {
        val root = File(System.getProperty("java.io.tmpdir"), "attach-root-test").apply { mkdirs() }
        assertTrue(AttachmentFiles.isUnder(root, File(root, "a/b.txt")))
        assertFalse(AttachmentFiles.isUnder(root, File(root, "../elsewhere.txt")))
        assertFalse(AttachmentFiles.isUnder(root, File("/etc/hosts")))
    }

    @Test
    fun theListForThePageNamesPathNameAndSize() {
        val json = AttachmentFiles.toJson(listOf(AttachmentFiles.Picked("/c/a.png", "a.png", 5)))
        val first = org.json.JSONArray(json).getJSONObject(0)
        assertEquals("/c/a.png", first.getString("path"))
        assertEquals("a.png", first.getString("name"))
        assertEquals(5L, first.getLong("size"))
    }
}
