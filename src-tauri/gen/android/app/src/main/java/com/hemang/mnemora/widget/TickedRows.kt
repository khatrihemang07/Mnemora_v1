package com.hemang.mnemora.widget

import org.json.JSONArray
import org.json.JSONObject

/**
 * A Task just ticked on the Todo widget, kept so its row stays where it was, struck through, for a
 * few seconds after the database has let it go.
 */
data class TickedRow(
    val view: String,
    /** The group it was in, and where that group stood: it comes back if the tick emptied it. */
    val heading: String?,
    val tone: Tone,
    val groupIndex: Int,
    /** The ids that were under it in its group, nearest first: it goes back above the first still there. */
    val following: List<String>,
    val row: TaskRow,
    val until: Long,
    /** The write went through. A row struck ahead of it (the open-steps dialog) is not done yet. */
    val done: Boolean = false,
) {
    /** The same row with its time starting at [drawnAt], when it first showed rather than when it was asked for. */
    fun startedAt(drawnAt: Long, grace: Long = 0L) = copy(until = drawnAt + TickedRows.DURATION_MS + grace)
}

/**
 * The rules for ticked rows. Several may be live at once, each with its own end, and the clock
 * decides: every draw shows one only before its [TickedRow.until], so a process that dies before it
 * can redraw cannot leave a row struck.
 */
object TickedRows {
    const val DURATION_MS = 3_000L

    /**
     * Extra time when the tick was answered in the open-steps dialog, while the dialog fades and the
     * launcher comes back.
     */
    const val DIALOG_GRACE_MS = 500L

    /** Whether a row ending at [until] shows at [now]. A clock set far back must not keep it for hours. */
    fun isShown(until: Long, now: Long): Boolean = now < until && until - now <= DURATION_MS + DIALOG_GRACE_MS

    /** The showing rows of [taskId], one for each view that had it. */
    fun live(rows: List<TickedRow>, taskId: String, now: Long): List<TickedRow> =
        rows.filter { it.row.id == taskId && isShown(it.until, now) }

    /** Whether [taskId] was just completed here: a second tap must not do a repeating Task twice. */
    fun isDone(rows: List<TickedRow>, taskId: String, now: Long): Boolean =
        live(rows, taskId, now).any { it.done }

    /**
     * Whether [rows] may be struck before the write. A Task with notes may still have open steps, in
     * which case the tick asks first and nothing changes, unless [tickSteps] already answers.
     */
    fun canMark(rows: List<TickedRow>, tickSteps: Boolean?): Boolean =
        rows.isNotEmpty() && (tickSteps != null || rows.none { it.row.hasNotes })

    /**
     * What to keep of [rows] before the write: struck from [now], or nothing while the tick may
     * still ask ([canMark]). A kept row shows on any redraw.
     */
    fun toStrike(rows: List<TickedRow>, tickSteps: Boolean?, now: Long): List<TickedRow> =
        if (canMark(rows, tickSteps)) rows.map { it.startedAt(now, DIALOG_GRACE_MS) } else emptyList()

    /** When the next row goes, or null when none is showing. */
    fun nextExpiry(rows: List<TickedRow>, now: Long): Long? =
        rows.map { it.until }.filter { isShown(it, now) }.minOrNull()

    /**
     * What to remember when [taskId] is ticked on the view as it is drawn ([shown], ticked rows
     * included); null when that view does not show it, or already shows it struck.
     */
    fun capture(shown: Snapshot, taskId: String, now: Long): TickedRow? {
        shown.groups.forEachIndexed { groupIndex, group ->
            val at = group.rows.indexOfFirst { it.id == taskId }
            if (at >= 0) {
                val row = group.rows[at]
                if (row.ticked) return null
                return TickedRow(
                    view = shown.view,
                    heading = group.heading,
                    tone = group.tone,
                    groupIndex = groupIndex,
                    following = group.rows.drop(at + 1).map { it.id },
                    row = row,
                    until = now + DURATION_MS,
                )
            }
        }
        return null
    }

    /**
     * [snapshot] with the rows of [ticked] that are still showing put back struck through. A Task
     * that is also in the snapshot (a repeating one, already at its next date) waits until then.
     */
    fun merge(snapshot: Snapshot, ticked: List<TickedRow>, now: Long): Snapshot {
        val live = ticked.filter { it.view == snapshot.view && isShown(it.until, now) }
        if (live.isEmpty()) return snapshot
        val struck = live.map { it.row.id }.toSet()
        val groups = snapshot.groups
            .map { group -> group.copy(rows = group.rows.filter { it.id !in struck }) }
            .toMutableList()
        // Lower rows first: a row ticked above another one is placed by that other one's id.
        for (ghost in live.sortedWith(compareBy({ it.groupIndex }, { it.following.size }))) {
            var at = groups.indexOfFirst { it.heading == ghost.heading }
            if (at < 0) {
                at = ghost.groupIndex.coerceAtMost(groups.size)
                groups.add(at, Group(ghost.heading, ghost.tone, emptyList()))
            }
            val rows = groups[at].rows.toMutableList()
            val below = ghost.following.firstNotNullOfOrNull { id -> rows.indexOfFirst { it.id == id }.takeIf { it >= 0 } }
            rows.add(below ?: rows.size, ghost.row.copy(ticked = true))
            groups[at] = groups[at].copy(rows = rows)
        }
        return snapshot.copy(groups = groups, empty = null)
    }

    fun toJson(rows: List<TickedRow>): String {
        val array = JSONArray()
        for (t in rows) {
            val row = t.row
            array.put(
                JSONObject()
                    .put("view", t.view)
                    .put("heading", t.heading ?: JSONObject.NULL)
                    .put("overdue_group", t.tone == Tone.OVERDUE)
                    .put("group", t.groupIndex)
                    .put("following", JSONArray(t.following))
                    .put("until", t.until)
                    .put("done", t.done)
                    .put("id", row.id)
                    .put("title", row.title)
                    .put("ring", row.ring)
                    .put("overdue", row.overdue)
                    .put("date", row.date?.let { JSONObject().put("text", it.text).put("tone", it.tone.key).put("time_only", it.timeOnly) })
                    .put("repeats", row.repeats)
                    .put("has_notes", row.hasNotes)
                    .put("comments", row.comments)
                    .put("child_done", row.childDone)
                    .put("child_total", row.childTotal)
                    .put("parent_title", row.parentTitle ?: JSONObject.NULL)
                    .put(
                        "list",
                        row.list?.let {
                            JSONObject().put("name", it.name).put("emoji", it.emoji).put("inbox", it.inbox)
                        },
                    ),
            )
        }
        return array.toString()
    }

    /** Reads what [toJson] wrote; anything unreadable is no rows. */
    fun fromJson(json: String?): List<TickedRow> {
        if (json == null) return emptyList()
        return try {
            val array = JSONArray(json)
            (0 until array.length()).map { read(array.getJSONObject(it)) }
        } catch (e: Exception) {
            emptyList()
        }
    }

    private fun read(o: JSONObject): TickedRow {
        val following = o.getJSONArray("following")
        return TickedRow(
            view = o.getString("view"),
            heading = if (o.isNull("heading")) null else o.getString("heading"),
            tone = if (o.getBoolean("overdue_group")) Tone.OVERDUE else Tone.NORMAL,
            groupIndex = o.getInt("group"),
            following = (0 until following.length()).map { following.getString(it) },
            row = TaskRow(
                id = o.getString("id"),
                title = o.getString("title"),
                ring = o.getString("ring"),
                overdue = o.getBoolean("overdue"),
                date = o.optJSONObject("date")?.let { RowDate(it.getString("text"), DateTone.of(it.getString("tone")), it.optBoolean("time_only")) },
                repeats = o.getBoolean("repeats"),
                hasNotes = o.getBoolean("has_notes"),
                comments = o.getInt("comments"),
                list = o.optJSONObject("list")?.let {
                    RowList(it.getString("name"), if (it.has("emoji")) it.getString("emoji") else null, it.getBoolean("inbox"))
                },
                childDone = o.optInt("child_done"),
                childTotal = o.optInt("child_total"),
                parentTitle = if (o.isNull("parent_title")) null else o.getString("parent_title"),
            ),
            until = o.getLong("until"),
            done = o.optBoolean("done"),
        )
    }
}
