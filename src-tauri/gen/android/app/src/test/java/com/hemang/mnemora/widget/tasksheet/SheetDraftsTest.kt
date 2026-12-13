package com.hemang.mnemora.widget.tasksheet

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class SheetDraftsTest {
    private val edit = EditFields("new", "typed", "old", "", listOf("friday"), mapOf("when" to "monday"))
    private val comment = CommentDraft("half a thought", editingId = null, sending = false)

    private fun restore(draft: SheetDraft, title: String = "old", notes: String = "", comments: Map<String, String> = emptyMap()) =
        SheetDrafts.restore(draft, title, notes, comments)

    @Test
    fun aDraftComesBackAsItWasLeft() {
        val draft = SheetDraft(edit, CommentDraft("words", "c1", sending = true))
        assertEquals(draft, SheetDrafts.fromJson(SheetDrafts.toJson(draft)))
        assertEquals(SheetDraft(), SheetDrafts.fromJson(null))
        assertEquals(SheetDraft(), SheetDrafts.fromJson("not json"))
    }

    @Test
    fun unsavedWorkIsRestored() {
        assertEquals(SheetDraft(edit, comment), restore(SheetDraft(edit, comment)))
    }

    @Test
    fun anEditThatChangesNothingOrIsAlreadyStoredIsDropped() {
        assertNull(restore(SheetDraft(edit = EditFields("old", "", "old", ""))).edit)
        assertNull(restore(SheetDraft(edit = edit), title = "new", notes = "typed").edit)
    }

    @Test
    fun aCommentBeingEditedGoesWithItsCommentAndOneAlreadyStoredIsDropped() {
        val editing = SheetDraft(comment = CommentDraft("changed", "c1", sending = false))
        assertEquals(editing, restore(editing, comments = mapOf("c1" to "first")))
        assertNull(restore(editing).comment)
        assertNull(restore(editing, comments = mapOf("c1" to "changed")).comment)
        assertNull(restore(SheetDraft(comment = CommentDraft("   ", null, sending = false))).comment)
    }

    @Test
    fun aCommentSentAsTheSheetWentAwayIsNotOfferedTwice() {
        val sent = SheetDraft(comment = CommentDraft("ok ", null, sending = true))
        assertNull(restore(sent, comments = mapOf("c1" to "ok")).comment)
        // Typed again on purpose, not yet sent.
        val typed = SheetDraft(comment = CommentDraft("ok", null, sending = false))
        assertEquals(typed, restore(typed, comments = mapOf("c1" to "ok")))
    }
}
