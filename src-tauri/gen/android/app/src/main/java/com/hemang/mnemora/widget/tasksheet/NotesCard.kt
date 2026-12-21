package com.hemang.mnemora.widget.tasksheet

import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.quickadd.Ui

/** The rendered Notes, cut to four lines with "Show more"; boxes tick in place. */
class NotesCard(private val ui: Ui, files: FileActions, onTick: (Int, Boolean) -> Unit, onEdit: () -> Unit) {
    private val body = RichTextView(ui, 16f, 1.3f).apply {
        onCheck = onTick
        onElsewhere = onEdit
    }
    private val more = ui.text("", 14f, ui.palette.todo, bold = true).apply {
        visibility = View.GONE
        gravity = Gravity.CENTER_VERTICAL
        minHeight = ui.dp(44)
    }
    /** The notes' files, under their words: tap opens, long-press for Copy · Share · Save to… · Remove. */
    private val strip = FileStrip(ui, files)
    private var open = false
    private var long = false

    val view: LinearLayout = SheetKit.card(ui).apply {
        setPadding(ui.dp(16), ui.dp(14), ui.dp(16), ui.dp(14))
        addView(SheetKit.icon(ui, R.drawable.qa_note, ui.palette.muted), SheetKit.sized(ui, 20, end = 16))
        val column = LinearLayout(ui.context).apply { orientation = LinearLayout.VERTICAL }
        column.addView(body, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        column.addView(more, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
        column.addView(strip.view, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { topMargin = ui.dp(6) })
        addView(column, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        setOnClickListener { onEdit() }
    }

    init {
        more.setOnClickListener {
            open = !open
            fold()
        }
        body.addOnLayoutChangeListener { _, left, _, right, _, oldLeft, _, oldRight, _ ->
            if (right - left != oldRight - oldLeft) body.post { measure() }
        }
    }

    fun bind(notes: Notes) {
        // Notes of files alone still show their card; without words it is only the strip.
        view.visibility = if (notes.empty && notes.files.isEmpty()) View.GONE else View.VISIBLE
        body.visibility = if (notes.empty) View.GONE else View.VISIBLE
        body.show(MarkdownRuns.blocks(notes.blocks))
        strip.bind(notes.files, FileOwner.Notes)
        measure()
    }

    private fun measure() {
        long = body.runsPast(LINES, body.width - body.totalPaddingLeft - body.totalPaddingRight)
        fold()
    }

    private fun fold() {
        body.clamp(if (open) null else LINES)
        val shown = long || open
        more.text = ui.context.getString(if (open) R.string.widget_sheet_show_less else R.string.widget_sheet_show_more)
        more.visibility = if (shown) View.VISIBLE else View.GONE
        // Without the control, the card keeps the same air under its text as above it.
        view.setPadding(view.paddingLeft, view.paddingTop, view.paddingRight, ui.dp(if (shown) 2 else 14))
    }

    private companion object {
        const val LINES = 4
    }
}
