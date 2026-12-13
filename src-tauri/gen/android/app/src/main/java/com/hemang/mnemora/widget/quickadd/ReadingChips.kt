package com.hemang.mnemora.widget.quickadd

import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.Palette

/** The app's "word → meaning ×" chips, then the words that lost and the words kept as text. */
class ReadingChips(
    private val ui: Ui,
    private val onKeep: (MarkedWord) -> Unit,
    private val onUse: (MarkedWord) -> Unit,
    private val onReadAgain: (MarkedWord) -> Unit,
) {
    val view = FlowLayout(ui.context, ui.dp(6), ui.dp(6)).apply {
        visibility = View.GONE
        setPadding(0, ui.dp(6), 0, 0)
    }

    fun render(reading: Reading?) {
        view.removeAllViews()
        if (reading == null || (reading.spans.isEmpty() && reading.alternatives.isEmpty() && reading.ignored.isEmpty())) {
            view.visibility = View.GONE
            return
        }
        view.visibility = View.VISIBLE
        reading.spans.forEach { view.addView(understood(it)) }
        reading.alternatives.forEach { word ->
            val label = "${word.word} → ${word.meaning} · ${ui.context.getString(R.string.widget_quick_add_use_instead)}"
            view.addView(dashed(label, iconOf(word.kind), null) { onUse(word) })
        }
        reading.ignored.forEach { word ->
            val label = ui.context.getString(R.string.widget_quick_add_kept, word.word)
            view.addView(dashed(label, null, R.drawable.qa_undo) { onReadAgain(word) })
        }
    }

    private fun understood(word: MarkedWord): View {
        val todo = ui.palette.todo
        val box = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            background = ui.round(Palette.withAlpha(todo, 0.14f), 14)
        }
        val label = ui.oneLine(ui.text("${word.word} → ${word.meaning}", 12f, todo)).apply {
            maxWidth = ui.dp(240)
            gravity = Gravity.CENTER_VERTICAL
            compoundDrawablePadding = ui.dp(4)
            setCompoundDrawablesRelative(ui.icon(iconOf(word.kind), todo, 12), null, null, null)
            setPadding(ui.dp(8), 0, 0, 0)
        }
        val cross = ui.iconButton(R.drawable.qa_x, todo, 28, 12, ui.context.getString(R.string.widget_quick_add_keep_as_text, word.word)) { onKeep(word) }
        box.addView(label)
        box.addView(cross, LinearLayout.LayoutParams(ui.dp(28), ui.dp(28)))
        return box
    }

    private fun dashed(label: String, before: Int?, after: Int?, onClick: () -> Unit) =
        ui.oneLine(ui.text(label, 12f, ui.palette.faint)).apply {
            background = ui.round(0, 14, ui.palette.lineStrong, dashed = true)
            gravity = Gravity.CENTER_VERTICAL
            height = ui.dp(28)
            maxWidth = ui.dp(300)
            compoundDrawablePadding = ui.dp(4)
            setCompoundDrawablesRelative(before?.let { ui.icon(it, ui.palette.faint, 12) }, null, after?.let { ui.icon(it, ui.palette.faint, 12) }, null)
            setPadding(ui.dp(8), 0, ui.dp(8), 0)
            layoutParams = android.view.ViewGroup.LayoutParams(WRAP_CONTENT, ui.dp(28))
            setOnClickListener { onClick() }
        }

    private fun iconOf(kind: String) = when (kind) {
        "date" -> R.drawable.qa_calendar
        "time" -> R.drawable.qa_clock
        "repeat" -> R.drawable.qa_repeat
        "list" -> R.drawable.qa_list
        else -> R.drawable.qa_flag
    }
}
