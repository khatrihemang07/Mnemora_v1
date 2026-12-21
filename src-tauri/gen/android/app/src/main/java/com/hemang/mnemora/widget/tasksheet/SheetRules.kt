package com.hemang.mnemora.widget.tasksheet

import com.hemang.mnemora.widget.quickadd.CardRules

/** What a tap on the "Comments N" row does. */
enum class FoldTap { OPEN_COMPOSER, UNFOLD, FOLD }

/** What a reply still owes the person once the sheet is closing. */
data class Parting(val toast: Toast? = null, val words: String? = null, val failed: Boolean = false)

/** The Task sheet's pure rules, ported from the app's phone sheets (ADR 0025). Lengths are px. */
object SheetRules {
    private const val OPEN_SHARE = 0.64f
    private const val COMMENTS_SHARE = 0.8f
    const val FIT_SHARE = 0.62f

    /** The ⋯ menu of a repeating Task is long: it may stand taller, so Delete is not cut. */
    const val MENU_SHARE = 0.85f

    /** The app's composer limit. */
    const val COMMENT_LIMIT = 5000

    fun openHeight(screen: Float): Float = OPEN_SHARE * screen

    fun commentsHeight(screen: Float): Float = COMMENTS_SHARE * screen

    /** A menu or picker: as tall as its content, at most [share] of the screen. */
    fun fitHeight(screen: Float, content: Float, share: Float = FIT_SHARE): Float = minOf(content, share * screen)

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

    fun canSend(draft: String): Boolean = draft.isNotBlank() && codePoints(draft.trim()) <= COMMENT_LIMIT

    /** As Rust counts a Comment's characters: an emoji is one, not two. */
    private fun codePoints(text: String): Int = text.codePointCount(0, text.length)

    /**
     * What of [incoming] the composer takes in place of [replaced], with [rest] around it: null for
     * all of it, else as much as fits. Text already there is never cut.
     */
    fun fitComment(rest: String, replaced: String, incoming: String): String? {
        val room = maxOf(COMMENT_LIMIT - codePoints(rest), codePoints(replaced))
        if (codePoints(incoming) <= room) return null
        return incoming.substring(0, incoming.offsetByCodePoints(0, room))
    }

    /** Whether a tap at [x] is on a Checklist box, in the [marker] px before the words at [textLeft]. */
    fun onBox(x: Float, textLeft: Float, marker: Float): Boolean = x >= textLeft - marker && x < textLeft

    fun parting(result: SheetResult<SheetReply>): Parting = when (result) {
        is SheetResult.Ok -> result.value.toast?.let {
            // Only a toast with an Undo goes on over home; one that just says what happened is a system toast.
            if (it.undo != null) Parting(toast = it) else Parting(words = it.message)
        } ?: Parting(words = result.value.message)
        is SheetResult.NotFound -> Parting(words = result.message)
        is SheetResult.Failed -> Parting(words = result.message, failed = true)
        SheetResult.NotSetUp, SheetResult.NeedsUpdate -> Parting(failed = true)
    }

    /** Leaving the Edit task view asks when anything differs from what it opened with, compared exactly. */
    fun dirty(title: String, notes: String, baseTitle: String, baseNotes: String): Boolean =
        title != baseTitle || notes != baseNotes

    /** Whether Save is offered; [limit] is Rust's "Title limit" line while the title is too long. */
    fun savable(title: String, notes: String, baseTitle: String, baseNotes: String, limit: String?): Boolean =
        dirty(title, notes, baseTitle, baseNotes) && title.isNotBlank() && limit == null && !CardRules.overLimit(title)
}
