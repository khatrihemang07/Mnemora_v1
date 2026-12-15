package com.hemang.mnemora.widget.quickadd

import android.annotation.SuppressLint
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.text.Editable
import android.text.InputFilter
import android.text.InputType
import android.text.Selection
import android.text.TextWatcher
import android.util.TypedValue
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.ViewConfiguration
import android.view.inputmethod.EditorInfo
import com.hemang.mnemora.widget.Palette

/**
 * The title field and the keyboard side of the app's Capture box: the paste split, ⌫ right after a
 * word, a tap on a word, and the `#` suggestions at the caret.
 */
class TitleInput(private val ui: Ui, private val session: TitleSource, hint: String) {
    var onChanged: () -> Unit = {}
    var onSubmit: () -> Unit = {}
    var onShiftEnter: () -> Unit = {}

    /** The rest of a multi-line paste. */
    var onPastedNotes: (String) -> Unit = {}

    /** Words were marked or unmarked by ⌫: the chips follow at once. */
    var onMarksChanged: () -> Unit = {}

    /** The `#` suggestions may have changed. */
    var onCaret: () -> Unit = {}

    /** Where the caret was left by the run's last deletion; a different caret ends the run. */
    private var streakCaret = 0

    /** A deletion is passing through the field: its caret move is not the user's. */
    private var deleting = false
    private var dismissedHashAt: Int? = null

    @SuppressLint("ClickableViewAccessibility")
    val field = CaptureEditText(ui.context).apply {
        background = null
        setPadding(0, 0, 0, 0)
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 22f)
        setLineHeight(ui.dp(26))
        typeface = Typeface.SERIF
        setTextColor(ui.palette.ink)
        setHintTextColor(ui.palette.faint)
        this.hint = hint
        highlightColor = Palette.withAlpha(ui.palette.todo, 0.3f)
        setHighlight(Palette.withAlpha(ui.palette.todo, 0.24f))
        textCursorDrawable = GradientDrawable().apply { setColor(ui.palette.todo); setSize(maxOf(1, ui.dp(1.5f)), 0) }
        // A title is never more than one paragraph (Enter adds), but it wraps.
        inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES or InputType.TYPE_TEXT_FLAG_AUTO_CORRECT
        setHorizontallyScrolling(false)
        maxLines = Int.MAX_VALUE
        isVerticalScrollBarEnabled = false
        imeOptions = EditorInfo.IME_ACTION_SEND or EditorInfo.IME_FLAG_NO_EXTRACT_UI
    }

    init {
        field.filters = arrayOf(pasteFilter(), backspaceFilter())
        field.onCaretMoved = { caretMoved() }
        field.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = Unit
            override fun afterTextChanged(s: Editable?) = textChanged()
        })
        field.setOnEditorActionListener { _, _, _ -> onSubmit(); true }
        field.setOnKeyListener { _, code, event -> key(code, event) }
        listenForWordTaps()
    }

    val text: String get() = this.field.text.toString()

    private fun textChanged() {
        // A deletion keeps the run of ⌫ going; anything else is typing, which ends it.
        if (deleting) {
            deleting = false
            streakCaret = field.selectionStart
        } else {
            session.streak = null
        }
        dismissedHashAt = dismissedHashAt?.takeIf { hashAtCaret()?.start == it }
        onChanged()
    }

    /** The caret moved: out of the place the run's last ⌫ left it, the run ends. */
    private fun caretMoved() {
        if (session.streak != null && !deleting && (field.selectionStart != streakCaret || field.selectionEnd != streakCaret)) {
            session.streak = null
        }
        onCaret()
    }

    /** Enter adds, Shift+Enter opens the notes. Anything else is the field's. */
    private fun key(code: Int, event: KeyEvent): Boolean {
        if (code != KeyEvent.KEYCODE_ENTER && code != KeyEvent.KEYCODE_NUMPAD_ENTER) return false
        if (event.action == KeyEvent.ACTION_DOWN && event.repeatCount == 0) {
            if (event.isShiftPressed) onShiftEnter() else onSubmit()
        }
        return true
    }

    /** A tap on a highlighted word keeps it as text; on a plain one that was read, reads it. */
    @SuppressLint("ClickableViewAccessibility")
    private fun listenForWordTaps() {
        val slop = ViewConfiguration.get(ui.context).scaledTouchSlop
        var downX = 0f
        var downY = 0f
        field.setOnTouchListener { _, event ->
            if (event.actionMasked == MotionEvent.ACTION_DOWN) {
                downX = event.x
                downY = event.y
            } else if (event.actionMasked == MotionEvent.ACTION_UP &&
                event.eventTime - event.downTime < ViewConfiguration.getLongPressTimeout() &&
                Math.abs(event.x - downX) < slop && Math.abs(event.y - downY) < slop
            ) {
                tapped(event.x, event.y)
            }
            // The field still takes the tap: it places the caret and brings the keyboard back.
            false
        }
    }

    private fun tapped(x: Float, y: Float) {
        val reading = session.reading ?: return
        if (text != session.readingFor) return
        val offset = field.offsetUnder(x, y) ?: return
        val words = CardRules.tapWord(session.words, reading, offset) ?: return
        session.words = words
        session.streak = null
        session.read()
    }

    // --- Pasting and ⌫ ------------------------------------------------------------------------------

    /**
     * A multi-line paste is one Task: the first line is the title, the rest the notes. Runs for the
     * menu's Paste and for a keyboard's clipboard strip alike, because it is a filter on the text.
     */
    private fun pasteFilter() = InputFilter { source, start, end, _, _, _ ->
        val inserted = source.subSequence(start, end).toString()
        if (inserted.none { it == '\n' || it == '\r' }) return@InputFilter null
        val parts = CaptureRules.pasteParts(inserted) ?: return@InputFilter inserted.replace(Regex("[\r\n]+"), " ")
        if (parts.notes.isNotEmpty()) field.post { onPastedNotes(parts.notes) }
        parts.title
    }

    /**
     * ⌫ right after typing, with the caret after a recognised word, keeps the word as text instead
     * of deleting a letter. Every further ⌫ in a row deletes, and the shrinking word stays plain.
     */
    private fun backspaceFilter() = InputFilter { source, start, end, dest, dstart, dend ->
        val inserted = source.subSequence(start, end)
        val before = dest.toString()
        val caret = Selection.getSelectionStart(dest)
        val collapsed = caret == Selection.getSelectionEnd(dest)
        val pureDelete = inserted.isEmpty() && dend > dstart
        // A composing keyboard (Gboard) deletes by swapping the word it composes for a shorter one.
        val shrinks = !pureDelete && inserted.isNotEmpty() && collapsed &&
            CaptureRules.isBackspaceEdit(before, caret, before.substring(0, dstart) + inserted + before.substring(dend))
        if (!pureDelete && !shrinks) return@InputFilter null
        deleting = true
        val now = session.reading
        val atCaret = shrinks || (dend - dstart == 1 && collapsed && caret == dend)
        val fresh = now != null && before == session.readingFor && atCaret
        val spans = if (fresh) now!!.spans.map { StreakSpan(it.kind, it.key, it.start, it.end) } else emptyList()
        val caretFrom = if (atCaret) caret else dstart
        val caretTo = if (atCaret) caret else dend
        val r = CaptureRules.pressBackspace(BackspaceState(session.words, session.streak), before, caretFrom, caretTo, spans)
        session.streak = r.state.streak
        if (r.deletes) return@InputFilter null
        session.words = r.state.words
        // At once, so a second ⌫ before Rust answers deletes as usual.
        val kept = r.state.streak?.word!!
        val word = now!!.spans.first { it.kind == kept.kind && it.start == kept.start }
        session.reading = now.copy(spans = now.spans - word, ignored = now.ignored + word)
        field.post {
            streakCaret = minOf(caretTo, field.text.length)
            field.setSelection(streakCaret)
            onMarksChanged()
        }
        // Nothing is deleted: the field keeps the text it had in the replaced stretch.
        dest.subSequence(dstart, dend)
    }

    // --- #List suggestions --------------------------------------------------------------------------

    private fun hashAtCaret(): HashQuery? = CaptureRules.hashQuery(text, field.selectionStart)

    fun suggestions(): List<Suggestion> {
        val context = session.context ?: return emptyList()
        if (!context.parseDates) return emptyList()
        val hash = hashAtCaret() ?: return emptyList()
        if (hash.start == dismissedHashAt) return emptyList()
        return CaptureRules.listSuggestions(hash.query, context.lists.map { SuggestList(it.id, it.name, it.emoji) })
    }

    fun accept(suggestion: Suggestion) {
        val hash = hashAtCaret() ?: return
        val (next, caret) = CaptureRules.applySuggestion(text, hash, suggestion)
        field.setText(next)
        field.setSelection(minOf(caret, field.text.length))
    }

    /** Back with suggestions showing hides them. */
    fun dismissSuggestions() {
        dismissedHashAt = hashAtCaret()?.start
        onCaret()
    }
}
