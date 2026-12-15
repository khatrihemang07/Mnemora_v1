package com.hemang.mnemora.widget.quickadd

import android.annotation.SuppressLint
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.text.Editable
import android.text.InputFilter
import android.text.InputType
import android.text.TextWatcher
import android.util.TypedValue
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.ViewConfiguration
import android.view.inputmethod.EditorInfo
import com.hemang.mnemora.widget.Palette

/**
 * The title field and the keyboard side of the app's Capture box: the paste split, a tap on a
 * highlighted word (it dismisses it) and the `#` suggestions at the caret. ⌫ is the field's own.
 */
class TitleInput(private val ui: Ui, private val session: TitleSource, hint: String) {
    var onChanged: () -> Unit = {}
    var onSubmit: () -> Unit = {}
    var onShiftEnter: () -> Unit = {}

    /** The rest of a multi-line paste. */
    var onPastedNotes: (String) -> Unit = {}

    /** The `#` suggestions may have changed. */
    var onCaret: () -> Unit = {}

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
        setHighlight(ui.palette.captureMark, ui.palette.onCaptureMark)
        textCursorDrawable = GradientDrawable().apply { setColor(ui.palette.todo); setSize(maxOf(1, ui.dp(1.5f)), 0) }
        // A title is never more than one paragraph (Enter adds), but it wraps.
        inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_SENTENCES or InputType.TYPE_TEXT_FLAG_AUTO_CORRECT
        setHorizontallyScrolling(false)
        maxLines = Int.MAX_VALUE
        isVerticalScrollBarEnabled = false
        imeOptions = EditorInfo.IME_ACTION_SEND or EditorInfo.IME_FLAG_NO_EXTRACT_UI
    }

    init {
        field.filters = arrayOf(pasteFilter())
        field.onCaretMoved = { onCaret() }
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
        dismissedHashAt = dismissedHashAt?.takeIf { hashAtCaret()?.start == it }
        onChanged()
    }

    /** Enter adds, Shift+Enter opens the notes. Anything else is the field's. */
    private fun key(code: Int, event: KeyEvent): Boolean {
        if (code != KeyEvent.KEYCODE_ENTER && code != KeyEvent.KEYCODE_NUMPAD_ENTER) return false
        if (event.action == KeyEvent.ACTION_DOWN && event.repeatCount == 0) {
            if (event.isShiftPressed) onShiftEnter() else onSubmit()
        }
        return true
    }

    /** A tap on a highlighted word dismisses it; the caret stays where it was. */
    @SuppressLint("ClickableViewAccessibility")
    private fun listenForWordTaps() {
        val slop = ViewConfiguration.get(ui.context).scaledTouchSlop
        var downX = 0f
        var downY = 0f
        var caret = 0 to 0
        field.setOnTouchListener { _, event ->
            if (event.actionMasked == MotionEvent.ACTION_DOWN) {
                downX = event.x
                downY = event.y
                caret = field.selectionStart to field.selectionEnd
            } else if (event.actionMasked == MotionEvent.ACTION_UP &&
                event.eventTime - event.downTime < ViewConfiguration.getLongPressTimeout() &&
                Math.abs(event.x - downX) < slop && Math.abs(event.y - downY) < slop
            ) {
                tapped(event.x, event.y, caret)
            }
            // The field still takes the tap: it places the caret and brings the keyboard back.
            false
        }
    }

    private fun tapped(x: Float, y: Float, caret: Pair<Int, Int>) {
        val reading = session.reading ?: return
        if (text != session.readingFor) return
        val offset = field.offsetUnder(x, y) ?: return
        val words = CardRules.tapWord(session.words, reading, offset) ?: return
        session.words = words
        // The field places the caret under the finger once this touch is through: put it back.
        // Only while the text is still what it was at the tap: a key typed since is never pulled back.
        val atTap = text
        field.post {
            if (field.text.toString() != atTap) return@post
            val n = field.text.length
            field.setSelection(minOf(caret.first, n), minOf(caret.second, n))
        }
        session.read()
    }

    // --- Pasting ------------------------------------------------------------------------------------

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
