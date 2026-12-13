package com.hemang.mnemora.widget.quickadd.datesheet

import android.text.Editable
import android.text.TextWatcher
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.Toast
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.quickadd.QuickAddSession
import com.hemang.mnemora.widget.quickadd.QuickResult
import com.hemang.mnemora.widget.quickadd.ScreenEdges
import com.hemang.mnemora.widget.quickadd.Ui

/**
 * The app's "Add time" sheet: a typed time with its matches, the four parts of the day, and "No
 * time" when one is set. A tap picks and closes; the Date sheet still saves it only with Save.
 */
class TimeSheet(
    private val ui: Ui,
    layer: FrameLayout,
    private val session: QuickAddSession,
    edges: ScreenEdges,
    private val current: String?,
    private val onPick: (String?) -> Unit,
    private val onClosed: () -> Unit,
) {
    private val sheet = DragSheet(ui, footer = null, dimmed = true) { close() }
    private val field = SheetField(ui, R.drawable.qa_clock, ui.context.getString(R.string.widget_time_hint), 48)
    private val rows = LinearLayout(ui.context).apply {
        orientation = LinearLayout.VERTICAL
        setPadding(ui.dp(8), 0, ui.dp(8), ui.dp(12))
    }
    private var model: TimeModel? = null

    /** The text [model] answers. */
    private var answered = ""

    /** Enter came before the answer to what is typed. */
    private var entered = false
    private var shown = false

    init {
        sheet.content.addView(sheetHeading(ui, ui.context.getString(R.string.widget_date_add_time)))
        sheet.content.addView(field, sheetFieldParams(ui))
        sheet.content.addView(rows, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        field.input.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = Unit
            override fun afterTextChanged(s: Editable?) = readTimes()
        })
        field.input.setOnEditorActionListener { _, _, _ -> enter(); true }
        layer.addView(sheet, fill())
        sheet.setEdges(edges)
        readTimes()
    }

    fun setEdges(edges: ScreenEdges) = sheet.setEdges(edges)

    fun close() {
        ui.hideKeyboard(field)
        sheet.close(onClosed)
    }

    private fun readTimes() {
        val text = field.input.text.toString()
        session.ask({ DateSheetReplies.times(session.bridge(DateSheetRequests.times(text))) }) { reply ->
            if (text != field.input.text.toString()) return@ask
            val got = (reply as? QuickResult.Ok)?.value ?: return@ask failed(reply)
            model = got
            answered = text
            render(got)
            if (!shown) {
                shown = true
                sheet.open { viewport -> minOf(sheet.content.height.toFloat(), 0.62f * viewport) }
            }
            if (entered) enter()
        }
    }

    /** Say why. A sheet that never showed goes away, so "Add time" can be tried again. */
    private fun failed(reply: QuickResult<TimeModel>) {
        val words = (reply as? QuickResult.Failed)?.message ?: ui.context.getString(R.string.widget_quick_add_failed)
        Toast.makeText(ui.context.applicationContext, words, Toast.LENGTH_SHORT).show()
        entered = false
        if (!shown) close()
    }

    private fun enter() {
        entered = answered != field.input.text.toString()
        if (entered) return
        model?.matches?.firstOrNull()?.let { pick(it.time) }
    }

    private fun pick(time: String?) {
        close()
        onPick(time)
    }

    private fun render(model: TimeModel) {
        rows.removeAllViews()
        model.matches.forEachIndexed { i, match -> add(match.text, null, R.drawable.qa_clock, i == 0) { pick(match.time) } }
        if (model.unreadable) {
            rows.addView(
                ui.text(ui.context.getString(R.string.widget_time_unreadable), 15f, ui.palette.muted)
                    .apply { setPadding(ui.dp(16), ui.dp(12), ui.dp(16), ui.dp(12)) },
            )
        }
        model.parts.forEach { part -> add(part.label, part.text, R.drawable.qa_clock, false) { pick(part.time) } }
        if (current != null) add(ui.context.getString(R.string.widget_time_none), null, R.drawable.qa_x, false) { pick(null) }
    }

    private fun add(words: String, at: String?, icon: Int, first: Boolean, onClick: () -> Unit) {
        val row = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(ui.dp(12), 0, ui.dp(12), 0)
            background = ui.pressable(ui.round(if (first) ui.palette.active else 0, 12), 12)
            addView(ui.image(icon, ui.palette.muted), LinearLayout.LayoutParams(ui.dp(20), ui.dp(20)).apply { marginEnd = ui.dp(16) })
            addView(ui.text(words, 17f, ui.palette.ink), LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
            if (at != null) addView(ui.text(at, 15f, ui.palette.muted))
            contentDescription = listOfNotNull(words, at).joinToString(", ")
            isSelected = first
            setOnClickListener(View.OnClickListener { onClick() })
        }
        rows.addView(row, LinearLayout.LayoutParams(MATCH_PARENT, ui.dp(52)))
    }
}
