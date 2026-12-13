package com.hemang.mnemora.widget.tasksheet

import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.quickadd.Ui

/** The app's `TaskCap`: checkbox, title on one line and ⋯, once the title has scrolled off. */
class CompactBar(ui: Ui, onToggle: () -> Unit, onMore: () -> Unit) {
    private val box = DiamondView(ui).apply { setOnClickListener { onToggle() } }
    private val title = ui.oneLine(ui.text("", 16f, ui.palette.ink, bold = true, serif = true))
    private var shown = false

    val view = LinearLayout(ui.context).apply {
        orientation = LinearLayout.VERTICAL
        setBackgroundColor(ui.palette.pop)
        isClickable = true
        visibility = View.GONE
        val row = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(ui.dp(6), 0, ui.dp(4), 0)
            addView(box, SheetKit.sized(ui, 44))
            addView(title, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { marginStart = ui.dp(4) })
            addView(SheetKit.iconButton(ui, R.drawable.qa_ellipsis, ui.palette.muted, ui.context.getString(R.string.widget_sheet_actions)) { onMore() }, SheetKit.sized(ui, 44))
        }
        addView(row, LinearLayout.LayoutParams(MATCH_PARENT, ui.dp(HEIGHT)))
        addView(SheetKit.hairline(ui))
    }

    fun bind(data: SheetData, label: String) {
        box.bind(data.checkbox, label)
        title.text = data.title.plain
    }

    fun show(next: Boolean) {
        if (next == shown) return
        shown = next
        view.animate().cancel()
        if (next) {
            view.alpha = 0f
            view.visibility = View.VISIBLE
            view.animate().alpha(1f).setDuration(FADE_MS)
        } else {
            view.animate().alpha(0f).setDuration(FADE_MS).withEndAction { view.visibility = View.GONE }
        }
    }

    companion object {
        const val HEIGHT = 52
        private const val FADE_MS = 160L
    }
}
