package com.hemang.mnemora.widget.tasksheet

import com.hemang.mnemora.widget.WidgetRequests
import com.hemang.mnemora.widget.quickadd.WhenPick
import org.json.JSONArray
import org.json.JSONObject
import java.time.ZoneId

/** The Edit task view's fields, and what they were when it opened. */
data class EditFields(
    val title: String,
    val notes: String,
    val baseTitle: String,
    val baseNotes: String,
    val ignored: List<String> = emptyList(),
)

/** The two parts of the Edit task view whose changes from other devices can be held back. */
enum class HoldScope(val key: String) { TITLE("title"), NOTES("notes") }

/** One thing asked of or done to the sheet's Task. */
sealed interface SheetAction {
    data object Read : SheetAction

    data class Complete(val tickSteps: Boolean?) : SheetAction

    data object Reopen : SheetAction

    /** The checkbox of a Sub-task row: [tickSteps] answers its open steps. */
    data class ChildComplete(val childId: String, val tickSteps: Boolean?) : SheetAction

    data class ChildReopen(val childId: String) : SheetAction

    data class ReadEdit(val fields: EditFields) : SheetAction

    /** [sessionId] is one per opening of the sheet. */
    data class Save(val fields: EditFields, val sessionId: String) : SheetAction

    data class TickStep(val line: Int, val checked: Boolean, val baseNotes: String, val sessionId: String) : SheetAction

    data class SetWhen(val selection: WhenPick) : SheetAction

    data class SetPriority(val priority: Int) : SheetAction

    data object Lists : SheetAction

    data class Move(val listId: String?) : SheetAction

    data object WontDo : SheetAction

    data object Skip : SheetAction

    data object StopRepeating : SheetAction

    data object Delete : SheetAction

    /** [files] are staged files (`import_file`'s `staged`, as JSON), sent back as they came. */
    data class CommentAdd(val body: String, val files: List<String> = emptyList()) : SheetAction

    data class CommentEdit(
        val commentId: String,
        val body: String,
        val add: List<String> = emptyList(),
        /** Attachment ids taken off the Comment. */
        val remove: List<String> = emptyList(),
    ) : SheetAction

    /** The notes' paperclip: staged files (`import_file`'s `staged`, as JSON), attached at once. */
    data class NotesFiles(val files: List<String>) : SheetAction

    /** One file's long-press Remove, with Undo. */
    data class FileRemove(val owner: FileOwner, val attachmentId: String, val name: String) : SheetAction

    data class CommentDelete(val commentId: String) : SheetAction

    data class Hold(val scope: HoldScope) : SheetAction

    data class Release(val scope: HoldScope) : SheetAction

    /** [undo] is the toast's `undo`, verbatim. */
    data class Undo(val undo: String) : SheetAction
}

object SheetRequests {
    private fun staged(files: List<String>) = JSONArray().also { out -> files.forEach { out.put(JSONObject(it)) } }

    /** `import_file`: brings a picked file (a copy in the cache) into the store. */
    fun importFile(path: String): String = JSONObject().put("method", "import_file").put("path", path).toString()

    fun request(taskId: String, action: SheetAction, epochMs: Long, zone: ZoneId): String =
        JSONObject()
            .put("method", "sheet")
            .put("task_id", taskId)
            .put("zone", zone.id)
            .put("local", WidgetRequests.local(epochMs, zone))
            .put("action", action(action))
            .toString()

    fun action(a: SheetAction): JSONObject {
        fun of(type: String) = JSONObject().put("type", type)
        fun fields(type: String, f: EditFields) = of(type)
            .put("title", f.title)
            .put("notes", f.notes)
            .put("base_title", f.baseTitle)
            .put("base_notes", f.baseNotes)
            .put("ignored", JSONArray(f.ignored))
        return when (a) {
            SheetAction.Read -> of("read")
            is SheetAction.Complete -> of("complete").put("tick_steps", a.tickSteps ?: JSONObject.NULL)
            SheetAction.Reopen -> of("reopen")
            is SheetAction.ChildComplete -> of("child_complete")
                .put("child_id", a.childId)
                .put("tick_steps", a.tickSteps ?: JSONObject.NULL)
            is SheetAction.ChildReopen -> of("child_reopen").put("child_id", a.childId)
            is SheetAction.ReadEdit -> fields("read_edit", a.fields)
            is SheetAction.Save -> fields("save", a.fields).put("session_id", a.sessionId)
            is SheetAction.TickStep -> of("tick_step")
                .put("line", a.line)
                .put("checked", a.checked)
                .put("base_notes", a.baseNotes)
                .put("session_id", a.sessionId)
            is SheetAction.SetWhen -> of("set_when").put("selection", a.selection.json())
            is SheetAction.SetPriority -> of("set_priority").put("priority", a.priority)
            SheetAction.Lists -> of("lists")
            is SheetAction.Move -> of("move").put("list_id", a.listId ?: JSONObject.NULL)
            SheetAction.WontDo -> of("wont_do")
            SheetAction.Skip -> of("skip")
            SheetAction.StopRepeating -> of("stop_repeating")
            SheetAction.Delete -> of("delete")
            is SheetAction.CommentAdd -> of("comment_add").put("body", a.body).put("files", staged(a.files))
            is SheetAction.CommentEdit -> of("comment_edit")
                .put("comment_id", a.commentId)
                .put("body", a.body)
                .put("add", staged(a.add))
                .put("remove", JSONArray(a.remove))
            is SheetAction.NotesFiles -> of("notes_files").put("add", staged(a.files))
            is SheetAction.FileRemove -> of("file_remove")
                .put("owner", if (a.owner is FileOwner.Notes) "notes" else "comment")
                .put("comment_id", (a.owner as? FileOwner.OnComment)?.id ?: JSONObject.NULL)
                .put("attachment_id", a.attachmentId)
                .put("name", a.name)
            is SheetAction.CommentDelete -> of("comment_delete").put("comment_id", a.commentId)
            is SheetAction.Hold -> of("hold").put("scope", a.scope.key)
            is SheetAction.Release -> of("release").put("scope", a.scope.key)
            is SheetAction.Undo -> of("undo").put("undo", JSONObject(a.undo))
        }
    }
}
