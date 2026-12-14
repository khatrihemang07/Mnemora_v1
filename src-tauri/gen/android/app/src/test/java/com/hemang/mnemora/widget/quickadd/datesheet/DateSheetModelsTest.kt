package com.hemang.mnemora.widget.quickadd.datesheet

import com.hemang.mnemora.widget.quickadd.QuickResult
import com.hemang.mnemora.widget.quickadd.WhenPick
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.ZoneId

/** The shapes of `crates/todo/src/when_sheet.rs`. */
class DateSheetModelsTest {
    private val zone = ZoneId.of("Asia/Kolkata")
    private val weekly = """{"freq":"week","every":1,"days":null,"mode":"fixed"}"""

    private fun request(value: WhenPick, selection: WhenPick?, action: SheetAction?) =
        JSONObject(DateSheetRequests.sheet(value, selection, action, monthFrom = 0, monthCount = 3, epochMs = 0L, zone = zone))

    @Test
    fun `reschedule asks for No date to be offered`() {
        val plain = request(WhenPick(null, null, null), null, null)
        assertFalse(plain.has("always_clear"))
        val asked = JSONObject(
            DateSheetRequests.sheet(
                WhenPick(null, null, null), null, null, monthFrom = 0, monthCount = 3, epochMs = 0L, zone = zone, alwaysClear = true,
            ),
        )
        assertTrue(asked.getBoolean("always_clear"))
    }

    @Test
    fun `opening sends the value and no selection`() {
        val got = request(WhenPick(null, null, null), null, null)
        assertEquals("when_sheet", got.getString("method"))
        assertTrue(got.getJSONObject("value").isNull("date"))
        assertFalse(got.has("selection"))
        assertFalse(got.has("action"))
        assertEquals(0, got.getInt("month_from"))
        assertEquals(3, got.getInt("month_count"))
        assertEquals("1970-01-01", got.getJSONObject("local").getString("today"))
    }

    @Test
    fun `actions are tagged by type and nulls are sent`() {
        val pick = WhenPick("2026-12-09", "09:00", weekly)
        val got = request(pick, pick, SheetAction.Day(null))
        assertEquals("week", got.getJSONObject("selection").getJSONObject("repeat").getString("freq"))
        assertEquals("day", got.getJSONObject("action").getString("type"))
        assertTrue(got.getJSONObject("action").isNull("date"))
        assertTrue(request(pick, pick, SheetAction.Time(null)).getJSONObject("action").isNull("time"))
        assertEquals("week", request(pick, pick, SheetAction.Repeat(weekly)).getJSONObject("action").getJSONObject("repeat").getString("freq"))
        assertTrue(request(pick, pick, SheetAction.Repeat(null)).getJSONObject("action").isNull("repeat"))
        assertEquals("fri", request(pick, pick, SheetAction.Typed("fri")).getJSONObject("action").getString("text"))
    }

    @Test
    fun `reads the sheet`() {
        val day = """{"date":"2026-12-09","day":9,"today":true,"weekend":false,"selected":true,"tasks":2,"ring":false,"label":"Wed 9 Dec, 2 Tasks"}"""
        val json = """{"ok":{"selection":{"date":"2026-12-09","time":null,"repeat":null},"field_text":"9 Dec",
            "typed_unreadable":false,"quick":[{"key":"tomorrow","label":"Tomorrow","date":"2026-12-10","hint":"Thu"},
            {"key":"none","label":"No date","date":null,"hint":""}],"info":"Wed 9 Dec · 2 tasks","weekdays":["M","T","W","T","F","S","S"],
            "months":[{"key":"2026-12","title":"December 2026","weeks":[[null,null,$day,null,null,null,null]]}],
            "more_months":true,"open_week":1,"time_chip":null,"repeat_chip":"Every Wed",
            "repeat_menu":{"options":[{"key":"week","label":"Every week on Wed","repeat":$weekly,"checked":true}],"clear":true}}}"""
        val got = (DateSheetReplies.sheet(json) as QuickResult.Ok).value
        assertEquals(WhenPick("2026-12-09", null, null), got.selection)
        assertEquals("9 Dec", got.fieldText)
        assertEquals(listOf("tomorrow", "none"), got.quick.map { it.key })
        assertNull(got.quick[1].date)
        assertEquals("M", got.weekdays.first())
        assertEquals(SheetDay("2026-12-09", 9, true, true, 2, false, "Wed 9 Dec, 2 Tasks"), got.months[0].weeks[0][2])
        assertNull(got.months[0].weeks[0][0])
        assertEquals(1, got.openWeek)
        assertNull(got.timeChip)
        assertEquals("Every Wed", got.repeatChip)
        assertTrue(got.repeatMenu.options.single().checked)
        assertEquals("week", JSONObject(got.repeatMenu.options.single().repeat).getString("freq"))
        assertTrue(got.repeatMenu.clear)
    }

    @Test
    fun `reads the times`() {
        val json = """{"ok":{"parts":[{"label":"Morning","time":"09:00","text":"9:00 AM"}],"matches":[{"time":"21:30","text":"9:30 PM"}],"unreadable":false}}"""
        val got = (DateSheetReplies.times(json) as QuickResult.Ok).value
        assertEquals(DayPart("Morning", "09:00", "9:00 AM"), got.parts.single())
        assertEquals(TimeChoice("21:30", "9:30 PM"), got.matches.single())
        assertEquals("""{"method":"when_times","text":"9"}""", DateSheetRequests.times("9"))
    }

    @Test
    fun `an error reply keeps Rust's words`() {
        assertEquals(QuickResult.Failed("Nope"), DateSheetReplies.sheet("""{"err":{"code":"x","message":"Nope"}}"""))
    }

}
