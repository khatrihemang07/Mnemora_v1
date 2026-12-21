package com.hemang.mnemora.widget.tasksheet

import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.quickadd.Ui

/** What a tap in the Sub-tasks section asks for. */
interface SubtaskActions {
    /** The +, or the "Add sub-task" row: Quick add opens set to this Task. */
    fun addSubtask()

    /** A row's title: that Sub-task's own sheet. */
    fun openSubtask(id: String)

    /** A row's checkbox. */
    fun tickSubtask(row: Subtask)
}

/**
 * A Task's Sub-tasks in its sheet, as the app's `SubtasksSection` on a phone: a card headed
 * "Sub-tasks done/total" with a + and a chevron that folds it, then one row per direct Sub-task
 * (a checkbox, the title and its date). With none it is one "Add sub-task" row. Rust words the
 * counts and dates; the card only draws them (ADR 0025, ADR 0029).
 */
class SubtasksSection(private val ui: Ui, private val actions: SubtaskActions) {
    private val palette = ui.palette
    private var folded = false
    private var data = Subtasks(0, 0, emptyList())

    private val add = SheetKit.pressableCard(ui) { actions.addSubtask() }.apply {
        minimumHeight = ui.dp(52)
        setPadding(ui.dp(16), 0, ui.dp(16), 0)
        addView(SheetKit.icon(ui, R.drawable.qa_plus, palette.muted), SheetKit.sized(ui, 20, end = 12))
        addView(ui.text(ui.context.getString(R.string.widget_sheet_add_subtask), 15f, palette.muted))
    }
    private val count = ui.text("", 15f, palette.muted)
    private val chevron = SheetKit.icon(ui, R.drawable.qa_chevron, palette.muted)
    private val rows = LinearLayout(ui.context).apply { orientation = LinearLayout.VERTICAL }
    private val section = SheetKit.card(ui, LinearLayout.VERTICAL)

    val view = LinearLayout(ui.context).apply {
        orientation = LinearLayout.VERTICAL
        addView(add, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        addView(section, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
    }

    init {
        val head = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = ui.dp(48)
            setPadding(ui.dp(16), 0, ui.dp(4), 0)
        }
        val fold = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = ui.dp(48)
            background = ui.pressable(ui.round(0, 8), 8)
            contentDescription = ui.context.getString(R.string.widget_sheet_fold_subtasks)
            addView(ui.text(ui.context.getString(R.string.widget_sheet_subtasks), 15f, palette.ink, bold = true, serif = true))
            addView(count, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { marginStart = ui.dp(8) })
            addView(chevron, SheetKit.sized(ui, 16, end = 8))
            setOnClickListener {
                folded = !folded
                draw()
            }
        }
        head.addView(fold, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        val plus = SheetKit.iconButton(ui, R.drawable.qa_plus, palette.muted, ui.context.getString(R.string.widget_sheet_add_subtask)) { actions.addSubtask() }
        head.addView(plus, SheetKit.sized(ui, 44))
        section.addView(head, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        section.addView(rows, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
    }

    fun bind(next: Subtasks) {
        data = next
        draw()
    }

    private fun draw() {
        val any = data.total > 0
        add.visibility = if (any) View.GONE else View.VISIBLE
        section.visibility = if (any) View.VISIBLE else View.GONE
        count.text = "${data.done}/${data.total}"
        // Open it is the chevron up; folded away it points down.
        chevron.rotation = if (folded) 0f else 180f
        rows.removeAllViews()
        rows.visibility = if (folded) View.GONE else View.VISIBLE
        if (!folded) data.rows.forEach { rows.addView(row(it), LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT)) }
    }

    private fun row(sub: Subtask): View {
        val box = DiamondView(ui).apply {
            val label = ui.context.getString(if (sub.isOpen) R.string.widget_complete_task else R.string.widget_reopen_task, sub.plain)
            bind(sub.checkbox, label)
            setOnClickListener { actions.tickSubtask(sub) }
        }
        val words = RichTextView(ui, 15f, 1.2f).apply {
            val rich = MarkdownRuns.inline(sub.spans)
            // A closed Sub-task is struck through, and Won't do is fainter, as in the app.
            show(if (sub.isOpen) rich else rich.copy(spans = rich.spans + Span(0, rich.text.length, Style.Strike)))
            setTextColor(if (sub.isOpen) palette.ink else if (sub.state == "wont") palette.faint else palette.muted)
            contentDescription = ui.context.getString(R.string.widget_sheet_open_subtask, sub.plain)
            onElsewhere = { actions.openSubtask(sub.id) }
        }
        return LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = ui.dp(48)
            setPadding(ui.dp(4), ui.dp(2), ui.dp(16), ui.dp(2))
            background = ui.pressable(ui.round(0, 8), 8)
            setOnClickListener { actions.openSubtask(sub.id) }
            addView(box, SheetKit.sized(ui, 44))
            addView(words, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { marginStart = ui.dp(2) })
            sub.date?.let {
                addView(
                    ui.text(it.label, 12f, SheetKit.whenColor(palette, it.tone)),
                    LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { marginStart = ui.dp(8) },
                )
            }
        }
    }
}
