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
import com.hemang.mnemora.attachments.AttachmentFiles
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.quickadd.Ui

/** What the composer asks of the sheet for files (ADR 0030): the menu and pickers, and the store. */
interface ComposerFiles : FileActions {
    /** The Photos · Camera · File menu, then that picker; [done] gets what was chosen. */
    fun chooseFiles(done: (List<AttachmentFiles.Picked>) -> Unit)

    /** The most a file may weigh, in bytes: Rust's limit, from the sheet's snapshot. */
    fun fileLimit(): Long

    /** Brings a picked file into the store (its cache copy is deleted after). */
    fun importFile(path: String, done: (SheetResult<Imported>) -> Unit)
}

/**
 * The Comments composer, as the app's: a one-line pill while empty and unfocused, a tall box with a
 * send circle once focused or typed in. Enter adds a line; only Send posts. A paperclip (Photos ·
 * Camera · File) adds files as chips above the send row; a Comment may be files alone. Editing a
 * Comment shows its files with a ✕ each: taking one off waits for Send, like the app. [send] gets
 * the text, the Comment being edited, the staged files to add and the file ids to remove, and calls
 * back once it is stored: a failed send keeps the text and the files.
 */
class Composer(
    private val ui: Ui,
    private val host: ComposerFiles,
    private val send: (body: String, editing: Comment?, add: List<String>, remove: List<String>, done: (Boolean) -> Unit) -> Unit,
) {
    private val palette = ui.palette
    private var editing: Comment? = null
    private var sending = false
    private val pending = PendingFiles()

    /** Ids of the editing Comment's files the person has taken off (nothing is removed until Send). */
    private val removed = LinkedHashSet<String>()
    private val chips = PendingChips(ui) { key ->
        pending.remove(key)
        drawFiles()
    }
    private val kept = FileStrip(ui, host)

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
    private fun clip() = SheetKit.iconButton(ui, R.drawable.qa_paperclip, palette.muted, ui.context.getString(R.string.widget_sheet_attach)) { attach() }

    /** The paperclip inside the pill, and the one beside Send once the box is tall. */
    private val clipSmall = clip()
    private val clipTall = clip()
    private val sendRow = LinearLayout(ui.context).apply {
        gravity = Gravity.CENTER_VERTICAL
        setPadding(ui.dp(10), ui.dp(4), ui.dp(10), ui.dp(10))
        addView(clipTall, SheetKit.sized(ui, 44))
        addView(View(ui.context), LinearLayout.LayoutParams(0, 1, 1f))
        addView(sendButton, SheetKit.sized(ui, 44))
    }
    private val inputRow = LinearLayout(ui.context).apply {
        gravity = Gravity.CENTER_VERTICAL
        addView(input, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        addView(clipSmall, SheetKit.sized(ui, 44, end = 4))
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
        addView(kept.view, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { setMargins(ui.dp(16), ui.dp(12), ui.dp(12), 0) })
        addView(chips.view, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        addView(inputRow, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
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

    /** What is typed and not yet stored (files waiting are not kept: they are already in the store). */
    fun unsaved(): CommentDraft? = if (draft.isBlank()) null else CommentDraft(draft, editing?.id, sending)

    /** Puts an [unsaved] draft back; [comment] is the one it was rewriting. */
    fun restore(unsaved: CommentDraft, comment: Comment?) {
        editing = comment
        editingRow.visibility = if (comment == null) View.GONE else View.VISIBLE
        load(unsaved.body)
        drawFiles()
    }

    private fun shape() {
        val tall = input.hasFocus() || draft.isNotEmpty() || pending.items.isNotEmpty() || editing != null
        val ring = if (input.hasFocus()) Palette.withAlpha(palette.accent, RING) else null
        box.background = ui.round(palette.active, if (tall) 26 else 28, ring, 2f)
        box.minimumHeight = if (tall) ui.dp(112) else 0
        sendRow.visibility = if (tall) View.VISIBLE else View.GONE
        clipSmall.visibility = if (tall) View.GONE else View.VISIBLE
        input.minHeight = if (tall) ui.dp(56) else ui.dp(52)
        val on = canSendComment(draft, pending, editing != null) && !sending
        sendButton.isEnabled = on
        sendButton.alpha = if (on) 1f else 0.35f
    }

    private fun post() {
        val body = draft.trim()
        if (!canSendComment(body, pending, editing != null) || sending) return
        val target = editing
        val add = pending.ready
        val off = removed.toList()
        // Saved as it was: nothing to write, the edit just ends.
        if (target != null && body == target.raw && add.isEmpty() && off.isEmpty()) return cancelEdit()
        sending = true
        shape()
        send(body, target, add, off) { stored ->
            sending = false
            if (stored) {
                editing = null
                editingRow.visibility = View.GONE
                pending.clear()
                removed.clear()
                drawFiles()
                // What was typed while it was being sent is kept.
                if (draft.trim() == body) input.setText("")
            }
            shape()
            ui.showKeyboard(input)
        }
    }

    /** The paperclip: the menu, then the picker, then each file is brought into the store. */
    private fun attach() {
        host.chooseFiles { picked ->
            picked.forEach { file ->
                val key = pending.add(file.name, if (file.tooBig) overLimitWords(ui.context, host.fileLimit()) else null)
                if (file.tooBig) return@forEach
                if (file.path.isEmpty()) {
                    pending.failed(key, ui.context.getString(R.string.widget_sheet_file_failed))
                    return@forEach
                }
                host.importFile(file.path) { result -> imported(key, result) }
            }
            drawFiles()
        }
    }

    private fun imported(key: Int, result: SheetResult<Imported>) {
        when (result) {
            is SheetResult.Ok -> {
                val sha = org.json.JSONObject(result.value.staged).optString("sha256")
                pending.stored(key, result.value.staged, sha, result.value.sizeText, result.value.thumbPath)
            }
            is SheetResult.Failed -> pending.failed(key, result.message ?: ui.context.getString(R.string.widget_sheet_file_failed))
            else -> pending.failed(key, ui.context.getString(R.string.widget_sheet_file_failed))
        }
        drawFiles()
    }

    /** Redraws the chips and the editing Comment's files, and what Send may do. */
    private fun drawFiles() {
        chips.bind(pending.items)
        val comment = editing
        if (comment == null) {
            kept.bind(emptyList(), FileOwner.OnComment(""))
        } else {
            kept.bind(comment.files, FileOwner.OnComment(comment.id), removed) { file ->
                removed.add(file.id)
                drawFiles()
            }
        }
        shape()
    }

    fun startEdit(comment: Comment) {
        editing = comment
        pending.clear()
        removed.clear()
        editingRow.visibility = View.VISIBLE
        load(comment.raw)
        drawFiles()
        ui.showKeyboard(input)
    }

    private fun cancelEdit() {
        editing = null
        pending.clear()
        removed.clear()
        editingRow.visibility = View.GONE
        input.setText("")
        drawFiles()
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
