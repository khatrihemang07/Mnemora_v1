package com.hemang.mnemora.widget

/** What stands for a row's List beside its name. */
sealed interface ListGlyph {
    data class Emoji(val text: String) : ListGlyph

    data object Inbox : ListGlyph

    data object PlainList : ListGlyph
}

/** The decisions a row's layout takes from its Task. */
object RowFacts {
    /** A row with nothing to say under its title centres the title instead. */
    fun hasSecondLine(row: TaskRow): Boolean =
        row.date != null || row.repeats || row.hasNotes || row.comments > 0 || row.list != null

    fun glyph(list: RowList): ListGlyph = when {
        !list.emoji.isNullOrEmpty() -> ListGlyph.Emoji(list.emoji)
        list.inbox -> ListGlyph.Inbox
        else -> ListGlyph.PlainList
    }

    /** `09:30` or `9:30 PM`, as the bridge words a time with no day beside it (`format_hm`). */
    private val TIME_ONLY = Regex("""\d{1,2}:\d{2}( [AP]M)?""")

    /** Whether a row's date line is a time alone: it takes the clock, as the app's rows do. */
    fun isTimeOnly(text: String): Boolean = TIME_ONLY.matches(text)

    /** The Priority whose colour a compact row's bar takes, or null for no bar. */
    fun bar(row: TaskRow): String? = row.ring.takeIf { it != "none" }
}
