package com.hemang.mnemora.widget.tasksheet

import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.inputmethod.EditorInfo
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.quickadd.CaptureEditText
import com.hemang.mnemora.widget.quickadd.CardRules
import com.hemang.mnemora.widget.quickadd.CaptureRules
import com.hemang.mnemora.widget.quickadd.CaptureWords
import com.hemang.mnemora.widget.quickadd.ReadingChips
import com.hemang.mnemora.widget.quickadd.ScreenEdges
import com.hemang.mnemora.widget.quickadd.Suggestion
import com.hemang.mnemora.widget.quickadd.TextSpan
import com.hemang.mnemora.widget.quickadd.TitleInput
import com.hemang.mnemora.widget.quickadd.WordRef

/**
 * The app's full-screen Edit task view: ← and Save, the title (words read as in Quick add) and the
 * Notes filling the rest above the keyboard. Both save together; leaving with changes asks. While
 * it is open, changes to these parts from other devices wait (the app's editing holds).
 */
class EditTaskView(
    private val layers: SheetLayers,
    private val session: SheetSession,
    private val dialog: ChoiceDialog,
    /** The view now covers the screen. */
    private val entered: () -> Unit,
    /** The view has gone: the sheet under it is at part height again. */
    private val left: () -> Unit,
    /** Stores the fields; `done(true)` once stored. */
    private val store: (EditFields, done: (Boolean) -> Unit) -> Unit,
) {
    private val ui = layers.ui
    private val palette = ui.palette

    /** One opening: its views and draft; [restored] is one left unsaved earlier. */
    private inner class Opening(data: SheetData, val restored: EditFields?) {
        val draft = EditDraft(
            session,
            restored?.baseTitle ?: data.title.raw,
            restored?.baseNotes ?: data.notes.raw,
            { title.text },
            { notes.text.toString() },
        ).apply { restored?.let { words = CaptureWords(it.ignored, it.prefer) } }
        val title: TitleInput = TitleInput(ui, draft, ui.context.getString(R.string.widget_quick_add_task_name))
        val notes = CaptureEditText(ui.context)
        val limit = ui.text("", 12f, palette.danger).apply { visibility = View.GONE }
        val chips = ReadingChips(
            ui,
            onKeep = { draft.words = CaptureRules.ignoreWord(draft.words, it.key); draft.read() },
            onUse = { draft.words = CaptureRules.preferWord(draft.words, WordRef(it.kind, it.key)); draft.read() },
            onReadAgain = { draft.streak = null; draft.words = CaptureRules.recogniseAgain(draft.words, it.key); draft.read() },
        )
        val suggestionRows = LinearLayout(ui.context).apply { orientation = LinearLayout.VERTICAL }
        val suggestions = ScrollView(ui.context).apply {
            background = SheetKit.cardFace(ui)
            clipToOutline = true
            isFocusable = false
            visibility = View.GONE
            addView(suggestionRows)
        }
        val save = ui.text(ui.context.getString(R.string.widget_date_save), 16f, palette.todo, bold = true).apply {
            gravity = Gravity.CENTER
            minHeight = ui.dp(48)
            setPadding(ui.dp(16), 0, ui.dp(16), 0)
            background = ui.pressable(ui.round(0, 24), 24)
        }
        val view = LinearLayout(ui.context).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(palette.pop)
            isClickable = true
        }
        var saving = false
        val follower: (ScreenEdges) -> Unit = { edges ->
            view.setPadding(0, edges.top, 0, edges.bottom)
            val above = ui.context.resources.displayMetrics.heightPixels - edges.top - edges.bottom
            title.field.maxHeight = ui.dp(CardRules.titleMaxHeight((above / ui.density).toInt()) + 48)
        }
        val holds = HoldRenewal(
            hold = session::hold,
            release = session::release,
            later = { run ->
                val next = Runnable { run() }
                view.postDelayed(next, HOLD_RENEW_MS)
                val cancel = { view.removeCallbacks(next); Unit }
                cancel
            },
            visible = visible,
        )
    }

    private var opening: Opening? = null

    /** The window shows: a hidden one renews no hold. */
    private var visible = true

    val isOpen: Boolean get() = opening != null

    fun pause() {
        visible = false
        opening?.holds?.pause()
    }

    fun resume() {
        visible = true
        opening?.holds?.resume()
    }

    /** What is typed and not yet saved. */
    fun unsaved(): EditFields? = opening?.draft?.fields()?.takeIf { SheetRules.dirty(it.title, it.notes, it.baseTitle, it.baseNotes) }

    fun open(data: SheetData, inNotes: Boolean, restored: EditFields? = null) {
        if (opening != null) return
        val o = Opening(data, restored)
        opening = o
        build(o, data)
        layers.edit.addView(o.view, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        layers.follow(o.follower)
        entered()
        layers.back.push(LayerKind.EDIT, this, keep = true) { back() }
        o.view.alpha = 0f
        o.view.translationY = ui.dp(24).toFloat()
        o.view.animate().alpha(1f).translationY(0f).setDuration(MOVE_MS)
        o.holds.start()
        o.draft.read()
        session.captureContext {
            o.draft.context = it
            if (opening === o) showSuggestions(o)
        }
        val field = if (inNotes) o.notes else o.title.field
        if (inNotes) o.notes.setSelection(o.notes.length()) else o.title.field.setSelection(o.title.field.length())
        field.post { ui.showKeyboard(field) }
    }

    private fun build(o: Opening, data: SheetData) {
        val bar = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(ui.dp(4), 0, ui.dp(8), 0)
        }
        val left = SheetKit.iconButton(ui, R.drawable.qa_arrow_left, palette.ink, ui.context.getString(R.string.widget_sheet_back)) { leave() }
        bar.addView(left, SheetKit.sized(ui, 48))
        bar.addView(
            ui.text(ui.context.getString(R.string.widget_sheet_edit_task), 17f, palette.ink, bold = true),
            LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { marginStart = ui.dp(8) },
        )
        bar.addView(o.save, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
        o.view.addView(bar, LinearLayout.LayoutParams(MATCH_PARENT, ui.dp(56)))
        o.view.addView(SheetKit.hairline(ui))

        val box = DiamondView(ui).apply {
            bind(data.checkbox, data.title.plain)
            alpha = 0.5f
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        val words = LinearLayout(ui.context).apply { orientation = LinearLayout.VERTICAL }
        o.title.field.apply {
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 20f)
            setTextColor(if (data.isOpen) palette.ink else palette.muted)
            imeOptions = EditorInfo.IME_ACTION_DONE or EditorInfo.IME_FLAG_NO_EXTRACT_UI
        }
        words.addView(o.title.field, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        words.addView(o.limit, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        words.addView(o.chips.view, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        val titleCard = SheetKit.card(ui).apply {
            setPadding(ui.dp(6), ui.dp(8), ui.dp(16), ui.dp(12))
            addView(box, SheetKit.sized(ui, 44))
            addView(words, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { topMargin = ui.dp(5); marginStart = ui.dp(4) })
        }
        o.view.addView(titleCard, SheetKit.cardParams(ui, top = 8))
        o.view.addView(o.suggestions, SheetKit.cardParams(ui))

        o.notes.apply {
            background = null
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f)
            typeface = Typeface.SERIF
            setTextColor(palette.ink)
            setHintTextColor(palette.faint)
            textCursorDrawable = GradientDrawable().apply { setColor(palette.todo); setSize(ui.dp(2), 0) }
            highlightColor = Palette.withAlpha(palette.todo, 0.3f)
            hint = context.getString(R.string.widget_quick_add_notes)
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES or
                InputType.TYPE_TEXT_FLAG_AUTO_CORRECT
            imeOptions = EditorInfo.IME_FLAG_NO_EXTRACT_UI
            gravity = Gravity.TOP
            setPadding(ui.dp(16), 0, 0, 0)
            setText(o.restored?.notes ?: data.notes.raw)
        }
        val notesCard = SheetKit.card(ui).apply {
            setPadding(ui.dp(16), ui.dp(14), ui.dp(16), ui.dp(12))
            addView(SheetKit.icon(ui, R.drawable.qa_note, palette.muted), SheetKit.sized(ui, 20))
            addView(o.notes, LinearLayout.LayoutParams(0, MATCH_PARENT, 1f))
            setOnClickListener { ui.showKeyboard(o.notes) }
        }
        o.view.addView(
            notesCard,
            LinearLayout.LayoutParams(MATCH_PARENT, 0, 1f).apply { setMargins(ui.dp(8), ui.dp(2), ui.dp(8), ui.dp(8)) },
        )
        wire(o)
    }

    private fun wire(o: Opening) {
        o.title.field.setText(o.restored?.title ?: o.draft.baseTitle)
        o.title.onChanged = {
            o.draft.read()
            offer(o)
            showSuggestions(o)
        }
        o.title.onSubmit = { save() }
        o.title.onShiftEnter = { ui.showKeyboard(o.notes) }
        o.title.onPastedNotes = { more -> o.notes.setText(if (o.notes.text.isEmpty()) more else "${o.notes.text}\n$more") }
        o.title.onMarksChanged = { draw(o) }
        o.title.onCaret = { showSuggestions(o) }
        o.title.field.onBack = { dismissSuggestions(o) }
        o.draft.onReading = { draw(o) }
        o.notes.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = Unit
            override fun afterTextChanged(s: Editable?) = offer(o)
        })
        o.save.setOnClickListener { save() }
        offer(o)
    }

    private fun draw(o: Opening) {
        if (opening !== o) return
        val reading = o.draft.reading
        o.title.field.setMarks(reading?.spans.orEmpty().map { TextSpan(it.start, it.end) }, o.draft.readingFor)
        o.chips.render(reading)
        offer(o)
    }

    /** The limit's words are Rust's; they and Save follow the title as it is now. */
    private fun offer(o: Opening) {
        val title = o.title.text
        val limit = o.draft.reading?.titleLimit?.takeIf { CardRules.overLimit(title) }
        o.limit.text = limit.orEmpty()
        o.limit.visibility = if (limit == null) View.GONE else View.VISIBLE
        val on = !o.saving && SheetRules.savable(title, o.notes.text.toString(), o.draft.baseTitle, o.draft.baseNotes, limit)
        o.save.isEnabled = on
        o.save.setTextColor(if (on) palette.todo else palette.faint)
    }

    private fun showSuggestions(o: Opening) {
        val items = o.title.suggestions()
        o.suggestionRows.removeAllViews()
        o.suggestions.visibility = if (items.isEmpty()) View.GONE else View.VISIBLE
        items.forEach { suggestion ->
            val emoji = (suggestion as? Suggestion.Existing)?.emoji?.takeIf { it.isNotEmpty() }
            val label = when (suggestion) {
                is Suggestion.Existing -> listOfNotNull(emoji, suggestion.name).joinToString(" ")
                is Suggestion.New -> ui.context.getString(R.string.widget_quick_add_new_list, suggestion.name)
            }
            val icon = when {
                suggestion is Suggestion.New -> R.drawable.qa_list_plus
                emoji == null -> R.drawable.qa_list
                else -> null
            }
            val row = SheetKit.menuRow(ui, icon, label) { o.title.accept(suggestion) }
            row.minimumHeight = ui.dp(ROW)
            o.suggestionRows.addView(row, LinearLayout.LayoutParams(MATCH_PARENT, ui.dp(ROW)))
        }
        // More than five scroll.
        o.suggestions.layoutParams = o.suggestions.layoutParams?.apply {
            height = if (items.size > SHOWN) ui.dp(ROW * SHOWN + ROW / 2) else WRAP_CONTENT
        }
    }

    private fun dismissSuggestions(o: Opening): Boolean {
        if (o.title.suggestions().isEmpty()) return false
        o.title.dismissSuggestions()
        return true
    }

    private fun save() {
        val o = opening ?: return
        // While suggestions show, Enter takes the first one.
        o.title.suggestions().firstOrNull()?.let { return o.title.accept(it) }
        if (!o.save.isEnabled) return
        o.saving = true
        offer(o)
        store(o.draft.fields()) { stored ->
            o.saving = false
            if (opening !== o) return@store
            if (stored) close() else offer(o)
        }
    }

    private fun back() {
        val o = opening ?: return
        if (!dismissSuggestions(o)) leave()
    }

    /** ← and Back: leaves, asking first when something changed. */
    private fun leave() {
        val o = opening ?: return
        if (!SheetRules.dirty(o.title.text, o.notes.text.toString(), o.draft.baseTitle, o.draft.baseNotes)) return close()
        ui.hideKeyboard(o.view)
        fun text(id: Int) = ui.context.getString(id)
        dialog.show(
            text(R.string.widget_sheet_save_title),
            text(R.string.widget_sheet_save_line),
            listOf(
                Choice(text(R.string.widget_sheet_keep_editing)) {},
                Choice(text(R.string.widget_quick_add_discard)) { close() },
                Choice(text(R.string.widget_date_save), primary = true, enabled = o.save.isEnabled) { save() },
            ),
        )
    }

    /** The view is done with its parts: what waited from other devices is merged. */
    fun letGo() {
        opening?.holds?.letGo()
    }

    private fun close() {
        val o = opening ?: return
        letGo()
        opening = null
        layers.back.remove(this)
        layers.drop(o.follower)
        left()
        ui.hideKeyboard(o.view)
        o.view.animate().alpha(0f).translationY(ui.dp(24).toFloat()).setDuration(MOVE_MS)
            .withEndAction { layers.edit.removeView(o.view) }
    }

    private companion object {
        const val MOVE_MS = 200L
        const val HOLD_RENEW_MS = 30_000L
        const val SHOWN = 5
        const val ROW = 44
    }
}
