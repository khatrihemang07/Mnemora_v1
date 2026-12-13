package com.hemang.mnemora.widget.tasksheet

import com.hemang.mnemora.widget.quickadd.CardRules

/** What a tap on the "Comments N" row does. */
enum class FoldTap { OPEN_COMPOSER, UNFOLD, FOLD }

/** The Task sheet's pure rules, ported from the app's phone sheets (ADR 0025). Lengths are px. */
object SheetRules {
    private const val OPEN_SHARE = 0.64f
    private const val COMMENTS_SHARE = 0.8f
    private const val FIT_SHARE = 0.62f

    /** The app's composer limit. */
    const val COMMENT_LIMIT = 5000

    fun openHeight(screen: Float): Float = OPEN_SHARE * screen

    fun commentsHeight(screen: Float): Float = COMMENTS_SHARE * screen

    /** A menu or picker: as tall as its content, at most 62% of the screen. */
    fun fitHeight(screen: Float, content: Float): Float = minOf(content, FIT_SHARE * screen)

    /**
     * Whether the compact bar shows: the sheet's content has scrolled so far that the title card,
     * ending [titleBottom] down the content, is wholly under the bar, which ends [barBottom] below
     * the sheet's top.
     */
    fun compactBar(scrollY: Int, titleBottom: Int, barBottom: Int): Boolean =
        scrollY > 0 && scrollY >= titleBottom - barBottom

    fun foldTap(open: Boolean, count: Int): FoldTap = when {
        open -> FoldTap.FOLD
        count == 0 -> FoldTap.OPEN_COMPOSER
        else -> FoldTap.UNFOLD
    }

    fun canSend(draft: String): Boolean = draft.isNotBlank() && draft.trim().length <= COMMENT_LIMIT

    /** Leaving the Edit task view asks when anything differs from what it opened with, compared exactly. */
    fun dirty(title: String, notes: String, baseTitle: String, baseNotes: String): Boolean =
        title != baseTitle || notes != baseNotes

    /** Whether Save is offered; [limit] is Rust's "Title limit" line while the title is too long. */
    fun savable(title: String, notes: String, baseTitle: String, baseNotes: String, limit: String?): Boolean =
        dirty(title, notes, baseTitle, baseNotes) && title.isNotBlank() && limit == null && !CardRules.overLimit(title)
}
