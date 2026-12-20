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
        row.date != null || row.repeats || row.hasNotes || row.comments > 0 || row.list != null ||
            row.childTotal > 0 || row.parentTitle != null

    /** The `⤷ done/total` count of a parent, or null for a Task without Sub-tasks. */
    fun childCount(row: TaskRow): String? = if (row.childTotal > 0) "${row.childDone}/${row.childTotal}" else null

    fun glyph(list: RowList): ListGlyph = when {
        !list.emoji.isNullOrEmpty() -> ListGlyph.Emoji(list.emoji)
        list.inbox -> ListGlyph.Inbox
        else -> ListGlyph.PlainList
    }

    /** The Priority whose colour a compact row's bar takes, or null for no bar. */
    fun bar(row: TaskRow): String? = row.ring.takeIf { it != "none" }
}
