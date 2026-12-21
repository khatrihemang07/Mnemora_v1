package com.hemang.mnemora.widget

import org.json.JSONArray
import org.json.JSONObject

/** How a heading is coloured: the theme's usual colour, or red for something late. */
enum class Tone { NORMAL, OVERDUE }

/** How a row's date is coloured: the app's colours for a When. */
enum class DateTone(val key: String) {
    NORMAL("normal"),
    OVERDUE("overdue"),
    TODAY("today"),
    TOMORROW("tomorrow"),
    WEEK("week"),
    ;

    companion object {
        /** Reads the bridge's key; anything unknown is [NORMAL]. */
        fun of(key: String): DateTone = values().firstOrNull { it.key == key } ?: NORMAL
    }
}

/** The date on a row's second line, already worded. [timeOnly]: a time with no day beside it. */
data class RowDate(val text: String, val tone: DateTone, val timeOnly: Boolean = false)

/** The List a row sits in, shown where the view is not that List. */
data class RowList(val name: String, val emoji: String?, val inbox: Boolean)

/** One Task row, with every word already final (the Rust side words it). */
data class TaskRow(
    val id: String,
    val title: String,
    /** "p1", "p2", "p3" or "none". */
    val ring: String,
    val overdue: Boolean,
    val date: RowDate? = null,
    val repeats: Boolean = false,
    val hasNotes: Boolean = false,
    val comments: Int = 0,
    val list: RowList? = null,
    /** How many of its direct Sub-tasks are closed, and how many it has: the `⤷ done/total` count (ADR 0029). */
    val childDone: Int = 0,
    val childTotal: Int = 0,
    /** The parent of a Sub-task shown as a flat row (Today, Upcoming): the "↳ Parent" word. */
    val parentTitle: String? = null,
    /** Just ticked on the Todo widget and still shown struck through ([TickedRows]); never from the bridge. */
    val ticked: Boolean = false,
)

/** [reschedule]: the heading carries the red "Reschedule" (Overdue in Today and Upcoming). */
data class Group(val heading: String?, val tone: Tone, val rows: List<TaskRow>, val reschedule: Boolean = false)

data class EmptyState(val title: String, val line: String)

/** A view as the Todo widget draws it. */
data class Snapshot(
    val view: String,
    val title: String,
    val groups: List<Group>,
    val empty: EmptyState?,
    /** Settings ▸ Theme in the app (`system`, `light`, `dark`, `oled`): what "Same as app" follows. */
    val appTheme: String? = null,
)

/** A List the setup screen offers. */
data class ListChoice(val id: String, val name: String, val emoji: String?, val label: String)

/** The Lists to pick from and the app's theme, for the setup screen. */
data class ListChoices(val appTheme: String?, val lists: List<ListChoice>)

/** What the bridge answered. */
sealed interface Reply {
    data class Ok(val snapshot: Snapshot) : Reply

    /** The app has never run here: there is no database. */
    data object NotSetUp : Reply

    /** The app was updated and its migrations have not run yet. */
    data object NeedsUpdate : Reply

    /** The widget shows a List that was deleted. */
    data object ListMissing : Reply

    /** Anything else: a bridge error, an unreadable reply, no library. */
    data object Failed : Reply
}

/** What the bridge answered to a tick. */
sealed interface TickReply {
    /** The Task is done (or moved on to its next date). */
    data object Completed : TickReply

    /** The Task has unticked steps: ask before doing anything. */
    data class OpenSteps(val taskId: String, val title: String, val count: Int) : TickReply

    /** Anything else: the Task is gone or closed, the app needs an update, no library. */
    data object Failed : TickReply
}

/** Reads the bridge's JSON reply. Never throws: anything unreadable is [Reply.Failed]. */
object ReplyParser {
    fun parse(json: String?): Reply {
        if (json == null) return Reply.Failed
        return try {
            val root = JSONObject(json)
            when {
                root.has("ok") -> Reply.Ok(snapshot(root.getJSONObject("ok")))
                root.optString("status") == "not_set_up" -> Reply.NotSetUp
                root.optString("status") == "needs_update" -> Reply.NeedsUpdate
                root.optJSONObject("err")?.optString("code") == "not_found" -> Reply.ListMissing
                else -> Reply.Failed
            }
        } catch (e: Exception) {
            Reply.Failed
        }
    }

    /** Reads the reply to a tick. Never throws. */
    fun parseTick(json: String?): TickReply {
        if (json == null) return TickReply.Failed
        return try {
            val ok = JSONObject(json).optJSONObject("ok") ?: return TickReply.Failed
            when (ok.optString("kind")) {
                "completed" -> TickReply.Completed
                "open_steps" -> TickReply.OpenSteps(ok.getString("task_id"), ok.getString("title"), ok.getInt("count"))
                else -> TickReply.Failed
            }
        } catch (e: Exception) {
            TickReply.Failed
        }
    }

    /** Reads the `lists` reply; null when there are no Lists to show (not set up, an error). */
    fun parseLists(json: String?): ListChoices? {
        if (json == null) return null
        return try {
            val ok = JSONObject(json).optJSONObject("ok") ?: return null
            ListChoices(
                appTheme = text(ok, "app_theme")?.ifEmpty { null },
                lists = list(ok.getJSONArray("lists")) {
                    ListChoice(
                        id = it.getString("id"),
                        name = it.getString("name"),
                        emoji = text(it, "emoji"),
                        label = it.getString("label"),
                    )
                },
            )
        } catch (e: Exception) {
            null
        }
    }

    private fun snapshot(o: JSONObject) = Snapshot(
        view = o.getString("view"),
        title = o.getString("title"),
        groups = list(o.getJSONArray("groups")) { group(it) },
        empty = o.optJSONObject("empty")?.let {
            EmptyState(it.getString("title"), it.getString("line"))
        },
        appTheme = text(o, "app_theme")?.ifEmpty { null },
    )

    private fun group(o: JSONObject) = Group(
        // Inbox and Lists have a group with no heading: JSON null, which optString would read as "null".
        heading = text(o, "heading")?.ifEmpty { null },
        tone = tone(o.getString("tone")),
        rows = list(o.getJSONArray("rows")) { row(it) },
        reschedule = o.optBoolean("reschedule", false),
    )

    private fun row(o: JSONObject) = TaskRow(
        id = o.getString("id"),
        title = o.getString("title"),
        ring = o.getString("ring"),
        overdue = o.getBoolean("overdue"),
        date = o.optJSONObject("date")?.let { RowDate(it.getString("text"), DateTone.of(it.getString("tone")), it.getBoolean("time_only")) },
        repeats = o.getBoolean("repeats"),
        hasNotes = o.getBoolean("has_notes"),
        comments = o.getInt("comments"),
        list = o.optJSONObject("list")?.let {
            RowList(it.getString("name"), text(it, "emoji"), it.getBoolean("inbox"))
        },
        childDone = o.optInt("child_done"),
        childTotal = o.optInt("child_total"),
        parentTitle = text(o, "parent_title"),
    )

    /** A string field that may be null in the JSON. */
    private fun text(o: JSONObject, key: String): String? =
        if (o.isNull(key) || !o.has(key)) null else o.getString(key)

    private fun tone(name: String) = if (name == "overdue") Tone.OVERDUE else Tone.NORMAL

    private fun <T> list(array: JSONArray, read: (JSONObject) -> T): List<T> =
        (0 until array.length()).map { read(array.getJSONObject(it)) }
}
