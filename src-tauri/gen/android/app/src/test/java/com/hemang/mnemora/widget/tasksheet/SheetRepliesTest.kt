package com.hemang.mnemora.widget.tasksheet

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.ZoneId

/** The bridge's `sheet` replies, in the shapes `widget_sheet_tests.rs` pins. */
class SheetRepliesTest {
    private val sheet = """
        {"id":"t1","state":"open","app_theme":"dark","file_limit_bytes":26214400,
         "list":{"id":null,"name":"Inbox","emoji":null},
         "title":{"raw":"Pay **rent**","plain":"Pay rent","spans":[{"t":"text","s":"Pay "},{"t":"strong","c":[{"t":"text","s":"rent"}]}]},
         "checkbox":{"checked":false,"wont":false,"tone":"p2"},
         "when":{"label":"Tomorrow","tone":"tomorrow","time":"09:00","repeats":false,"enabled":true,
                 "value":{"date":"2026-10-22","time":"09:00","repeat":null}},
         "priority":{"value":2,"name":"Priority 2","show_card":true,"enabled":true,
                     "options":[{"value":1,"tile":"P1","name":"Priority 1","current":false}]},
         "chips":{"notes":false,"priority":false},
         "notes":{"raw":"- [ ] send","empty":false,"blocks":[{"t":"list","ordered":false,"start":1,
                  "items":[{"task":{"checked":false,"line":0},"c":[{"t":"p","c":[{"t":"text","s":"send"}]}]}]}]},
         "comments":{"count":1,"show_all":false,"list":[{"id":"c1","raw":"see","spans":[{"t":"text","s":"see"}],
                     "stamp":"Today, 5:26 PM","fold_stamp":"Today 5:26 PM"}]},
         "parent":{"id":"p1","title":"Trip"},
         "subtasks":{"done":1,"total":2,"rows":[
           {"id":"s1","plain":"Book flights","spans":[{"t":"text","s":"Book flights"}],
            "checkbox":{"checked":false,"wont":false,"tone":"plain"},"state":"open",
            "date":{"label":"Tomorrow","tone":"tomorrow"}},
           {"id":"s2","plain":"Pack","spans":[{"t":"text","s":"Pack"}],
            "checkbox":{"checked":true,"wont":false,"tone":"plain"},"state":"done","date":null}]},
         "menu":{"created":"Created 11 Dec, 12:31","done":null,"repeating":false,"skip":null,"wont_do":true,
                 "link":"mnemora://todo?task=t1","link_copied":"Link copied","can_move":false,
                 "delete_confirm":{"title":"Delete “Pay rent” and 2 sub-tasks?","message":"Its sub-tasks are deleted with it."}},
         "history":[{"line":"Created","at":"Today 09:12","kind":"create","device":null}]}
    """

    private fun ok(body: String) = (SheetReplies.sheet(body) as SheetResult.Ok).value

    @Test
    fun aReadCarriesTheSheetAsDrawn() {
        val reply = ok("""{"ok":{"sheet":$sheet,"toast":null,"ask":null,"stale":false,"close":false,"message":null}}""")
        val data = reply.sheet!!
        assertEquals("t1", data.id)
        assertEquals("open", data.state)
        assertNull(data.list.id)
        assertEquals("Inbox", data.list.name)
        assertEquals("Pay **rent**", data.title.raw)
        assertEquals(Inline.Strong(listOf(Inline.Text("rent"))), data.title.spans[1])
        assertEquals("p2", data.checkbox.tone)
        assertEquals("09:00", data.whenCard.time)
        assertEquals("2026-10-22", data.whenCard.value.date)
        assertEquals("Priority 2", data.priority.name)
        assertEquals("P1", data.priority.options[0].tile)
        val list = data.notes.blocks[0] as Block.ListBlock
        assertEquals(TaskMark(checked = false, line = 0), list.items[0].task)
        assertEquals("Today 5:26 PM", data.comments.list[0].foldStamp)
        assertTrue(data.menu.wontDo)
        assertEquals("Created", data.history[0].line)
        assertNull(reply.toast)
        assertNull(reply.ask)
    }

    @Test
    fun aSubtasksSheetCarriesItsParentItsRowsAndAMenuThatCannotMove() {
        val data = ok("""{"ok":{"sheet":$sheet,"toast":null,"ask":null,"stale":false,"close":false,"message":null}}""").sheet!!
        assertEquals(SheetParent("p1", "Trip"), data.parent)
        assertEquals(1, data.subtasks.done)
        assertEquals(2, data.subtasks.total)
        assertEquals(SubtaskDate("Tomorrow", "tomorrow"), data.subtasks.rows[0].date)
        assertTrue(data.subtasks.rows[0].isOpen)
        assertFalse(data.subtasks.rows[1].isOpen)
        assertTrue(data.subtasks.rows[1].checkbox.checked)
        assertNull(data.subtasks.rows[1].date)
        assertFalse(data.menu.canMove)
        assertEquals("Delete “Pay rent” and 2 sub-tasks?", data.menu.deleteConfirm!!.title)
    }

    @Test
    fun aTaskWithoutSubtasksOrAParentReadsAsBefore() {
        val plain = sheet.replace(Regex(""""parent":\{[^}]*\},"""), "")
        val data = ok("""{"ok":{"sheet":$plain,"toast":null,"ask":null,"stale":false,"close":false,"message":null}}""").sheet!!
        assertNull(data.parent)
    }

    @Test
    fun aToastThatOnlySaysWhatHappenedHasNoUndo() {
        val reply = ok(
            """{"ok":{"sheet":$sheet,"toast":{"message":"Reopened “Trip” too","undo":null},
                "ask":null,"stale":false,"close":false,"message":null}}""",
        )
        assertEquals("Reopened “Trip” too", reply.toast!!.message)
        assertNull(reply.toast!!.undo)
    }

    @Test
    fun aSubtaskRowsTickAndReopenAreSentOnTheParentsSheet() {
        val tick = SheetRequests.action(SheetAction.ChildComplete("s1", null))
        assertEquals("child_complete", tick.getString("type"))
        assertEquals("s1", tick.getString("child_id"))
        assertTrue(tick.isNull("tick_steps"))
        val answered = SheetRequests.action(SheetAction.ChildComplete("s1", true))
        assertTrue(answered.getBoolean("tick_steps"))
        val reopen = SheetRequests.action(SheetAction.ChildReopen("s2"))
        assertEquals("child_reopen", reopen.getString("type"))
        assertEquals("s2", reopen.getString("child_id"))
    }

    @Test
    fun aDeleteClosesWithItsUndoSentBackVerbatim() {
        val reply = ok(
            """{"ok":{"sheet":null,"toast":{"message":"Deleted “x”","undo":{"type":"restore_task","id":"t1"}},
                "ask":null,"stale":false,"close":true,"message":null}}""",
        )
        assertNull(reply.sheet)
        assertTrue(reply.close)
        assertEquals("Deleted “x”", reply.toast!!.message)
        assertEquals("restore_task", JSONObject(reply.toast!!.undo).getString("type"))
        assertTrue(reply.wrote)
    }

    @Test
    fun aQuestionAboutOpenStepsWroteNothing() {
        val reply = ok(
            """{"ok":{"sheet":$sheet,"toast":null,"ask":{"kind":"open_steps","title":"2 steps are still open",
                "message":"“Pack” has unticked Checklist items.","count":2},"stale":false,"close":false,"message":null}}""",
        )
        assertEquals("2 steps are still open", reply.ask!!.title)
        assertEquals(2, reply.ask!!.count)
        assertEquals(false, reply.wrote)
    }

    @Test
    fun theOtherAnswersAreTheirOwn() {
        assertEquals(
            SheetResult.NotFound("That Task no longer exists"),
            SheetReplies.sheet("""{"status":"not_found","message":"That Task no longer exists"}"""),
        )
        assertEquals(SheetResult.NotSetUp, SheetReplies.sheet("""{"status":"not_set_up"}"""))
        assertEquals(SheetResult.NeedsUpdate, SheetReplies.sheet("""{"status":"needs_update"}"""))
        assertEquals(
            SheetResult.Failed("That date is in the past"),
            SheetReplies.sheet("""{"err":{"code":"validation","message":"That date is in the past"}}"""),
        )
        assertEquals(SheetResult.Failed(null), SheetReplies.sheet("not json"))
        assertEquals(SheetResult.Failed(null), SheetReplies.sheet(null))
    }

    @Test
    fun theEditViewsReadingAndTheListRows() {
        val reading = SheetReplies.reading(
            """{"ok":{"reading":{"dirty":true,"savable":true,"title_limit":null,
                "spans":[{"key":"p2","kind":"priority","start":14,"end":16,"word":"p2","meaning":"P2","new_list":false}],
                "alternatives":[],"ignored":[]}}}""",
        ) as SheetResult.Ok
        assertTrue(reading.value.savable)
        assertNull(reading.value.titleLimit)
        assertEquals(14, reading.value.spans[0].start)
        val lists = SheetReplies.lists(
            """{"ok":{"lists":[{"id":null,"name":"Inbox","emoji":null,"current":true},{"id":"l1","name":"Home","emoji":"🏠","current":false}]}}""",
        ) as SheetResult.Ok
        assertEquals(listOf(ListRow(null, "Inbox", null, true), ListRow("l1", "Home", "🏠", false)), lists.value)
    }

    @Test
    fun aHoldSaysWhetherItIsWorthRenewing() {
        assertEquals(SheetResult.Ok(false), SheetReplies.held("""{"ok":{"held":false}}"""))
    }

    @Test
    fun aRequestCarriesTheTaskTheZoneTheClockAndTheAction() {
        val zone = ZoneId.of("Asia/Kolkata")
        val request = JSONObject(SheetRequests.request("t1", SheetAction.Complete(null), 0L, zone))
        assertEquals("sheet", request.getString("method"))
        assertEquals("t1", request.getString("task_id"))
        assertEquals("Asia/Kolkata", request.getString("zone"))
        assertEquals("1970-01-01", request.getJSONObject("local").getString("today"))
        assertEquals("complete", request.getJSONObject("action").getString("type"))
        assertTrue(request.getJSONObject("action").isNull("tick_steps"))
    }

    @Test
    fun savingSendsWhatTheViewHoldsAndOpenedWith() {
        val draft = EditFields("new", "notes", "old", "", listOf("k"))
        val action = SheetRequests.action(SheetAction.Save(draft, "opening-1"))
        assertEquals("save", action.getString("type"))
        assertEquals("new", action.getString("title"))
        assertEquals("old", action.getString("base_title"))
        assertEquals("k", action.getJSONArray("ignored").getString(0))
        assertFalse(action.has("prefer"))
        assertEquals("opening-1", action.getString("session_id"))
    }

    @Test
    fun movingToTheInboxSendsNullAndUndoSendsWhatTheToastCarried() {
        assertTrue(SheetRequests.action(SheetAction.Move(null)).isNull("list_id"))
        val undo = SheetRequests.action(SheetAction.Undo("""{"type":"move","id":"t1","list_id":null}"""))
        assertEquals("move", undo.getJSONObject("undo").getString("type"))
    }
}
