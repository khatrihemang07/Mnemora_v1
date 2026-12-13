package com.hemang.mnemora.widget.tasksheet

import android.graphics.drawable.GradientDrawable
import android.text.Editable
import android.text.InputFilter
import android.text.InputType
import android.text.TextWatcher
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.inputmethod.EditorInfo
import android.widget.EditText
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.quickadd.Ui

/**
 * The Comments composer, as the app's: a one-line pill while empty and unfocused, a tall box with a
 * send circle once focused or typed in. Enter adds a line; only Send posts. [send] gets the text
 * and the Comment being edited, and calls back once it is stored: a failed send keeps the text.
 */
class Composer(private val ui: Ui, private val send: (body: String, editing: Comment?, done: (Boolean) -> Unit) -> Unit) {
    private val palette = ui.palette
    private var editing: Comment? = null
    private var sending = false

    val input = EditText(ui.context).apply {
        background = null
        hint = context.getString(R.string.widget_sheet_add_comment)
        setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f)
        setTextColor(palette.ink)
        setHintTextColor(palette.muted)
        highlightColor = Palette.withAlpha(palette.todo, 0.3f)
        textCursorDrawable = GradientDrawable().apply { setColor(palette.todo); setSize(ui.dp(2), 0) }
        inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_MULTI_LINE or
            InputType.TYPE_TEXT_FLAG_CAP_SENTENCES or InputType.TYPE_TEXT_FLAG_AUTO_CORRECT
        imeOptions = EditorInfo.IME_FLAG_NO_EXTRACT_UI
        filters = arrayOf(limit())
        gravity = Gravity.TOP
        maxHeight = ui.dp(150)
        setPadding(ui.dp(20), ui.dp(14), ui.dp(20), ui.dp(14))
    }
    private val sendButton = ui.iconButton(R.drawable.qa_send, palette.onTodo, 44, 20, ui.context.getString(R.string.widget_sheet_send)) { post() }
        .apply { background = ui.round(palette.todo, 22) }
    private val sendRow = LinearLayout(ui.context).apply {
        gravity = Gravity.END
        setPadding(ui.dp(10), ui.dp(4), ui.dp(10), ui.dp(10))
        addView(sendButton, SheetKit.sized(ui, 44))
    }
    private val editingRow = LinearLayout(ui.context).apply {
        gravity = Gravity.CENTER_VERTICAL
        setPadding(ui.dp(4), 0, 0, ui.dp(4))
        addView(ui.text(ui.context.getString(R.string.widget_sheet_editing_comment), 14f, palette.muted), LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        addView(SheetKit.iconButton(ui, R.drawable.qa_x, palette.muted, ui.context.getString(R.string.widget_sheet_cancel_edit)) { cancelEdit() }, SheetKit.sized(ui, 36))
        visibility = View.GONE
    }
    private val box = LinearLayout(ui.context).apply {
        orientation = LinearLayout.VERTICAL
        addView(input, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        addView(sendRow, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
    }

    val view = LinearLayout(ui.context).apply {
        orientation = LinearLayout.VERTICAL
        setBackgroundColor(palette.pop)
        setPadding(ui.dp(12), ui.dp(6), ui.dp(12), ui.dp(10))
        addView(editingRow, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        addView(box, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
    }

    init {
        input.setOnFocusChangeListener { _, _ -> shape() }
        input.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = Unit
            override fun afterTextChanged(s: Editable?) = shape()
        })
        shape()
    }

    private val draft: String get() = input.text.toString()

    /** The app's limit, counted as Rust counts it. */
    private fun limit() = InputFilter { source, start, end, dest, dstart, dend ->
        SheetRules.fitComment(
            rest = dest.substring(0, dstart) + dest.substring(dend),
            replaced = dest.substring(dstart, dend),
            incoming = source.substring(start, end),
        )
    }

    /** Puts stored words in the field whole: the limit is for typing, not for what is already there. */
    private fun load(text: String) {
        val filters = input.filters
        input.filters = arrayOf()
        input.setText(text)
        input.filters = filters
        input.setSelection(input.length())
    }

    /** What is typed and not yet stored. */
    fun unsaved(): CommentDraft? = if (draft.isBlank()) null else CommentDraft(draft, editing?.id, sending)

    /** Puts an [unsaved] draft back; [comment] is the one it was rewriting. */
    fun restore(unsaved: CommentDraft, comment: Comment?) {
        editing = comment
        editingRow.visibility = if (comment == null) View.GONE else View.VISIBLE
        load(unsaved.body)
    }

    private fun shape() {
        val tall = input.hasFocus() || draft.isNotEmpty()
        val ring = if (input.hasFocus()) Palette.withAlpha(palette.accent, RING) else null
        box.background = ui.round(palette.active, if (tall) 26 else 28, ring, 2f)
        box.minimumHeight = if (tall) ui.dp(112) else 0
        sendRow.visibility = if (tall) View.VISIBLE else View.GONE
        input.minHeight = if (tall) ui.dp(56) else ui.dp(52)
        val on = SheetRules.canSend(draft) && !sending
        sendButton.isEnabled = on
        sendButton.alpha = if (on) 1f else 0.35f
    }

    private fun post() {
        val body = draft.trim()
        if (!SheetRules.canSend(body) || sending) return
        val target = editing
        // Saved as it was: nothing to write, the edit just ends.
        if (target != null && body == target.raw) return cancelEdit()
        sending = true
        shape()
        send(body, target) { stored ->
            sending = false
            if (stored) {
                editing = null
                editingRow.visibility = View.GONE
                // What was typed while it was being sent is kept.
                if (draft.trim() == body) input.setText("")
            }
            shape()
            ui.showKeyboard(input)
        }
    }

    fun startEdit(comment: Comment) {
        editing = comment
        editingRow.visibility = View.VISIBLE
        load(comment.raw)
        ui.showKeyboard(input)
    }

    private fun cancelEdit() {
        editing = null
        editingRow.visibility = View.GONE
        input.setText("")
    }

    /** The Comment being edited is gone. */
    fun dropIfGone(ids: Set<String>) {
        if (editing != null && editing?.id !in ids) cancelEdit()
    }

    private companion object {
        /** The app's `--ring`: the accent, see-through. */
        const val RING = 0.35f
    }
}
