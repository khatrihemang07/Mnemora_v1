package com.hemang.mnemora.widget.quickadd

import android.graphics.Typeface
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.util.TypedValue
import android.view.Gravity
import android.view.KeyEvent
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.LinearLayout
import android.widget.ScrollView
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.Palette

/**
 * The docked card and what hangs around it, as one column: the `#` suggestions above, the card
 * (title, notes, the reading chips, then +, List, Date, Priority and Add).
 */
class CardView(
    private val ui: Ui,
    val title: TitleInput,
    private val actions: Actions,
) {
    /** What a tap on the card asks for. */
    interface Actions {
        fun swipedDown()
        fun plus(anchor: View)
        fun list(anchor: View)
        fun date()
        fun priority(anchor: View)
        fun add()
        fun keep(word: MarkedWord)
        fun use(word: MarkedWord)
        fun readAgain(word: MarkedWord)
        fun notesChanged()
        fun back(): Boolean
    }

    private val palette = ui.palette
    val card = SwipeCard(ui.context) { actions.swipedDown() }
    val column = LinearLayout(ui.context).apply { orientation = LinearLayout.VERTICAL }
    val chips = PropertyChips(ui, actions::list, actions::date, actions::priority)
    private val readingChips = ReadingChips(ui, actions::keep, actions::use, actions::readAgain)
    private val limit = ui.text("", 12f, palette.danger).apply {
        setPadding(0, ui.dp(4), 0, 0)
        visibility = View.GONE
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
    }
    private val suggestionRows = LinearLayout(ui.context).apply { orientation = LinearLayout.VERTICAL }
    private val suggestionPanel = ScrollView(ui.context).apply {
        visibility = View.GONE
        isFocusable = false
        background = ui.round(palette.pop, 12, palette.line)
        clipToOutline = true
        setPadding(0, ui.dp(4), 0, ui.dp(4))
        addView(suggestionRows)
    }
    private val notesBox = LinearLayout(ui.context).apply {
        orientation = LinearLayout.VERTICAL
        visibility = View.GONE
    }
    val notes = CaptureEditText(ui.context)
    private val add = ui.iconButton(R.drawable.qa_arrow_up, palette.onTodo, SEND_DP, 20, ui.context.getString(R.string.widget_quick_add_add)) { actions.add() }
    val plus = ui.iconButton(R.drawable.qa_plus, palette.ink, CHIP_DP, 20, ui.context.getString(R.string.widget_quick_add_more)) {}

    val notesText: String get() = notes.text.toString()
    val notesOpen: Boolean get() = notesBox.visibility == View.VISIBLE

    init {
        card.orientation = LinearLayout.VERTICAL
        card.background = ui.round(palette.pop, RADIUS_DP)
        card.isClickable = true
        card.setPadding(ui.dp(SIDE_DP), ui.dp(HANDLE_TOP_DP), ui.dp(SIDE_DP), ui.dp(BOTTOM_DP))

        val handle = View(ui.context).apply { background = ui.round(Palette.withAlpha(palette.ink, 0.2f), 2) }
        card.addView(handle, LinearLayout.LayoutParams(ui.dp(24), ui.dp(4)).apply { gravity = Gravity.CENTER_HORIZONTAL })
        card.addView(title.field, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { topMargin = ui.dp(10) })
        card.addView(limit, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        buildNotes()
        card.addView(notesBox, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        card.addView(readingChips.view, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))

        plus.background = ui.pressable(ui.round(palette.active, CHIP_RADIUS_DP), CHIP_RADIUS_DP)
        plus.setOnClickListener { actions.plus(it) }
        add.background = ui.pressable(ui.round(palette.todo, SEND_RADIUS_DP), SEND_RADIUS_DP)
        val row = LinearLayout(ui.context).apply { gravity = Gravity.CENTER_VERTICAL }
        row.addView(plus, LinearLayout.LayoutParams(ui.dp(CHIP_DP), ui.dp(CHIP_DP)))
        // The strip ends in a hard cut, 8 dp before Send.
        row.addView(chips.view, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { marginStart = ui.dp(8); marginEnd = ui.dp(8) })
        row.addView(add, LinearLayout.LayoutParams(ui.dp(SEND_DP), ui.dp(SEND_DP)))
        card.addView(row, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { topMargin = ui.dp(16) })

        column.addView(suggestionPanel, LinearLayout.LayoutParams(ui.dp(240), WRAP_CONTENT).apply { bottomMargin = ui.dp(4); marginStart = ui.dp(8) })
        column.addView(card, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
    }

    private fun buildNotes() {
        notesBox.addView(
            View(ui.context).apply { setBackgroundColor(palette.line) },
            LinearLayout.LayoutParams(MATCH_PARENT, maxOf(1, ui.dp(1))).apply { topMargin = ui.dp(4) },
        )
        notes.apply {
            background = null
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 14.4f)
            typeface = Typeface.SERIF
            setTextColor(palette.muted)
            setHintTextColor(palette.faint)
            textCursorDrawable = android.graphics.drawable.GradientDrawable().apply { setColor(palette.todo); setSize(ui.dp(2), 0) }
            highlightColor = Palette.withAlpha(palette.todo, 0.3f)
            hint = context.getString(R.string.widget_quick_add_notes_hint)
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES or
                InputType.TYPE_TEXT_FLAG_AUTO_CORRECT
            gravity = Gravity.TOP
            minHeight = ui.dp(48)
            maxHeight = ui.dp(120)
            setPadding(0, ui.dp(6), 0, ui.dp(2))
            onBack = { actions.back() }
            // Ctrl or Meta + Enter adds; Backspace on empty notes closes them.
            setOnKeyListener { _, code, event -> notesKey(code, event) }
            addTextChangedListener(object : TextWatcher {
                override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
                override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = Unit
                override fun afterTextChanged(s: Editable?) = actions.notesChanged()
            })
        }
        notesBox.addView(notes, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
    }

    private fun notesKey(code: Int, event: KeyEvent): Boolean {
        if (event.action != KeyEvent.ACTION_DOWN) return false
        if (code == KeyEvent.KEYCODE_ENTER && (event.isCtrlPressed || event.isMetaPressed)) {
            actions.add()
            return true
        }
        if (code == KeyEvent.KEYCODE_DEL && notes.text.isEmpty()) {
            closeNotes()
            ui.showKeyboard(title.field)
            title.field.setSelection(title.field.length())
            return true
        }
        return false
    }

    fun openNotes(focus: Boolean) {
        notesBox.visibility = View.VISIBLE
        if (focus) ui.showKeyboard(notes)
    }

    fun closeNotes() {
        if (notes.hasFocus()) title.field.requestFocus()
        notesBox.visibility = View.GONE
        notes.setText("")
    }

    fun appendNotes(more: String) {
        notes.setText(if (notes.text.isEmpty()) more else "$notesText\n$more")
        openNotes(focus = false)
    }

    /** The title grows to a share of the screen above the keyboard, then scrolls. */
    fun fit(screenAboveKeyboardPx: Int) {
        val max = ui.dp(CardRules.titleMaxHeight((screenAboveKeyboardPx / ui.density).toInt()))
        if (title.field.maxHeight != max) title.field.maxHeight = max
    }

    fun render(reading: Reading?, lists: List<PickList>) {
        readingChips.render(reading)
        if (reading != null) chips.render(reading, lists)
    }

    /** The title limit's words are Rust's; they show only while the title is over it. */
    fun showLimit(words: String?) {
        limit.text = words.orEmpty()
        limit.visibility = if (words == null) View.GONE else View.VISIBLE
    }

    /** The arrow dims when there is nothing to add; the square keeps its colour. */
    fun setAddEnabled(on: Boolean) {
        add.imageAlpha = if (on) 255 else DIMMED_ARROW
    }

    /** The first row is what Enter takes, as in the app. */
    fun showSuggestions(items: List<Suggestion>, onPick: (Suggestion) -> Unit) {
        suggestionRows.removeAllViews()
        suggestionPanel.visibility = if (items.isEmpty()) View.GONE else View.VISIBLE
        items.forEachIndexed { i, s ->
            val label = when (s) {
                is Suggestion.Existing -> listOfNotNull(s.emoji?.takeIf { it.isNotEmpty() }, s.name).joinToString(" ")
                is Suggestion.New -> ui.context.getString(R.string.widget_quick_add_new_list, s.name)
            }
            val glyph = when {
                s is Suggestion.New -> ui.icon(R.drawable.qa_list_plus, palette.todo, 16)
                (s as Suggestion.Existing).emoji.isNullOrEmpty() -> ui.icon(R.drawable.qa_list, palette.muted, 16)
                else -> null
            }
            val row = ui.oneLine(ui.text(label, 14f, palette.ink)).apply {
                gravity = Gravity.CENTER_VERTICAL
                compoundDrawablePadding = ui.dp(8)
                setCompoundDrawablesRelative(glyph, null, null, null)
                setPadding(ui.dp(12), 0, ui.dp(12), 0)
                background = ui.pressable(ui.round(if (i == 0) palette.active else 0, 8), 8)
                setOnClickListener { onPick(s) }
            }
            suggestionRows.addView(row, LinearLayout.LayoutParams(MATCH_PARENT, ui.dp(40)))
        }
        // More than five scroll.
        suggestionPanel.layoutParams = suggestionPanel.layoutParams.apply { height = if (items.size > 5) ui.dp(228) else WRAP_CONTENT }
    }

    private companion object {
        /** Measured from the reference recording at 2.8 px/dp. */
        const val RADIUS_DP = 34
        const val SIDE_DP = 16
        const val HANDLE_TOP_DP = 11
        const val BOTTOM_DP = 20
        const val CHIP_DP = 32
        const val CHIP_RADIUS_DP = 8
        const val SEND_DP = 40
        const val SEND_RADIUS_DP = 11
        const val DIMMED_ARROW = 110
    }
}
