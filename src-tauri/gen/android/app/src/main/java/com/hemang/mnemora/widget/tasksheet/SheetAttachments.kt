package com.hemang.mnemora.widget.tasksheet

import android.os.Build
import androidx.activity.ComponentActivity
import com.hemang.mnemora.R
import com.hemang.mnemora.attachments.AttachmentActions
import com.hemang.mnemora.attachments.AttachmentFiles
import com.hemang.mnemora.widget.quickadd.Ui

/**
 * The Task sheet's files (ADR 0030): the paperclip menu and pickers, the notes' paperclip, a tap
 * that opens a file and the long-press menu. The sheet gives it what it draws on and how to send a
 * change; nothing here decides what a change means.
 *
 * Made with the activity, because the pickers' launchers must be registered before it starts.
 */
internal class SheetAttachments(
    private val activity: ComponentActivity,
    /** What the sheet draws on, or none before the first read. */
    private val surface: () -> Surface?,
    /** The most a file may weigh, in bytes: Rust's limit, from the sheet's snapshot. */
    private val limit: () -> Long,
    /** Brings a picked file into the store (its cache copy is deleted after). */
    private val importer: (path: String, done: (SheetResult<Imported>) -> Unit) -> Unit,
    /** Sends a change through the bridge. */
    private val write: (SheetAction) -> Unit,
) {
    /** The parts of the screen the menus use. */
    class Surface(val ui: Ui, val layers: SheetLayers, val toast: ToastBar)

    /** The pickers, clipboard and apps the files reach. */
    private val actions = AttachmentActions(activity)

    fun sweepLeftovers() = actions.sweepLeftovers()

    fun close() = actions.close()

    fun fileLimit(): Long = limit()

    private fun stored(file: AttachedFile) = AttachmentFiles.Stored(file.sha256, file.name, file.mime)

    private fun said(words: String?) {
        if (words != null) surface()?.toast?.show(words, null)
    }

    /** The paperclip: Photos · Camera · File, then that picker. */
    fun chooseFiles(done: (List<AttachmentFiles.Picked>) -> Unit) {
        val shown = surface() ?: return
        shown.ui.hideKeyboard(shown.layers.root)
        shown.layers.fitted { content, close ->
            fun row(icon: Int, words: Int, kind: AttachmentFiles.PickKind) = SheetKit.menuRow(shown.ui, icon, activity.getString(words)) {
                close()
                actions.pick(kind, fileLimit(), done)
            }
            content.addView(row(R.drawable.qa_image, R.string.widget_sheet_photos, AttachmentFiles.PickKind.PHOTOS))
            content.addView(row(R.drawable.qa_camera, R.string.widget_sheet_camera, AttachmentFiles.PickKind.CAMERA))
            content.addView(row(R.drawable.qa_file, R.string.widget_sheet_file, AttachmentFiles.PickKind.ANY))
        }
    }

    /** The notes' paperclip: each picked file is stored, then all attach at once; a refusal is said. */
    fun attachToNotes() {
        chooseFiles { picked ->
            val staged = ArrayList<String>()
            var waiting = 0
            var asked = false
            fun finish() {
                if (asked && waiting == 0 && staged.isNotEmpty()) write(SheetAction.NotesFiles(staged))
            }
            picked.forEach { file ->
                if (file.tooBig) return@forEach said(overLimitWords(activity, fileLimit()))
                if (file.path.isEmpty()) return@forEach said(activity.getString(R.string.widget_sheet_file_failed))
                waiting++
                importer(file.path) { result ->
                    waiting--
                    when (result) {
                        is SheetResult.Ok -> staged.add(result.value.staged)
                        is SheetResult.Failed -> said(result.message ?: activity.getString(R.string.widget_sheet_file_failed))
                        else -> said(activity.getString(R.string.widget_sheet_file_failed))
                    }
                    finish()
                }
            }
            asked = true
            finish()
        }
    }

    /** A tap: the file opens in the system's app; one still on its way says when it arrives. */
    fun openFile(file: AttachedFile) {
        if (!file.filePresent || file.path == null) return said(file.arrives)
        said(actions.open(stored(file)))
    }

    /** A long-press: Copy · Share · Save to… · Remove (only Remove for a file not on this phone yet). */
    fun fileMenu(file: AttachedFile, owner: FileOwner) {
        val shown = surface() ?: return
        shown.ui.hideKeyboard(shown.layers.root)
        val here = file.filePresent && file.path != null
        shown.layers.fitted { content, close ->
            fun row(icon: Int, words: Int, danger: Boolean = false, act: () -> Unit) {
                val palette = shown.ui.palette
                val ink = if (danger) palette.danger else palette.ink
                content.addView(SheetKit.menuRow(shown.ui, icon, activity.getString(words), ink, if (danger) palette.danger else palette.muted) {
                    close()
                    act()
                })
            }
            if (here) {
                row(R.drawable.qa_copy, R.string.widget_sheet_copy_file) {
                    said(actions.copy(stored(file)))
                    // From Android 13 the system confirms a copy itself.
                    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) said(activity.getString(R.string.widget_sheet_copied))
                }
                row(R.drawable.qa_share, R.string.widget_sheet_share_file) { said(actions.share(stored(file))) }
                row(R.drawable.qa_download, R.string.widget_sheet_save_file) {
                    actions.save(stored(file)) { error -> if (error != AttachmentActions.CANCELLED) said(error) }
                }
            }
            row(R.drawable.qa_trash, R.string.widget_sheet_remove_file, danger = true) {
                write(SheetAction.FileRemove(owner, file.id, file.name))
            }
        }
    }
}
