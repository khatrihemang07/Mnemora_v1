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
    private const val CHROME = 112
    private const val MIN_TITLE = 72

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
     * A tap on a word at [offset] of the text [reading] was made from: a highlighted word becomes
     * text, a word kept as text is read again, a word that lost is used instead. Null when the tap
     * is on none of them. The end of a word is not the word: that is where the caret goes to type on.
     */
    fun tapWord(words: CaptureWords, reading: Reading, offset: Int): CaptureWords? {
        fun List<MarkedWord>.at() = firstOrNull { offset >= it.start && offset < it.end }
        reading.spans.at()?.let { return CaptureRules.ignoreWord(words, it.key) }
        reading.ignored.at()?.let { return CaptureRules.recogniseAgain(words, it.key) }
        reading.alternatives.at()?.let { return CaptureRules.preferWord(words, WordRef(it.kind, it.key)) }
        return null
    }

    /**
     * The place in an `add` reply's message, "Added “title” to Inbox": the bridge sends no field of
     * its own for it. Null when the message has another shape.
     */
    fun addedPlace(message: String): String? = message.substringAfterLast("” to ", "").ifEmpty { null }
}
