package com.hemang.mnemora.widget.tasksheet

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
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
}
