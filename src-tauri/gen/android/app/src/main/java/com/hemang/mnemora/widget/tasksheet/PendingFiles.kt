package com.hemang.mnemora.widget.tasksheet

/** One file on its way to a Comment: a chip with its name and size, a thumbnail once it is stored. */
data class PendingFile(
    val key: Int,
    val name: String,
    /** `1.4 MB`: Rust's words, once the file is stored; empty until then. */
    val sizeText: String,
    val state: State,
    /** The staged file as JSON, sent back with the Comment, once [State.READY]. */
    val staged: String? = null,
    val thumbPath: String? = null,
    val error: String? = null,
    /** The file's hash once stored: a file already listed is not added twice. */
    val sha: String? = null,
) {
    enum class State { IMPORTING, READY, ERROR }
}

/**
 * The files waiting to be sent with a Comment, as the app's `PendingFiles`: each is imported into
 * the store at once and shows as a chip; a file over the limit or that cannot be read stays as a
 * chip with its reason until ✕. Pure, so the rules run without a screen.
 */
class PendingFiles {
    private var last = 0
    var items: List<PendingFile> = emptyList()
        private set

    /** The staged files to send. Failed and still-importing ones are not in it. */
    val ready: List<String> get() = items.filter { it.state == PendingFile.State.READY }.mapNotNull { it.staged }

    /** Something is still being read: Send waits. */
    val busy: Boolean get() = items.any { it.state == PendingFile.State.IMPORTING }

    /** A file will be sent (importing or ready): text becomes optional. */
    val hasFiles: Boolean get() = items.any { it.state != PendingFile.State.ERROR }

    /**
     * Adds a chip for a picked file. [overLimit] is the reason (Rust's limit, in words) when the pick
     * was over it: the chip is then an error and the file is never sent. Returns its key.
     */
    fun add(name: String, overLimit: String? = null): Int {
        val key = ++last
        items = items + PendingFile(
            key,
            name,
            "",
            if (overLimit != null) PendingFile.State.ERROR else PendingFile.State.IMPORTING,
            error = overLimit,
        )
        return key
    }

    /** The import finished. A file already listed (same hash) is dropped: returns false then. */
    fun stored(key: Int, staged: String, sha: String, sizeText: String, thumbPath: String?): Boolean {
        if (items.any { it.key != key && it.sha == sha }) {
            remove(key)
            return false
        }
        change(key) {
            it.copy(state = PendingFile.State.READY, staged = staged, sha = sha, sizeText = sizeText, thumbPath = thumbPath)
        }
        return true
    }

    fun failed(key: Int, reason: String) {
        change(key) { it.copy(state = PendingFile.State.ERROR, error = reason) }
    }

    fun remove(key: Int) {
        items = items.filterNot { it.key == key }
    }

    fun clear() {
        items = emptyList()
    }

    private fun change(key: Int, edit: (PendingFile) -> PendingFile) {
        items = items.map { if (it.key == key) edit(it) else it }
    }
}

/** `Over 25 MB: not sent`, from the [limit] Rust's snapshot gave (in whole MB, as Rust words it). */
fun overLimitWords(context: android.content.Context, limit: Long): String =
    context.getString(com.hemang.mnemora.R.string.widget_sheet_file_over_limit, limit / (1024 * 1024))

/** Whether Send is offered: words or a stored file (or an edit, which Rust judges), nothing still being read. */
fun canSendComment(draft: String, files: PendingFiles, editing: Boolean): Boolean {
    if (files.busy) return false
    val text = draft.isNotBlank()
    return if (text) SheetRules.canSend(draft) else files.hasFiles || editing
}
