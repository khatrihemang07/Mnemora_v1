package com.hemang.mnemora.widget.quickadd.datesheet

import com.hemang.mnemora.widget.WidgetRequests
import com.hemang.mnemora.widget.quickadd.QuickAddReplies
import com.hemang.mnemora.widget.quickadd.QuickResult
import com.hemang.mnemora.widget.quickadd.WhenPick
import org.json.JSONArray
import org.json.JSONObject
import java.time.ZoneId

/** What was just done in the Date sheet (the bridge's `action`). */
sealed interface SheetAction {
    data class Day(val date: String?) : SheetAction

    data class Time(val time: String?) : SheetAction

    /** [repeat] is the menu option's JSON, sent back unread. */
    data class Repeat(val repeat: String?) : SheetAction

    data class Typed(val text: String) : SheetAction
}

data class QuickRow(val key: String, val label: String, val date: String?, val hint: String)

data class SheetDay(
    val date: String,
    val day: Int,
    val today: Boolean,
    val selected: Boolean,
    val tasks: Int,
    val ring: Boolean,
    val label: String,
)

/** A month of the calendar: rows of seven, null for a blank. */
data class SheetMonth(val key: String, val title: String, val weeks: List<List<SheetDay?>>)

data class RepeatOption(val label: String, val repeat: String, val checked: Boolean)

data class RepeatMenu(val options: List<RepeatOption>, val clear: Boolean)

/** Everything the Date sheet draws (the bridge's `when_sheet`); every word is Rust's. */
data class SheetModel(
    val selection: WhenPick,
    val fieldText: String,
    val typedUnreadable: Boolean,
    val quick: List<QuickRow>,
    val info: String,
    val weekdays: List<String>,
    val months: List<SheetMonth>,
    val moreMonths: Boolean,
    val openWeek: Int?,
    val timeChip: String?,
    val repeatChip: String?,
    val repeatMenu: RepeatMenu,
)

data class TimeChoice(val time: String, val text: String)

data class DayPart(val label: String, val time: String, val text: String)

data class TimeModel(val parts: List<DayPart>, val matches: List<TimeChoice>, val unreadable: Boolean)

/** How one ask of the Date sheet ended. */
sealed interface SheetAnswer {
    /** A typed text that was typed over before it was read. */
    data object Superseded : SheetAnswer

    data object Failed : SheetAnswer

    data class Read(val typedUnreadable: Boolean) : SheetAnswer
}

/**
 * When Save may run, as the app's `save()`: it waits for what is still being asked, and text that
 * cannot be read is never saved over the old pick. A day takes the field back from such a text; a
 * time or a Repeat leaves its warning up.
 */
class SaveGate {
    private var inFlight = 0
    private var wanted = false

    /** The typed text could not be read. */
    var unreadable = false
        private set

    /** A typed text is still being read. */
    var typedPending = false
        private set

    fun asked(action: SheetAction?) {
        inFlight++
        if (action is SheetAction.Typed) {
            unreadable = false
            typedPending = true
        }
    }

    /** True when a waiting Save should run now. */
    fun answered(action: SheetAction?, answer: SheetAnswer): Boolean {
        inFlight--
        when (answer) {
            SheetAnswer.Superseded -> Unit
            SheetAnswer.Failed -> {
                // The pick on show is not what was asked for: the user presses again if it will do.
                wanted = false
                if (action is SheetAction.Typed) {
                    typedPending = false
                    unreadable = true
                }
            }
            is SheetAnswer.Read -> if (action is SheetAction.Typed) {
                typedPending = false
                unreadable = answer.typedUnreadable
            } else if (action is SheetAction.Day) {
                typedPending = false
                unreadable = false
            }
        }
        if (!wanted || inFlight > 0) return false
        wanted = false
        return !unreadable
    }

    /** Save was pressed: true to save now; false to wait, or because nothing may be saved. */
    fun press(): Boolean {
        if (inFlight > 0) {
            wanted = true
            return false
        }
        return !unreadable
    }
}

object DateSheetRequests {
    fun sheet(
        value: WhenPick,
        selection: WhenPick?,
        action: SheetAction?,
        monthFrom: Int,
        monthCount: Int,
        epochMs: Long,
        zone: ZoneId,
        exclude: String? = null,
        alwaysClear: Boolean = false,
    ): String {
        val request = JSONObject()
            .put("method", "when_sheet")
            .put("value", value.json())
            .put("month_from", monthFrom)
            .put("month_count", monthCount)
            .put("local", WidgetRequests.local(epochMs, zone))
        if (selection != null) request.put("selection", selection.json())
        if (exclude != null) request.put("exclude", exclude)
        if (alwaysClear) request.put("always_clear", true)
        if (action != null) request.put("action", action(action))
        return request.toString()
    }

    private fun action(a: SheetAction): JSONObject = when (a) {
        is SheetAction.Day -> JSONObject().put("type", "day").put("date", a.date ?: JSONObject.NULL)
        is SheetAction.Time -> JSONObject().put("type", "time").put("time", a.time ?: JSONObject.NULL)
        is SheetAction.Repeat -> JSONObject().put("type", "repeat").put("repeat", a.repeat?.let { JSONObject(it) } ?: JSONObject.NULL)
        is SheetAction.Typed -> JSONObject().put("type", "typed").put("text", a.text)
    }

    fun times(text: String): String = JSONObject().put("method", "when_times").put("text", text).toString()
}

object DateSheetReplies {
    fun sheet(json: String?): QuickResult<SheetModel> = QuickAddReplies.read(json) { ok ->
        val menu = ok.getJSONObject("repeat_menu")
        SheetModel(
            selection = WhenPick.read(ok.getJSONObject("selection")),
            fieldText = ok.getString("field_text"),
            typedUnreadable = ok.getBoolean("typed_unreadable"),
            quick = objects(ok.getJSONArray("quick")) {
                QuickRow(it.getString("key"), it.getString("label"), text(it, "date"), it.getString("hint"))
            },
            info = ok.getString("info"),
            weekdays = ok.getJSONArray("weekdays").let { a -> (0 until a.length()).map { a.getString(it) } },
            months = objects(ok.getJSONArray("months")) { month(it) },
            moreMonths = ok.getBoolean("more_months"),
            openWeek = if (ok.isNull("open_week")) null else ok.getInt("open_week"),
            timeChip = text(ok, "time_chip"),
            repeatChip = text(ok, "repeat_chip"),
            repeatMenu = RepeatMenu(
                options = objects(menu.getJSONArray("options")) {
                    RepeatOption(it.getString("label"), it.getJSONObject("repeat").toString(), it.getBoolean("checked"))
                },
                clear = menu.getBoolean("clear"),
            ),
        )
    }

    fun times(json: String?): QuickResult<TimeModel> = QuickAddReplies.read(json) { ok ->
        TimeModel(
            parts = objects(ok.getJSONArray("parts")) { DayPart(it.getString("label"), it.getString("time"), it.getString("text")) },
            matches = objects(ok.getJSONArray("matches")) { TimeChoice(it.getString("time"), it.getString("text")) },
            unreadable = ok.getBoolean("unreadable"),
        )
    }

    private fun month(o: JSONObject): SheetMonth {
        val weeks = o.getJSONArray("weeks")
        return SheetMonth(
            o.getString("key"),
            o.getString("title"),
            (0 until weeks.length()).map { w ->
                val days = weeks.getJSONArray(w)
                (0 until days.length()).map { d -> days.optJSONObject(d)?.let { day(it) } }
            },
        )
    }

    private fun day(o: JSONObject) = SheetDay(
        date = o.getString("date"),
        day = o.getInt("day"),
        today = o.getBoolean("today"),
        selected = o.getBoolean("selected"),
        tasks = o.getInt("tasks"),
        ring = o.getBoolean("ring"),
        label = o.getString("label"),
    )

    private fun text(o: JSONObject, key: String): String? = if (o.isNull(key)) null else o.getString(key)

    private fun <T> objects(a: JSONArray, read: (JSONObject) -> T): List<T> = (0 until a.length()).map { read(a.getJSONObject(it)) }
}
