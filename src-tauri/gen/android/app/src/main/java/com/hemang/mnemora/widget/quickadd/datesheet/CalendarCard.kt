package com.hemang.mnemora.widget.quickadd.datesheet

import android.annotation.SuppressLint
import android.graphics.Canvas
import android.graphics.DashPathEffect
import android.graphics.Paint
import android.graphics.Typeface
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.LinearLayout
import android.widget.TextView
import com.hemang.mnemora.widget.quickadd.Ui

/** The weekday letters and the "Fri 11 Dec · 2 tasks" line: on the card, and again where they stick. */
class CalendarHead(ui: Ui) : LinearLayout(ui.context) {
    private val letters = List(7) { ui.text("", 13f, ui.palette.muted).apply { gravity = Gravity.CENTER } }
    private val info = ui.text("", 13f, ui.palette.muted).apply {
        gravity = Gravity.CENTER
        setPadding(0, ui.dp(4), 0, ui.dp(10))
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
    }

    init {
        orientation = VERTICAL
        setPadding(ui.dp(4), ui.dp(14), ui.dp(4), ui.dp(2))
        val row = LinearLayout(ui.context)
        letters.forEach { row.addView(it, LayoutParams(0, WRAP_CONTENT, 1f)) }
        row.importantForAccessibility = IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS
        addView(row, LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        addView(info, LayoutParams(MATCH_PARENT, WRAP_CONTENT))
    }

    fun bind(weekdays: List<String>, line: String) {
        letters.zip(weekdays).forEach { (view, letter) -> view.text = letter }
        info.text = line
    }
}

/** One day: a filled circle when picked, a dotted ring when the Repeat lands on it, a dot for Tasks. */
@SuppressLint("ViewConstructor")
class DayCell(private val ui: Ui, private val onDay: (String) -> Unit) : View(ui.context) {
    private var day: SheetDay? = null
    private val fill = Paint(Paint.ANTI_ALIAS_FLAG)
    private val ring = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = 1.5f * ui.density
        strokeCap = Paint.Cap.ROUND
        pathEffect = DashPathEffect(floatArrayOf(0.1f, 4f * ui.density), 0f)
    }
    private val number = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        textAlign = Paint.Align.CENTER
        textSize = TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP, 17f, resources.displayMetrics)
    }

    fun bind(next: SheetDay?) {
        day = next
        contentDescription = next?.label
        isSelected = next?.selected == true
        importantForAccessibility = if (next == null) IMPORTANT_FOR_ACCESSIBILITY_NO else IMPORTANT_FOR_ACCESSIBILITY_YES
        setOnClickListener(next?.let { d -> OnClickListener { onDay(d.date) } })
        isClickable = next != null
        invalidate()
    }

    override fun onDraw(canvas: Canvas) {
        val d = day ?: return
        val x = width / 2f
        val y = height / 2f
        val radius = 17f * ui.density
        val todo = ui.palette.todo
        if (d.selected) {
            fill.color = todo
            canvas.drawCircle(x, y, radius, fill)
        } else if (d.ring) {
            ring.color = todo
            canvas.drawCircle(x, y, radius - ring.strokeWidth / 2, ring)
        }
        number.color = if (d.selected) ui.palette.onTodo else if (d.today) todo else ui.palette.ink
        number.typeface = if (d.selected || d.today) Typeface.DEFAULT_BOLD else Typeface.DEFAULT
        canvas.drawText(d.day.toString(), x, y - (number.ascent() + number.descent()) / 2, number)
        if (d.tasks > 0) {
            fill.color = if (d.selected) ui.palette.onTodo else ui.palette.faint
            val dot = 2f * ui.density
            val bottom = if (d.selected) 3f * ui.density else 0f
            canvas.drawCircle(x, height - bottom - dot, dot, fill)
        }
    }
}

/** The calendar card: its head, then an endless list of months from this week. */
@SuppressLint("ViewConstructor")
class CalendarCard(private val ui: Ui, private val onDay: (String) -> Unit) : LinearLayout(ui.context) {
    class Month(val key: String, val title: String, val box: LinearLayout, val label: TextView?, val cells: List<List<DayCell>>)

    private val head = CalendarHead(ui)
    private val list = LinearLayout(ui.context).apply { orientation = VERTICAL }
    val months = ArrayList<Month>()

    /** Every week row, in order: the sheet opens through one of them. */
    val weekRows = ArrayList<View>()

    init {
        orientation = VERTICAL
        background = ui.round(ui.palette.surface2, 12, ui.palette.line)
        setPadding(1, 1, 1, ui.dp(8))
        addView(head, LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        addView(list, LayoutParams(MATCH_PARENT, WRAP_CONTENT))
    }

    fun bindHead(weekdays: List<String>, info: String) = head.bind(weekdays, info)

    /** [drawn] from the first month: the months already here are repainted, the rest added. */
    fun show(drawn: List<SheetMonth>) {
        if (months.size > drawn.size || months.indices.any { months[it].key != drawn[it].key }) {
            list.removeAllViews()
            months.clear()
            weekRows.clear()
        }
        months.indices.forEach { bind(months[it], drawn[it]) }
        append(drawn.drop(months.size))
    }

    fun append(more: List<SheetMonth>) {
        for (month in more) {
            if (months.any { it.key == month.key }) continue
            val box = LinearLayout(ui.context).apply {
                orientation = VERTICAL
                setPadding(ui.dp(4), 0, ui.dp(4), 0)
            }
            // The first month has no label: its name shows only where it sticks.
            val label = if (months.isEmpty()) {
                null
            } else {
                ui.text(month.title, 17f, ui.palette.ink, bold = true, serif = true).apply {
                    gravity = Gravity.CENTER
                    setPadding(0, ui.dp(16), 0, ui.dp(8))
                }.also { box.addView(it, LayoutParams(MATCH_PARENT, WRAP_CONTENT)) }
            }
            val cells = month.weeks.map { week ->
                val row = LinearLayout(ui.context)
                val rowCells = week.map { day -> DayCell(ui, onDay).also { it.bind(day) } }
                rowCells.forEach { row.addView(it, LayoutParams(0, ui.dp(38), 1f)) }
                box.addView(row, LayoutParams(MATCH_PARENT, WRAP_CONTENT))
                weekRows.add(row)
                rowCells
            }
            months.add(Month(month.key, month.title, box, label, cells))
            list.addView(box, LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        }
    }

    private fun bind(month: Month, drawn: SheetMonth) {
        month.cells.zip(drawn.weeks).forEach { (cells, days) -> cells.zip(days).forEach { (cell, day) -> cell.bind(day) } }
    }
}
