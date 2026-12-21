package com.hemang.mnemora.widget.tasksheet

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class SheetRulesTest {
    @Test
    fun theTaskSheetOpensAt64PercentAndCommentsAt80() {
        assertEquals(640f, SheetRules.openHeight(1000f), 0.01f)
        assertEquals(800f, SheetRules.commentsHeight(1000f), 0.01f)
    }

    @Test
    fun aMenuIsAsTallAsItsContentUpTo62Percent() {
        assertEquals(300f, SheetRules.fitHeight(1000f, 300f), 0.01f)
        assertEquals(620f, SheetRules.fitHeight(1000f, 900f), 0.01f)
        assertEquals(850f, SheetRules.fitHeight(1000f, 900f, SheetRules.MENU_SHARE), 0.01f)
    }

    @Test
    fun theCompactBarShowsOnceTheTitleCardHasPassedUnderIt() {
        // The title card ends 200 px down the content; the bar covers the sheet's first 52 px.
        assertFalse(SheetRules.compactBar(scrollY = 147, titleBottom = 200, barBottom = 52))
        assertTrue(SheetRules.compactBar(scrollY = 148, titleBottom = 200, barBottom = 52))
    }

    @Test
    fun theFoldOpensCommentsWhenThereAreNoneElseUnfoldsTheNewest() {
        assertEquals(FoldTap.OPEN_COMPOSER, SheetRules.foldTap(open = false, count = 0))
        assertEquals(FoldTap.UNFOLD, SheetRules.foldTap(open = false, count = 2))
        assertEquals(FoldTap.FOLD, SheetRules.foldTap(open = true, count = 2))
    }

    @Test
    fun sendNeedsWordsWithinTheLimit() {
        assertFalse(SheetRules.canSend("  \n "))
        assertTrue(SheetRules.canSend("hi"))
        assertFalse(SheetRules.canSend("a".repeat(5001)))
    }

    @Test
    fun saveIsOfferedForAChangeThatCanBeStored() {
        assertFalse(SheetRules.savable("a", "", "a", "", limit = null))
        assertTrue(SheetRules.savable("a", "x", "a", "", limit = null))
        assertFalse(SheetRules.savable("  ", "x", "a", "", limit = null))
        assertFalse(SheetRules.savable("b", "", "a", "", limit = "Title limit: 501 / 500"))
    }

    @Test
    fun aChecklistItemTicksOnItsBoxOnly() {
        // The item's words start 100 px in; its box has the 40 px margin before them.
        assertTrue(SheetRules.onBox(x = 60f, textLeft = 100f, marker = 40f))
        assertTrue(SheetRules.onBox(x = 99f, textLeft = 100f, marker = 40f))
        assertFalse(SheetRules.onBox(x = 100f, textLeft = 100f, marker = 40f))
        assertFalse(SheetRules.onBox(x = 400f, textLeft = 100f, marker = 40f))
        assertFalse(SheetRules.onBox(x = 59f, textLeft = 100f, marker = 40f))
    }

    @Test
    fun theCommentLimitCountsCodePointsAsRustDoes() {
        val emoji = "\uD83D\uDE00"
        assertTrue(SheetRules.canSend(emoji.repeat(5000)))
        assertFalse(SheetRules.canSend(emoji.repeat(5001)))
        assertNull(SheetRules.fitComment(rest = emoji.repeat(4999), replaced = "", incoming = emoji))
        assertEquals(emoji, SheetRules.fitComment(rest = emoji.repeat(4999), replaced = "", incoming = emoji + emoji))
        assertEquals("", SheetRules.fitComment(rest = "a".repeat(5000), replaced = "", incoming = "b"))
    }

    @Test
    fun aCommentAlreadyTooLongIsNeverCut() {
        // Replacing as much as was there is allowed; only growth is refused.
        assertNull(SheetRules.fitComment(rest = "a".repeat(5005), replaced = "word", incoming = "text"))
        assertEquals("text", SheetRules.fitComment(rest = "a".repeat(5005), replaced = "word", incoming = "texts"))
    }

    @Test
    fun aReplyToAClosingSheetStillHandsOverItsUndoAndItsErrors() {
        val toast = Toast("Deleted", "{}")
        // A toast with nothing to undo is only said, not kept over home.
        val said = Toast("Reopened “Trip” too", null)
        fun reply(toast: Toast?, message: String?) = SheetResult.Ok(SheetReply(null, toast, null, false, true, message))
        assertEquals(Parting(toast = toast), SheetRules.parting(reply(toast, "ignored")))
        assertEquals(Parting(words = "Reopened “Trip” too"), SheetRules.parting(reply(said, null)))
        assertEquals(Parting(words = "Done"), SheetRules.parting(reply(null, "Done")))
        assertEquals(Parting(words = "Gone"), SheetRules.parting(SheetResult.NotFound("Gone")))
        assertEquals(Parting(words = "No", failed = true), SheetRules.parting(SheetResult.Failed("No")))
        assertEquals(Parting(failed = true), SheetRules.parting(SheetResult.NeedsUpdate))
    }
}
