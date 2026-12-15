package com.hemang.mnemora.widget.quickadd

import kotlin.math.max
import kotlin.math.roundToInt

/**
 * The pure rules of the docked Quick add card, ported from the app's `quick-add-card.ts` and
 * `capture.ts` (`captureLeave`, `titleLimit`). Lengths are dp.
 */
object CardRules {
    private const val CLOSE_PULL = 64f
    private const val CLOSE_FLICK = 24f
    private const val CLOSE_FLICK_SPEED = 0.5f
    private const val MAX_SHARE = 0.4f

    /** What the card holds besides the title field. */
    private const val CHROME = 102
    private const val MIN_TITLE = 72
    private const val MIN_DATE_CHIP = 96
    private const val MAX_CHIP = 220

    /** Leaving the card asks first only when there is something to lose. */
    fun hasDraft(text: String, notes: String): Boolean = text.isNotBlank() || notes.isNotBlank()

    /** Whether the title, as it would be stored, is too long to add. */
    fun overLimit(text: String): Boolean = text.trim().let { it.codePointCount(0, it.length) } > CaptureRules.MAX_TITLE

    fun canAdd(text: String, busy: Boolean): Boolean = !busy && text.isNotBlank() && !overLimit(text)

    /** Whether a swipe down of [dy] dp ending at [velocity] dp/ms closes the card. */
    fun swipeCloses(dy: Float, velocity: Float): Boolean =
        dy >= CLOSE_PULL || (dy >= CLOSE_FLICK && velocity >= CLOSE_FLICK_SPEED)

    /** The tallest the title field grows, so the card stays within 40% of the screen above the keyboard. */
    fun titleMaxHeight(screenAboveKeyboard: Int): Int =
        max(MIN_TITLE, (screenAboveKeyboard * MAX_SHARE).roundToInt() - CHROME)

    /**
     * The Date chip's words: the reading's (Rust words them as the app's `whenLook` does: Today,
     * Tomorrow, the weekday, "26 Dec"), "Date" when nothing is set.
     */
    fun dateLabel(fields: QuickFields, label: String): String =
        if (fields.date == null && fields.time == null && !fields.hasRepeat) UNSET_DATE else label

    private const val UNSET_DATE = "Date"

    /**
     * A tap at [offset] of the text [reading] was made from: a tap on a highlight dismisses it (it
     * becomes plain text). Null when the tap is on no highlight. A word's start is on it; its
     * end is not: that is where the caret goes to type on.
     */
    fun tapWord(words: CaptureWords, reading: Reading, offset: Int): CaptureWords? {
        val hit = CaptureRules.spanAt(reading.spans.map { TextSpan(it.start, it.end) }, offset) ?: return null
        return CaptureRules.ignoreWord(words, reading.spans[hit].key)
    }

    /**
     * The widest the date chip gets: what the [strip] leaves after the List chip, so a long dated
     * and repeating label ends in an ellipsis instead of being cut by the strip's edge.
     */
    fun dateChipMaxWidth(strip: Int, listChip: Int, gap: Int): Int =
        (strip - listChip - gap).coerceIn(MIN_DATE_CHIP, MAX_CHIP)
}
