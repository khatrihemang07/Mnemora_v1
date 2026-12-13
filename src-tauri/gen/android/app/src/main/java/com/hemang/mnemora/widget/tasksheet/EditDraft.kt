package com.hemang.mnemora.widget.tasksheet

import com.hemang.mnemora.widget.quickadd.CaptureRules
import com.hemang.mnemora.widget.quickadd.CaptureWords
import com.hemang.mnemora.widget.quickadd.DeleteStreak
import com.hemang.mnemora.widget.quickadd.MarkedWord
import com.hemang.mnemora.widget.quickadd.QuickContext
import com.hemang.mnemora.widget.quickadd.QuickFields
import com.hemang.mnemora.widget.quickadd.Reading
import com.hemang.mnemora.widget.quickadd.StreakSpan
import com.hemang.mnemora.widget.quickadd.TitleSource
import java.util.concurrent.atomic.AtomicInteger

/**
 * What the Edit task view has been told and what Rust made of the title: the fields it opened
 * with, the decisions about typed words and the last reading (`read_edit`).
 */
class EditDraft(
    private val session: SheetSession,
    val baseTitle: String,
    val baseNotes: String,
    private val title: () -> String,
    private val notes: () -> String,
) : TitleSource {
    private val sequence = AtomicInteger()

    override var words = CaptureWords()
    override var streak: DeleteStreak? = null
    override var reading: Reading? = null
    override var readingFor = ""
        private set
    override var context: QuickContext? = null

    var onReading: () -> Unit = {}

    fun fields() = EditFields(title(), notes(), baseTitle, baseNotes, words.ignored, words.prefer)

    /** Asks Rust what the title means now; a newer ask makes an older answer irrelevant. */
    override fun read() {
        val fields = fields()
        val mine = sequence.incrementAndGet()
        session.readEdit(fields) { result ->
            if (mine == sequence.get()) take((result as? SheetResult.Ok)?.value, fields.title)
        }
    }

    private fun take(got: EditReading?, asked: String) {
        if (got != null) {
            val found = got.spans + got.alternatives + got.ignored
            // A word kept as text by ⌫ shrinks into a new key: keep it as text before it is drawn.
            val carried = CaptureRules.carryStreak(words, streak, found.map { it.streakSpan() })
            if (carried != words) {
                words = carried
                return read()
            }
            // Decisions about words that are gone from the text are forgotten.
            val pruned = CaptureRules.pruneWords(words, found.map { it.key })
            if (pruned != words) {
                words = pruned
                read()
            }
        }
        reading = got?.let {
            Reading(it.spans, it.alternatives, it.ignored, NO_FIELDS, "", false, "", it.titleLimit)
        }
        readingFor = asked
        onReading()
    }

    private fun MarkedWord.streakSpan() = StreakSpan(kind, key, start, end)

    private companion object {
        /** The Edit task view shows no property chips, so its reading carries none. */
        val NO_FIELDS = QuickFields(null, null, 4, null)
    }
}
