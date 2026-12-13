package com.hemang.mnemora.widget

/** A view the picker offers, and its name. */
data class ViewChoice(val view: String, val label: String)

/** What the view picker offers and how a view is named. */
object ViewChoices {
    val defaults: List<ViewChoice> = listOf(
        ViewChoice("inbox", "Inbox"),
        ViewChoice("today", "Today"),
        ViewChoice("upcoming", "Upcoming"),
        ViewChoice("all", "All"),
    )

    fun of(list: ListChoice) = ViewChoice("list:${list.id}", list.label)

    /** The view's name, or null for a List that is not there. */
    fun label(view: String, lists: List<ListChoice>): String? =
        (defaults + lists.map { of(it) }).firstOrNull { it.view == view }?.label

    /** The Lists section starts open when the current view is one of them. */
    fun listsStartOpen(view: String): Boolean = view.startsWith("list:")

    /** The line under the collapsed Lists section. */
    fun listNames(lists: List<ListChoice>): String = lists.joinToString(", ") { it.label }
}
