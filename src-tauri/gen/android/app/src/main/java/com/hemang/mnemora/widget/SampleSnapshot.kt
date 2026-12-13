package com.hemang.mnemora.widget

/**
 * Built-in sample Tasks for previews. Never the user's data: the settings screen falls back to these
 * when it has nothing real to show, and the picker's static preview layout mirrors them.
 */
object SampleSnapshot {
    private val inbox = RowList("Inbox", null, true)
    private val home = RowList("Home", null, false)

    fun today(appTheme: String? = null) = Snapshot(
        view = "today",
        title = "Today",
        groups = listOf(
            Group(
                "Overdue", Tone.OVERDUE,
                listOf(
                    TaskRow(
                        "sample-1", "Renew passport photos", "p2", true,
                        date = RowDate("Yesterday", DateTone.OVERDUE), list = inbox,
                    ),
                ),
            ),
            Group(
                "Today", Tone.NORMAL,
                listOf(
                    TaskRow("sample-2", "Stand-up notes", "none", false, date = RowDate("09:30", DateTone.NORMAL, timeOnly = true), hasNotes = true, list = inbox),
                    TaskRow("sample-3", "Pay electricity bill", "p1", false, repeats = true, list = home),
                    TaskRow("sample-4", "Call mum", "p3", false, date = RowDate("18:00", DateTone.NORMAL, timeOnly = true), comments = 2, list = inbox),
                    TaskRow("sample-5", "Water the plants", "none", false, list = home),
                ),
            ),
        ),
        empty = null,
        appTheme = appTheme,
    )
}
