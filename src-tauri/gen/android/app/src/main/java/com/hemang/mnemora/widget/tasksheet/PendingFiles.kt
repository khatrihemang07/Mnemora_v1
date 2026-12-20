package com.hemang.mnemora.widget.tasksheet

/** One file on its way to a Comment: a chip with its name and size, a thumbnail once it is stored. */
data class PendingFile(
    val key: Int,
    val name: String,
    /** `1.4 MB`: Rust's words once stored, else a first guess from the pick. */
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
 * the store at once and shows as a chip; a file over 25 MB or that cannot be read stays as a chip
 * with its reason until ✕. Pure, so the rules run without a screen.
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

    /** Adds a chip for a picked file; null from [size] means it is not known. Returns its key. */
    fun add(name: String, size: Long?): Int {
        val key = ++last
        val over = size != null && size > MAX_BYTES
        items = items + PendingFile(
            key,
            name,
            if (size == null || over) "" else sizeText(size),
            if (over) PendingFile.State.ERROR else PendingFile.State.IMPORTING,
            error = if (over) OVER_LIMIT else null,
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

    companion object {
        const val MAX_BYTES = 25L * 1024 * 1024
        const val OVER_LIMIT = "Over 25 MB: not sent"

        /** A first guess at a size's words before Rust has stored the file; Rust's replace it. */
        fun sizeText(bytes: Long): String = when {
            bytes < 1000 -> "$bytes B"
            bytes < 1_000_000 -> "${trim(bytes / 1000.0)} KB"
            else -> "${trim(bytes / 1_000_000.0)} MB"
        }

        private fun trim(value: Double): String =
            if (value >= 100 || value == Math.floor(value)) "%.0f".format(java.util.Locale.US, value) else "%.1f".format(java.util.Locale.US, value)
    }
}

/** Whether Send is offered: words or a stored file (or an edit, which Rust judges), nothing still being read. */
fun canSendComment(draft: String, files: PendingFiles, editing: Boolean): Boolean {
    if (files.busy) return false
    val text = draft.isNotBlank()
    return if (text) SheetRules.canSend(draft) else files.hasFiles || editing
}
