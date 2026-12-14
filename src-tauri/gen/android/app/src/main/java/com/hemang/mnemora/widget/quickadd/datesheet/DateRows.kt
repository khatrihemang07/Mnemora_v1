package com.hemang.mnemora.widget.quickadd.datesheet

import android.annotation.SuppressLint
import android.text.InputType
import android.text.TextUtils
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.quickadd.Ui

/** A full-radius field with an icon, as the Date sheet's and the Time sheet's are. */
class SheetField(private val ui: Ui, icon: Int, hint: String, minHeight: Int) : LinearLayout(ui.context) {
    val input = EditText(ui.context).apply {
        background = null
        this.hint = hint
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 17f)
        setTextColor(ui.palette.ink)
        setHintTextColor(ui.palette.muted)
        highlightColor = com.hemang.mnemora.widget.Palette.withAlpha(ui.palette.todo, 0.3f)
        textCursorDrawable = android.graphics.drawable.GradientDrawable().apply { setColor(ui.palette.todo); setSize(ui.dp(2), 0) }
        inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
        maxLines = 1
        ellipsize = TextUtils.TruncateAt.END
        imeOptions = EditorInfo.IME_ACTION_DONE or EditorInfo.IME_FLAG_NO_EXTRACT_UI
        setPadding(0, 0, 0, 0)
    }
    private var bad = false

    init {
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = ui.dp(minHeight)
        setPadding(ui.dp(18), 0, ui.dp(18), 0)
        addView(ui.image(icon, ui.palette.muted), LayoutParams(ui.dp(20), ui.dp(20)).apply { marginEnd = ui.dp(14) })
        addView(input, LayoutParams(0, WRAP_CONTENT, 1f))
        setOnClickListener { ui.showKeyboard(input) }
        paint()
    }

    /** Text that cannot be read keeps its place, with a warning outline. */
    fun warn(on: Boolean) {
        if (bad == on) return
        bad = on
        paint()
    }

    private fun paint() {
        background = ui.round(ui.palette.active, 28, ui.palette.warning.takeIf { bad }, 1.5f)
    }
}

/** A quick day: its icon in its own colour, the words and the weekday. [picked] lights it (Reschedule's No date). */
fun quickRow(ui: Ui, row: QuickRow, picked: Boolean = false, onPick: () -> Unit): View {
    val (icon, tone) = when (row.key) {
        "today" -> R.drawable.qa_calendar_check to ui.palette.success
        "tomorrow" -> R.drawable.qa_sun to ui.palette.warning
        "weekend" -> R.drawable.qa_sofa to ui.palette.todo
        "next_week" -> R.drawable.qa_calendar_arrow_up to ui.palette.hueAi
        else -> R.drawable.qa_circle_slash to ui.palette.muted
    }
    return LinearLayout(ui.context).apply {
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = ui.dp(52)
        setPadding(ui.dp(16), 0, ui.dp(16), 0)
        background = ui.pressable(ui.round(if (picked) ui.palette.active else ui.palette.surface2, 12, ui.palette.line), 12)
        isSelected = picked
        addView(ui.image(icon, tone), LinearLayout.LayoutParams(ui.dp(24), ui.dp(24)).apply { marginEnd = ui.dp(16) })
        addView(ui.oneLine(ui.text(row.label, 17f, ui.palette.ink, bold = true)), LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        if (row.hint.isNotEmpty()) addView(ui.text(row.hint, 15f, ui.palette.muted))
        contentDescription = listOf(row.label, row.hint).filter { it.isNotEmpty() }.joinToString(", ")
        setOnClickListener { onPick() }
    }
}

/** The pinned foot: "Add time" or its chip, "Repeat" or its chip, and Save. */
@SuppressLint("ViewConstructor")
class DateFooter(
    private val ui: Ui,
    private val onTime: () -> Unit,
    private val onClearTime: () -> Unit,
    private val onRepeat: (View) -> Unit,
    private val onClearRepeat: () -> Unit,
    onSave: () -> Unit,
) : LinearLayout(ui.context) {
    private val time = Row(R.drawable.qa_clock, R.string.widget_date_add_time, R.string.widget_date_remove_time, { onTime() }, { onClearTime() })
    private val repeat = Row(R.drawable.qa_repeat, R.string.widget_quick_add_repeat, R.string.widget_date_remove_repeat, { onRepeat(it) }, { onClearRepeat() })
    private val save: View

    init {
        orientation = VERTICAL
        setBackgroundColor(ui.palette.pop)
        setPadding(ui.dp(8), ui.dp(6), ui.dp(8), ui.dp(12))
        addView(time.view, LayoutParams(MATCH_PARENT, ui.dp(52)))
        addView(repeat.view, LayoutParams(MATCH_PARENT, ui.dp(52)).apply { topMargin = ui.dp(2) })
        save = ui.text(ui.context.getString(R.string.widget_date_save), 15f, ui.palette.onTodo, bold = true).apply {
            gravity = Gravity.CENTER
            minWidth = ui.dp(72)
            setPadding(ui.dp(20), 0, ui.dp(20), 0)
            background = ui.pressable(ui.round(ui.palette.todo, 12), 12)
            elevation = ui.dp(3).toFloat()
            setOnClickListener { onSave() }
        }
        addView(save, LayoutParams(WRAP_CONTENT, ui.dp(44)).apply { gravity = Gravity.END; topMargin = ui.dp(8) })
    }

    val repeatRow: View get() = repeat.view

    fun showSaveOn(on: Boolean) {
        save.alpha = if (on) 1f else 0.5f
    }

    fun bind(timeChip: String?, repeatChip: String?) {
        time.bind(timeChip)
        repeat.bind(repeatChip)
    }

    /** The whole row opens its choices; the chip's × is a button of its own. */
    private inner class Row(icon: Int, private val label: Int, clearLabel: Int, open: (View) -> Unit, clear: () -> Unit) {
        private val glyph = ui.image(icon, ui.palette.muted)
        private val words = ui.text(ui.context.getString(label), 17f, ui.palette.muted)
        private val chipText = ui.oneLine(ui.text("", 15f, ui.palette.ink))
        private val chip = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            background = ui.round(ui.palette.active, 12)
            setPadding(ui.dp(14), 0, 0, 0)
            addView(chipText)
            addView(
                ui.iconButton(R.drawable.qa_x, ui.palette.ink, 38, 16, ui.context.getString(clearLabel)) { clear() },
                LinearLayout.LayoutParams(ui.dp(38), ui.dp(38)),
            )
        }
        val view = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(ui.dp(16), 0, ui.dp(16), 0)
            background = ui.pressable(ui.round(ui.palette.surface2, 12, ui.palette.line), 12)
            addView(glyph, LinearLayout.LayoutParams(ui.dp(20), ui.dp(20)).apply { marginEnd = ui.dp(16) })
            addView(words)
            addView(chip, LinearLayout.LayoutParams(WRAP_CONTENT, ui.dp(38)))
            setOnClickListener { open(this) }
        }

        fun bind(value: String?) {
            chipText.text = value.orEmpty()
            chip.visibility = if (value == null) View.GONE else View.VISIBLE
            words.visibility = if (value == null) View.VISIBLE else View.GONE
            glyph.imageTintList = android.content.res.ColorStateList.valueOf(if (value == null) ui.palette.muted else ui.palette.ink)
            view.contentDescription = ui.context.getString(label) + value?.let { ": $it" }.orEmpty()
        }
    }
}

/** The sheet's large heading, "Date" or "Add time". */
fun sheetHeading(ui: Ui, words: String) = ui.text(words, 24f, ui.palette.ink, bold = true, serif = true).apply {
    setPadding(ui.dp(16), ui.dp(4), ui.dp(16), ui.dp(12))
}

/** A field's margins on a sheet. */
fun sheetFieldParams(ui: Ui) = LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply {
    setMargins(ui.dp(8), 0, ui.dp(8), ui.dp(8))
}

/** Fills the frame a sheet sits in. */
fun fill() = FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT)
