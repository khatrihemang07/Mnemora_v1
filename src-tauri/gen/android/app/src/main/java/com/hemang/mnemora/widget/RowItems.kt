package com.hemang.mnemora.widget

/** One line of the widget's list: a group heading or a Task. */
sealed interface Item {
    /** [dimmed] for an Upcoming day with nothing in it; [reschedule] draws the red link at its end. */
    data class Heading(val text: String, val tone: Tone, val dimmed: Boolean, val reschedule: Boolean = false) : Item

    data class Task(val row: TaskRow) : Item

    /** The last line of a list that was cut: [hidden] more Tasks, and a tap opens the view. */
    data class More(val hidden: Int) : Item
}

object RowItems {
    /** Most lines a RemoteViews collection should carry, the More line included. */
    const val MAX_ITEMS = 80

    private fun lines(view: String, groups: List<Group>): List<Item> {
        // Today with nothing Overdue is one run under a header that already says Today.
        val bare = view == "today" && groups.size == 1 && groups[0].tone == Tone.NORMAL
        val items = ArrayList<Item>()
        for (group in groups) {
            if (!bare) group.heading?.let { items.add(Item.Heading(it, group.tone, group.rows.isEmpty(), group.reschedule)) }
            for (row in group.rows) items.add(Item.Task(row))
        }
        return items
    }

    /**
     * The snapshot's groups as a flat list of lines. Past [max] lines the list is cut and ends with
     * a [Item.More] line counting the Tasks left off, so nothing disappears without a word.
     */
    fun flatten(view: String, groups: List<Group>, max: Int = MAX_ITEMS): List<Item> {
        val items = lines(view, groups)
        if (items.size <= max) return items
        val kept = items.subList(0, max - 1).toMutableList()
        while (kept.lastOrNull() is Item.Heading) kept.removeAt(kept.size - 1)
        kept.add(Item.More(items.count { it is Item.Task } - kept.count { it is Item.Task }))
        return kept
    }
}
