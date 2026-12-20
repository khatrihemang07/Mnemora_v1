package com.hemang.mnemora.widget.tasksheet

import com.hemang.mnemora.widget.quickadd.MarkedWord
import com.hemang.mnemora.widget.quickadd.WhenPick

/** The bridge's `sheet`: everything the Task sheet draws, worded and toned by Rust (ADR 0025). */
data class SheetData(
    val id: String,
    /** `open`, `done` or `wont`. */
    val state: String,
    val appTheme: String,
    val list: ListLabel,
    val title: TitleText,
    val checkbox: Checkbox,
    val whenCard: WhenCard,
    val priority: PriorityCard,
    val chips: Chips,
    val notes: Notes,
    val comments: Comments,
    val menu: Menu,
    val history: List<HistoryLine>,
    /** The Task this is a Sub-task of: the header's second crumb. */
    val parent: SheetParent? = null,
    val subtasks: Subtasks = Subtasks(0, 0, emptyList()),
    /** The most a file may weigh, in bytes: Rust's limit, as the snapshot says. */
    val fileLimitBytes: Long = 0,
) {
    val isOpen: Boolean get() = state == "open"
}

/** The Task's List; [id] null is the Inbox. */
data class ListLabel(val id: String?, val name: String, val emoji: String?)

data class TitleText(val raw: String, val plain: String, val spans: List<Inline>)

/** [tone] is `plain`, `p1`, `p2`, `p3` or `overdue`. */
data class Checkbox(val checked: Boolean, val wont: Boolean, val tone: String)

/** [tone] is `none`, `today`, `tomorrow`, `week`, `far` or `overdue`. */
data class WhenCard(val label: String, val tone: String, val time: String?, val repeats: Boolean, val enabled: Boolean, val value: WhenPick)

data class PriorityTile(val value: Int, val tile: String, val name: String, val current: Boolean)

data class PriorityCard(val value: Int, val name: String, val showCard: Boolean, val enabled: Boolean, val options: List<PriorityTile>)

/** Which chips show, for what is unset. */
data class Chips(val notes: Boolean, val priority: Boolean)

/**
 * One file attached to a Comment or the notes (ADR 0030). [path] and [thumbPath] are on this phone
 * (none while the file has not arrived by sync, shown with a cloud badge); [arrives] is what a tap
 * says then. Rust words [sizeText].
 */
data class AttachedFile(
    val id: String,
    val sha256: String,
    val name: String,
    val mime: String,
    val size: Long,
    val sizeText: String,
    val isImage: Boolean,
    val path: String?,
    val thumbPath: String?,
    val filePresent: Boolean,
    val arrives: String,
)

data class Notes(val raw: String, val empty: Boolean, val blocks: List<Block>, val files: List<AttachedFile> = emptyList())

data class Comment(
    val id: String,
    val raw: String,
    val spans: List<Inline>,
    val stamp: String,
    val foldStamp: String,
    val files: List<AttachedFile> = emptyList(),
)

/** What a file is attached to, for Remove. */
sealed interface FileOwner {
    data object Notes : FileOwner

    data class OnComment(val id: String) : FileOwner
}

/** A file brought into the store by `import_file`: [staged] is sent back verbatim with the Comment. */
data class Imported(val staged: String, val sizeText: String, val thumbPath: String?)

/** The Task a Sub-task hangs below; tapping its crumb opens its sheet. */
data class SheetParent(val id: String, val title: String)

/** [tone] is `today`, `tomorrow`, `week`, `far` or `overdue`. */
data class SubtaskDate(val label: String, val tone: String)

/** One row of the Sub-tasks section. [state] is `open`, `done` or `wont`. */
data class Subtask(val id: String, val plain: String, val spans: List<Inline>, val checkbox: Checkbox, val state: String, val date: SubtaskDate?) {
    val isOpen: Boolean get() = state == "open"
}

/** The "Sub-tasks done/total" section: its direct Sub-tasks, closed ones too. */
data class Subtasks(val done: Int, val total: Int, val rows: List<Subtask>)

/** The question before deleting a Task that has Sub-tasks. */
data class Confirm(val title: String, val message: String)

/** Oldest first. */
data class Comments(val count: Int, val showAll: Boolean, val list: List<Comment>)

data class Menu(
    val created: String,
    val done: String?,
    val repeating: Boolean,
    val skip: String?,
    val wontDo: Boolean,
    val link: String,
    val linkCopied: String,
    /** "Move to…" shows: a Sub-task stays in its parent's List. */
    val canMove: Boolean = true,
    /** Delete asks first, naming the Sub-tasks that go with the Task. */
    val deleteConfirm: Confirm? = null,
)

data class HistoryLine(val line: String, val at: String, val kind: String, val device: String?)

/** One block of the notes' Markdown. */
sealed interface Block {
    data class Paragraph(val c: List<Inline>) : Block

    data class Heading(val level: Int, val c: List<Inline>) : Block

    data class Quote(val c: List<Block>) : Block

    data object Rule : Block

    data class Code(val s: String) : Block

    data class ListBlock(val ordered: Boolean, val start: Int, val items: List<ListItem>) : Block
}

/** A Checklist box: whether it is ticked and its 0-based line in the source. */
data class TaskMark(val checked: Boolean, val line: Int)

data class ListItem(val task: TaskMark?, val c: List<Block>)

sealed interface Inline {
    data class Text(val s: String) : Inline

    data class Code(val s: String) : Inline

    data class Strong(val c: List<Inline>) : Inline

    data class Em(val c: List<Inline>) : Inline

    data class Del(val c: List<Inline>) : Inline

    data class Highlight(val c: List<Inline>) : Inline

    data class Link(val href: String, val c: List<Inline>) : Inline
}

/** A toast; [undo] is its Undo's JSON, sent back unread, or null when there is nothing to undo. */
data class Toast(val message: String, val undo: String?)

/** The question before completing a Task with open steps. */
data class Ask(val title: String, val message: String, val count: Int)

data class SheetReply(
    val sheet: SheetData?,
    val toast: Toast?,
    val ask: Ask?,
    /** Nothing was written because the sheet drew something older. */
    val stale: Boolean,
    val close: Boolean,
    val message: String?,
) {
    /** Todo data may have changed. */
    val wrote: Boolean get() = ask == null && !stale
}

/** The Edit task view as typed, for the bridge's `read_edit`. */
data class EditReading(
    val dirty: Boolean,
    val savable: Boolean,
    val titleLimit: String?,
    val spans: List<MarkedWord>,
    val alternatives: List<MarkedWord>,
    val ignored: List<MarkedWord>,
)

data class ListRow(val id: String?, val name: String, val emoji: String?, val current: Boolean)

/** What the bridge answered. */
sealed interface SheetResult<out T> {
    data class Ok<T>(val value: T) : SheetResult<T>

    data class NotFound(val message: String) : SheetResult<Nothing>

    data object NotSetUp : SheetResult<Nothing>

    data object NeedsUpdate : SheetResult<Nothing>

    /** Anything else; [message] is Rust's own words when it gave any. */
    data class Failed(val message: String?) : SheetResult<Nothing>
}
