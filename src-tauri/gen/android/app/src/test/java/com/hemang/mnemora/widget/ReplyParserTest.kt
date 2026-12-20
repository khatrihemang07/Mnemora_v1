package com.hemang.mnemora.widget

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ReplyParserTest {
    private val ok = """
        {"ok":{"view":"upcoming","app_theme":"oled","title":"Upcoming","empty":null,
         "groups":[
           {"heading":"Overdue","tone":"overdue","rows":[
             {"id":"a","title":"Renew passport","ring":"p2","overdue":true,
              "date":{"text":"Mon","tone":"overdue","time_only":false},"repeats":true,"has_notes":true,"comments":3,
              "list":{"name":"Home","emoji":"🏠","inbox":false}}]},
           {"heading":"Saturday, 12 Dec • Today","tone":"normal","rows":[
             {"id":"b","title":"Call mum","ring":"none","overdue":false,"date":null,"repeats":false,
              "has_notes":false,"comments":0,"list":{"name":"Inbox","emoji":null,"inbox":true}}]},
           {"heading":"Monday, 14 Dec","tone":"normal","rows":[]}]}}
    """.trimIndent()

    private val snapshot get() = (ReplyParser.parse(ok) as Reply.Ok).snapshot

    @Test
    fun readsASnapshot() {
        assertEquals("upcoming", snapshot.view)
        assertEquals("Upcoming", snapshot.title)
        assertEquals("oled", snapshot.appTheme)
        assertNull(snapshot.empty)
        assertEquals(Tone.OVERDUE, snapshot.groups[0].tone)
        assertEquals(
            TaskRow(
                "a", "Renew passport", "p2", true, RowDate("Mon", DateTone.OVERDUE),
                repeats = true, hasNotes = true, comments = 3, list = RowList("Home", "🏠", false),
            ),
            snapshot.groups[0].rows[0],
        )
        val plain = snapshot.groups[1].rows[0]
        assertNull(plain.date)
        assertFalse(plain.repeats)
        assertEquals(RowList("Inbox", null, true), plain.list)
    }

    @Test
    fun aParentCarriesItsCountAndAFlatSubtaskItsParent() {
        val rows = """
            {"ok":{"view":"today","app_theme":"","title":"Today","empty":null,"groups":[
              {"heading":null,"tone":"normal","rows":[
                {"id":"p","title":"Trip","ring":"none","overdue":false,"date":null,"repeats":false,"has_notes":false,
                 "comments":0,"list":null,"parent_id":null,"depth":0,"child_done":1,"child_total":3,"parent_title":null},
                {"id":"c","title":"Pack","ring":"none","overdue":false,"date":null,"repeats":false,"has_notes":false,
                 "comments":0,"list":null,"parent_id":"p","depth":0,"child_done":0,"child_total":0,"parent_title":"Trip"}]}]}}
        """.trimIndent()
        val read = (ReplyParser.parse(rows) as Reply.Ok).snapshot.groups[0].rows
        assertEquals(1, read[0].childDone)
        assertEquals(3, read[0].childTotal)
        assertNull(read[0].parentTitle)
        assertEquals("Trip", read[1].parentTitle)
        assertEquals(0, read[1].childTotal)
        // A reply from before Sub-tasks reads as no counts.
        assertEquals(0, snapshot.groups[0].rows[0].childTotal)
        assertNull(snapshot.groups[0].rows[0].parentTitle)
    }

    @Test
    fun aDateSaysWhetherItIsATimeAlone() {
        val timed = ok.replace(""""text":"Mon","tone":"overdue","time_only":false""", """"text":"09:30","tone":"overdue","time_only":true""")
        val snapshot = (ReplyParser.parse(timed) as Reply.Ok).snapshot
        assertEquals(RowDate("09:30", DateTone.OVERDUE, timeOnly = true), snapshot.groups[0].rows[0].date)
    }

    @Test
    fun anEmptyUpcomingDayKeepsItsHeadingWithNoRows() {
        assertEquals("Monday, 14 Dec", snapshot.groups[2].heading)
        assertTrue(snapshot.groups[2].rows.isEmpty())
    }

    @Test
    fun everyDateToneIsRead() {
        val tones = mapOf(
            "normal" to DateTone.NORMAL, "overdue" to DateTone.OVERDUE, "today" to DateTone.TODAY,
            "tomorrow" to DateTone.TOMORROW, "week" to DateTone.WEEK, "new" to DateTone.NORMAL,
        )
        for ((key, tone) in tones) assertEquals(key, tone, DateTone.of(key))
    }

    @Test
    fun readsAnEmptyState() {
        val json = """{"ok":{"view":"today","app_theme":"","title":"Today","groups":[],
            "empty":{"title":"No tasks","line":"Next: Dentist, tomorrow 11:00"}}}"""
        val snapshot = (ReplyParser.parse(json) as Reply.Ok).snapshot
        assertEquals(EmptyState("No tasks", "Next: Dentist, tomorrow 11:00"), snapshot.empty)
        assertNull(snapshot.appTheme)
    }

    @Test
    fun aGroupWithoutAHeadingHasNoHeadingText() {
        val json = """{"ok":{"view":"inbox","app_theme":null,"title":"Inbox","empty":null,
            "groups":[{"heading":null,"tone":"normal","rows":[]}]}}"""
        assertNull((ReplyParser.parse(json) as Reply.Ok).snapshot.groups[0].heading)
    }

    @Test
    fun onlyTheOverdueHeadingCarriesTheRescheduleLink() {
        val json = """{"ok":{"view":"today","app_theme":null,"title":"Today","empty":null,
            "groups":[{"heading":"Overdue","tone":"overdue","reschedule":true,"rows":[]},
                      {"heading":"Today","tone":"normal","reschedule":false,"rows":[]},
                      {"heading":"Inbox","tone":"normal","rows":[]}]}}"""
        val groups = (ReplyParser.parse(json) as Reply.Ok).snapshot.groups
        assertTrue(groups[0].reschedule)
        assertFalse(groups[1].reschedule)
        // A snapshot from before the link existed has no flag.
        assertFalse(groups[2].reschedule)
    }

    @Test
    fun readsTheStatuses() {
        assertEquals(Reply.NotSetUp, ReplyParser.parse("""{"status":"not_set_up"}"""))
        assertEquals(Reply.NeedsUpdate, ReplyParser.parse("""{"status":"needs_update"}"""))
    }

    @Test
    fun aDeletedListIsReportedAsSuch() {
        val err = """{"err":{"code":"not_found","message":"That List no longer exists"}}"""
        assertEquals(Reply.ListMissing, ReplyParser.parse(err))
    }

    @Test
    fun readsTheListsForSetup() {
        val json = """{"ok":{"app_theme":"dark","lists":[
            {"id":"a","name":"Home","emoji":"🏠","label":"🏠 Home"},
            {"id":"b","name":"Work","emoji":null,"label":"Work"}]}}"""
        val choices = ReplyParser.parseLists(json)!!
        assertEquals("dark", choices.appTheme)
        assertEquals(listOf(ListChoice("a", "Home", "🏠", "🏠 Home"), ListChoice("b", "Work", null, "Work")), choices.lists)
    }

    @Test
    fun noListsWhenTheBridgeCannotAnswer() {
        for (bad in listOf(null, "", "not json", """{"status":"not_set_up"}""", """{"err":{"code":"x"}}""", """{"ok":{}}""")) {
            assertNull("$bad", ReplyParser.parseLists(bad))
        }
    }

    @Test
    fun anythingElseIsFailed() {
        val err = """{"err":{"code":"database","message":"Database error"}}"""
        for (bad in listOf(err, "", "not json", "[]", "{}", """{"ok":{"view":"today"}}""", null)) {
            assertEquals("$bad", Reply.Failed, ReplyParser.parse(bad))
        }
    }
}
