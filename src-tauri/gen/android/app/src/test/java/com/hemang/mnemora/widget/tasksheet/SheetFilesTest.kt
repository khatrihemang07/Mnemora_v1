package com.hemang.mnemora.widget.tasksheet

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.ZoneId

/** The sheet's files: what Rust says of them, what is asked about them, and the composer's chips. */
class SheetFilesTest {
    private val file = """
        {"id":"a1","sha256":"ab","name":"beach.png","mime":"image/png","size":70,"size_text":"70 B",
         "is_image":true,"path":"/data/a/ab","thumb_path":"/data/a/ab.thumb.jpg","file_present":true,
         "arrives":"Arrives when your other device syncs"}
    """
    private val cloud = """
        {"id":"a2","sha256":"cd","name":"plan.pdf","mime":"application/pdf","size":2000,"size_text":"2 KB",
         "is_image":false,"path":null,"thumb_path":null,"file_present":false,
         "arrives":"Arrives when your other device syncs"}
    """

    @Test
    fun aFileReadsWithItsPathsAndSizeWordsAndACloudOneHasNoPath() {
        val files = SheetReplies.files(org.json.JSONArray("[$file,$cloud]"))
        assertEquals("beach.png", files[0].name)
        assertEquals("/data/a/ab.thumb.jpg", files[0].thumbPath)
        assertTrue(files[0].isImage && files[0].filePresent)
        assertEquals("70 B", files[0].sizeText)
        assertNull(files[1].path)
        assertFalse(files[1].filePresent)
        assertEquals("Arrives when your other device syncs", files[1].arrives)
        assertTrue(SheetReplies.files(null).isEmpty())
    }

    @Test
    fun anImportAnswersWithTheStagedFileToSendBackAndWhereItsThumbnailIs() {
        val reply = """{"ok":{"staged":{"sha256":"ab","name":"beach.png"},"size_text":"70 B","thumb_path":"/t.jpg","limit":26214400}}"""
        val imported = (SheetReplies.imported(reply) as SheetResult.Ok).value
        assertEquals("ab", JSONObject(imported.staged).getString("sha256"))
        assertEquals("/t.jpg", imported.thumbPath)
        val over = SheetReplies.imported("""{"err":{"code":"validation","message":"Over 25 MB: not sent"}}""")
        assertEquals("Over 25 MB: not sent", (over as SheetResult.Failed).message)
    }

    @Test
    fun aCommentWithFilesIsSentWithTheStagedFilesVerbatim() {
        val staged = """{"sha256":"ab","name":"beach.png","mime":"image/png","size":70,"width":1,"height":1,"thumb":true}"""
        val sent = JSONObject(SheetRequests.request("t1", SheetAction.CommentAdd("", listOf(staged)), 0L, ZoneId.of("UTC")))
        val action = sent.getJSONObject("action")
        assertEquals("comment_add", action.getString("type"))
        assertEquals("ab", action.getJSONArray("files").getJSONObject(0).getString("sha256"))
        val edit = JSONObject(
            SheetRequests.request("t1", SheetAction.CommentEdit("c1", "x", listOf(staged), listOf("a1")), 0L, ZoneId.of("UTC")),
        ).getJSONObject("action")
        assertEquals("a1", edit.getJSONArray("remove").getString(0))
        assertEquals(1, edit.getJSONArray("add").length())
    }

    @Test
    fun removingAFileNamesItsOwnerAndTheNameForTheToast() {
        val onComment = SheetRequests.action(SheetAction.FileRemove(FileOwner.OnComment("c1"), "a1", "beach.png"))
        assertEquals("file_remove", onComment.getString("type"))
        assertEquals("comment", onComment.getString("owner"))
        assertEquals("c1", onComment.getString("comment_id"))
        val onNotes = SheetRequests.action(SheetAction.FileRemove(FileOwner.Notes, "a2", "plan.pdf"))
        assertEquals("notes", onNotes.getString("owner"))
        assertTrue(onNotes.isNull("comment_id"))
    }

    @Test
    fun theNotesPaperclipSendsTheStagedFilesAtOnce() {
        val action = SheetRequests.action(SheetAction.NotesFiles(listOf("""{"sha256":"ab"}""")))
        assertEquals("notes_files", action.getString("type"))
        assertEquals("ab", action.getJSONArray("add").getJSONObject(0).getString("sha256"))
    }

    @Test
    fun theImportRequestNamesThePickedCopy() {
        val request = JSONObject(SheetRequests.importFile("/cache/a.jpg"))
        assertEquals("import_file", request.getString("method"))
        assertEquals("/cache/a.jpg", request.getString("path"))
    }

    @Test
    fun aFileOver25MbKeepsAChipWithTheReasonAndIsNeverSent() {
        val pending = PendingFiles()
        val big = pending.add("movie.mov", 30L * 1024 * 1024)
        assertEquals(PendingFile.State.ERROR, pending.items.single { it.key == big }.state)
        assertEquals("Over 25 MB: not sent", pending.items.single().error)
        assertFalse(pending.hasFiles)
        assertTrue(pending.ready.isEmpty())
    }

    @Test
    fun sendWaitsForFilesBeingReadAndFilesAloneAreEnoughToSend() {
        val pending = PendingFiles()
        assertFalse(canSendComment("", pending, editing = false))
        assertTrue(canSendComment("hi", pending, editing = false))
        val key = pending.add("a.txt", 5)
        assertTrue(pending.busy)
        assertFalse(canSendComment("hi", pending, editing = false))
        pending.stored(key, """{"sha256":"ab"}""", "ab", "5 B", null)
        assertTrue(canSendComment("", pending, editing = false))
        assertEquals(listOf("""{"sha256":"ab"}"""), pending.ready)
        assertTrue(canSendComment("", PendingFiles(), editing = true))
    }

    @Test
    fun theSameFileAddedTwiceIsKeptOnce() {
        val pending = PendingFiles()
        val first = pending.add("a.png", 70)
        val second = pending.add("copy.png", 70)
        assertTrue(pending.stored(first, "{}", "ab", "70 B", null))
        assertFalse(pending.stored(second, "{}", "ab", "70 B", null))
        assertEquals(1, pending.items.size)
    }

    @Test
    fun aFileThatCouldNotBeReadKeepsItsChipUntilItIsTakenOff() {
        val pending = PendingFiles()
        val key = pending.add("a.txt", 5)
        pending.failed(key, "Couldn't add this file")
        assertFalse(pending.busy)
        assertEquals("Couldn't add this file", pending.items.single().error)
        pending.remove(key)
        assertTrue(pending.items.isEmpty())
    }

    @Test
    fun aThumbnailIsDecodedAtTheSizeItIsDrawn() {
        assertEquals(1, ThumbSize.sample(160, 90, 84))
        assertEquals(4, ThumbSize.sample(400, 400, 84))
        assertEquals(8, ThumbSize.sample(4000, 3000, 300))
    }
}
