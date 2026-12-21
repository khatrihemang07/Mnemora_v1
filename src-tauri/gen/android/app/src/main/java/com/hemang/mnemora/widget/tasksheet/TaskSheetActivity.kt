package com.hemang.mnemora.widget.tasksheet

import android.appwidget.AppWidgetManager
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import android.widget.FrameLayout
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.annotation.RequiresApi
import androidx.lifecycle.Lifecycle
import com.hemang.mnemora.R
import com.hemang.mnemora.attachments.AttachmentActions
import com.hemang.mnemora.attachments.AttachmentFiles
import com.hemang.mnemora.widget.WidgetLinks
import com.hemang.mnemora.widget.DialogWindow
import com.hemang.mnemora.widget.Look
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.WidgetConfigStore
import com.hemang.mnemora.widget.WidgetRenderer
import com.hemang.mnemora.widget.WidgetTheme
import com.hemang.mnemora.widget.quickadd.QuickAddActivity
import com.hemang.mnemora.widget.quickadd.ScreenEdges
import com.hemang.mnemora.widget.quickadd.Ui
import com.hemang.mnemora.widget.quickadd.WindowInsetsFollower
import com.hemang.mnemora.widget.quickadd.datesheet.DateSheet
import com.hemang.mnemora.widget.startQuietly
import android.widget.Toast as SystemToast

/**
 * The Task sheet over the home screen: a native copy of the app's phone Task sheet (ADR 0025),
 * opened by a tap on a row of the Todo widget, in that widget's theme. It reads and changes the
 * Task only through the bridge (`sheet`, ADR 0014); nothing here decides what a change means.
 */
@RequiresApi(31)
class TaskSheetActivity : ComponentActivity(), MainActions, MenuActions, ComposerFiles {
    private lateinit var session: SheetSession

    /** The pickers, clipboard and apps the files reach (ADR 0030); made now, as its launchers need. */
    private val attachments = AttachmentActions(this)
    private var widgetId = AppWidgetManager.INVALID_APPWIDGET_ID

    /** Built once the first read says which theme the app is in. */
    private var screen: Screen? = null
    private var data: SheetData? = null

    /** A completion or a reopen is in flight: a second tap must not undo it. */
    private var busy = false
    private var closing = false

    /** The toast whose Undo goes on over home once the sheet is gone. */
    private var undoOverHome: Toast? = null

    /** The sheet is closing to open the app on a List: its draft stays and no Undo bar follows it. */
    private var toApp = false

    /** The last Undo offered in the sheet. */
    private var offered: Toast? = null

    /** Writes not yet answered: the window stays until they are, so their Undo and errors arrive. */
    private var writing = 0

    /** The sheet has slid away. */
    private var closed = false

    private var stopped = false
    private val ticks = TickQueue()

    /** The Task whose sheet opened this one (a Sub-task's row, or the parent's crumb): Back goes there. */
    private var from: String? = null

    /** The Sub-task whose checkbox asked about its open steps; the answer completes it. */
    private var pendingChild: String? = null

    private inner class Screen(val ui: Ui, val light: Boolean) {
        val layers = SheetLayers(ui)
        val main = MainSheet(ui, this@TaskSheetActivity)
        val dialog = ChoiceDialog(layers)
        val toast = ToastBar(ui)
        val menus = MenuSheets(layers, this@TaskSheetActivity)
        val pickers = PickerSheets(layers)
        val comments = CommentsSheet(layers, this@TaskSheetActivity, ::sendComment, ::deleteComment)
        val editView = EditTaskView(
            layers,
            session,
            dialog,
            // Only this view puts the sheet's colour under the status bar: the rest is dimmed home.
            entered = { DialogWindow.darkStatusIcons(window, light) },
            left = {
                DialogWindow.darkStatusIcons(window, false)
                main.sheet.toOpeningHeight()
            },
            store = ::store,
            attachToNotes = ::attachToNotes,
        )
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        attachments.sweepLeftovers()
        val taskId = intent.getStringExtra(EXTRA_TASK_ID)
        if (taskId == null) {
            finish()
            return
        }
        widgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
        from = intent.getStringExtra(EXTRA_FROM)
        session = SheetSession(applicationContext, taskId)
        setFinishOnTouchOutside(false)
        DialogWindow.edgeToEdgeForTyping(window)
        onBackPressedDispatcher.addCallback(
            this,
            object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() {
                    if (screen?.layers?.back?.back() != true) dismiss()
                }
            },
        )
        session.send(SheetAction.Read) { apply(it) }
    }

    /** What the app changed while this was behind something else. */
    override fun onResume() {
        super.onResume()
        if (data != null && !closing) session.send(SheetAction.Read) { apply(it) }
    }

    override fun onStart() {
        super.onStart()
        stopped = false
        screen?.editView?.resume()
    }

    /** What is unsaved outlives this window: kept before a new opening of the sheet could read it. */
    override fun onPause() {
        keepDraft()
        super.onPause()
    }

    /** Hidden: no hold is renewed. */
    override fun onStop() {
        stopped = true
        screen?.editView?.pause()
        super.onStop()
    }

    override fun onDestroy() {
        screen?.editView?.letGo()
        if (::session.isInitialized) session.close()
        attachments.close()
        super.onDestroy()
    }

    // --- Drawing -------------------------------------------------------------------------------------

    private fun build(first: SheetData): Screen {
        WidgetConfigStore.rememberAppTheme(this, first.appTheme)
        val look = WidgetTheme.resolve(WidgetConfigStore.get(this, widgetId), first.appTheme, WidgetRenderer.phoneNight(this))
        val built = Screen(Ui(this, Palette.from(this, look)), look == Look.LIGHT)
        val layers = built.layers
        setContentView(layers.root)
        DialogWindow.navigationBar(window, built.ui.palette.pop, built.light)
        layers.main.addView(built.main.sheet, FrameLayout.LayoutParams(MATCH, MATCH))
        layers.toasts.addView(built.toast, ToastBar.params())
        layers.follow { edges: ScreenEdges ->
            built.main.sheet.setEdges(edges)
            built.toast.layoutParams = ToastBar.params().apply {
                setMargins(built.ui.dp(12), edges.top + built.ui.dp(8), built.ui.dp(12), 0)
            }
        }
        WindowInsetsFollower.follow(layers.root) { layers.setEdges(it) }
        layers.root.requestApplyInsets()
        // A rotation: an open menu was placed against the old screen.
        layers.root.addOnLayoutChangeListener { _, _, top, _, bottom, _, oldTop, _, oldBottom ->
            if (oldBottom > oldTop && bottom - top != oldBottom - oldTop) layers.menu.close()
        }
        return built
    }

    private fun render(next: SheetData) {
        data = next
        val first = screen == null
        val built = screen ?: build(next).also { screen = it }
        built.main.bind(next)
        built.comments.bind(next)
        if (first) {
            built.main.sheet.open(fadeFrom = ENTER_FROM) { SheetRules.openHeight(it) }
            if (stopped) built.editView.pause()
            restoreDraft(built, next)
        }
    }

    /** Until the first read has drawn the sheet, the stored draft is left as it is. */
    private fun keepDraft() {
        val shown = screen ?: return
        if (toApp) return
        val draft = if (closing) SheetDraft() else SheetDraft(shown.editView.unsaved(), shown.comments.unsaved())
        DraftStore.put(this, session.taskId, draft)
    }

    private fun restoreDraft(shown: Screen, now: SheetData) {
        val draft = SheetDrafts.restore(
            DraftStore.get(this, session.taskId),
            now.title.raw,
            now.notes.raw,
            now.comments.list.associate { it.id to it.raw },
        )
        draft.edit?.let { shown.editView.open(now, inNotes = false, restored = it) }
        draft.comment?.let { shown.comments.restore(now, it) }
    }

    /** What a reply of the bridge means for the screen. */
    private fun apply(result: SheetResult<SheetReply>) {
        if (result is SheetResult.NotFound) DraftStore.put(this, session.taskId, SheetDraft())
        if (closing) return partWith(result)
        when (result) {
            is SheetResult.Ok -> {
                val reply = result.value
                reply.sheet?.let { render(it) }
                reply.ask?.let { askSteps(it) }
                val toast = reply.toast
                val undo = toast?.undo
                if (reply.close) {
                    // Over home only a toast with an Undo stays up; one that just says what happened is said.
                    if (toast != null && undo != null) undoOverHome = toast else (toast?.message ?: reply.message)?.let { say(it) }
                    dismiss()
                } else if (toast != null) {
                    if (undo != null) offered = toast
                    screen?.toast?.show(toast.message, undo?.let { { write(SheetAction.Undo(it)) } })
                }
            }
            is SheetResult.NotFound -> {
                say(result.message)
                dismiss()
            }
            SheetResult.NotSetUp -> fail(getString(R.string.widget_not_set_up_title) + " " + getString(R.string.widget_not_set_up_line))
            SheetResult.NeedsUpdate -> fail(getString(R.string.widget_needs_update_title))
            is SheetResult.Failed -> {
                val words = result.message ?: getString(R.string.widget_sheet_failed)
                val shown = screen
                if (shown == null) fail(words) else shown.toast.show(words, null)
            }
        }
    }

    /** A reply to a closing sheet draws nothing, but its Undo and its errors still arrive. */
    private fun partWith(result: SheetResult<SheetReply>) {
        val parting = SheetRules.parting(result)
        parting.toast?.let { undoOverHome = it }
        val words = parting.words ?: getString(R.string.widget_sheet_failed).takeIf { parting.failed }
        words?.let { say(it) }
    }

    private fun say(words: String) {
        SystemToast.makeText(applicationContext, words, SystemToast.LENGTH_SHORT).show()
    }

    private fun fail(words: String) {
        say(words)
        dismiss()
    }

    private fun write(action: SheetAction, done: (SheetResult<SheetReply>) -> Unit = {}) {
        writing++
        session.send(action) {
            writing--
            apply(it)
            done(it)
            // Saved or sent while behind something: the stored draft must not offer it again.
            if (!lifecycle.currentState.isAtLeast(Lifecycle.State.RESUMED)) keepDraft()
            finishWhenAnswered()
        }
    }

    // --- The main sheet's taps -----------------------------------------------------------------------

    override fun toggle() {
        val now = data ?: return
        complete(if (now.isOpen) SheetAction.Complete(null) else SheetAction.Reopen)
    }

    private fun complete(action: SheetAction) {
        if (busy) return
        busy = true
        // Only a Sub-task's own tick can ask about steps on its behalf.
        pendingChild = (action as? SheetAction.ChildComplete)?.childId
        write(action) { busy = false }
    }

    private fun askSteps(ask: Ask) {
        // The question may be a Sub-task row's: its answer completes that Sub-task.
        val child = pendingChild
        pendingChild = null
        fun answer(tickSteps: Boolean) = if (child != null) SheetAction.ChildComplete(child, tickSteps) else SheetAction.Complete(tickSteps)
        screen?.dialog?.show(
            ask.title,
            ask.message,
            listOf(
                Choice(getString(R.string.widget_steps_cancel)) {},
                Choice(getString(R.string.widget_steps_tick_all)) { complete(answer(true)) },
                Choice(getString(R.string.widget_steps_complete), primary = true) { complete(answer(false)) },
            ),
        )
    }

    // --- Sub-tasks -----------------------------------------------------------------------------------

    /** A Sub-task's checkbox: ticks or reopens it, through the parent's sheet. */
    override fun tickSubtask(row: Subtask) {
        complete(if (row.isOpen) SheetAction.ChildComplete(row.id, null) else SheetAction.ChildReopen(row.id))
    }

    /** A Sub-task's row: its own sheet opens over this one, and Back comes back here. */
    override fun openSubtask(id: String) = openSheet(id)

    /** The parent's crumb: its sheet, or Back when it is the sheet this one was opened from. */
    override fun openParent() {
        val parent = data?.parent ?: return
        openSheet(parent.id)
    }

    private fun openSheet(id: String) {
        if (closing) return
        if (id == from) return dismiss()
        // Like leaving by Home: what is unsaved here stays for when Back returns.
        keepDraft()
        startQuietly(stacked(this, id, widgetId, session.taskId))
    }

    /** "Add sub-task": Quick add opens over the sheet set to this Task, and the sheet lists what was added once it is back. */
    override fun addSubtask() {
        val now = data ?: return
        if (closing) return
        keepDraft()
        startQuietly(QuickAddActivity.subtaskIntent(this, now.id, now.title.plain, widgetId))
    }

    /** The List name: the sheet closes and the app opens on that List (the Inbox for a loose Task). */
    override fun openList() {
        val now = data ?: return
        if (closing) return
        // Like leaving by Home: the unsaved edit or comment stays in memory for the next opening.
        keepDraft()
        toApp = true
        // No Undo bar over the app: a pending one lapses quietly.
        undoOverHome = null
        startActivity(WidgetLinks.intent(this, WidgetLinks.forList(now.list.id)))
        dismiss()
    }

    /** ⋯ ▸ Move to…: the List picker. */
    override fun moveToList() {
        session.lists { result ->
            val rows = (result as? SheetResult.Ok)?.value
            if (rows == null) {
                screen?.toast?.show(getString(R.string.widget_sheet_failed), null)
            } else if (!closing) {
                screen?.pickers?.lists(rows) { write(SheetAction.Move(it)) }
            }
        }
    }

    override fun moreMenu() {
        val now = data ?: return
        screen?.menus?.menu(now)
    }

    override fun edit(inNotes: Boolean) {
        val now = data ?: return
        screen?.editView?.open(now, inNotes)
    }

    override fun tick(line: Int, checked: Boolean) {
        val now = data ?: return
        ticks.tap(line, checked, now.notes.raw)?.let { send(it) }
    }

    private fun send(tick: TickSend) {
        write(SheetAction.TickStep(tick.line, tick.checked, tick.baseNotes, session.id)) { result ->
            val reply = (result as? SheetResult.Ok)?.value
            ticks.answered(reply?.takeUnless { it.stale }?.sheet?.notes?.raw)?.let { send(it) }
        }
    }

    override fun date() {
        val now = data ?: return
        val shown = screen ?: return
        if (!now.whenCard.enabled) return
        val layers = shown.layers
        if (layers.back.has(DATE)) return
        val sheet = DateSheet(shown.ui, layers.over, layers.menu, session, dimmed = true, exclude = session.taskId)
        val follower: (ScreenEdges) -> Unit = { sheet.setEdges(it) }
        layers.follow(follower)
        layers.back.push(LayerKind.MENU, DATE, keep = true) { if (layers.menu.isOpen) layers.menu.close() else sheet.back() }
        sheet.open(
            now.whenCard.value,
            save = { write(SheetAction.SetWhen(it)) },
            closed = {
                layers.back.remove(DATE)
                layers.drop(follower)
            },
        )
    }

    override fun priority() {
        val now = data ?: return
        if (!now.priority.enabled) return
        screen?.pickers?.priority(now.priority.options) { write(SheetAction.SetPriority(it)) }
    }

    override fun comments(focus: Boolean) {
        val now = data ?: return
        screen?.comments?.open(now, focus)
    }

    override fun dismiss() {
        if (closing) return
        closing = true
        val shown = screen
        if (shown == null) return leave()
        // Closed with an Undo still up: it goes on over home.
        if (undoOverHome == null && shown.toast.offersUndo) undoOverHome = offered
        shown.layers.menu.close()
        shown.editView.letGo()
        shown.comments.close()
        shown.ui.hideKeyboard(shown.layers.root)
        shown.main.sheet.close { leave() }
    }

    private fun leave() {
        closed = true
        // The window may wait for a write: nothing of the sheet's colour stays behind.
        if (screen != null) DialogWindow.navigationBar(window, Color.TRANSPARENT, false)
        finishWhenAnswered()
    }

    private fun finishWhenAnswered() {
        if (!closed || writing > 0 || isFinishing) return
        undoOverHome?.takeUnless { toApp }?.let { startActivity(UndoBarActivity.intent(this, session.taskId, it, widgetId)) }
        finish()
        @Suppress("DEPRECATION")
        overridePendingTransition(0, 0)
    }

    // --- The ⋯ menu ----------------------------------------------------------------------------------

    override fun edit() = edit(false)

    override fun completeOne() = complete(SheetAction.Complete(null))

    override fun skip() = write(SheetAction.Skip)

    override fun stopRepeating() = write(SheetAction.StopRepeating)

    override fun wontDo() = write(SheetAction.WontDo)

    /** A Task with Sub-tasks asks first, naming how many go with it; Undo brings them all back. */
    override fun delete() {
        val confirm = data?.menu?.deleteConfirm
        val shown = screen
        if (confirm == null || shown == null) return write(SheetAction.Delete)
        shown.dialog.show(
            confirm.title,
            confirm.message,
            listOf(
                Choice(getString(R.string.widget_sheet_cancel)) {},
                Choice(getString(R.string.widget_sheet_delete_confirm), primary = true) { write(SheetAction.Delete) },
            ),
        )
    }

    override fun copyLink() {
        val menu = data?.menu ?: return
        getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText(menu.link, menu.link))
        // From Android 13 the system confirms a copy itself.
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) screen?.toast?.show(menu.linkCopied, null)
    }

    // --- Comments and Save ---------------------------------------------------------------------------

    private fun sendComment(body: String, editing: Comment?, add: List<String>, remove: List<String>, done: (Boolean) -> Unit) {
        val action = if (editing == null) SheetAction.CommentAdd(body, add) else SheetAction.CommentEdit(editing.id, body, add, remove)
        write(action) { done(it is SheetResult.Ok) }
    }

    // --- Files (ADR 0030) ----------------------------------------------------------------------------

    private fun stored(file: AttachedFile) = AttachmentFiles.Stored(file.sha256, file.name, file.mime)

    override fun fileLimit(): Long = data?.fileLimitBytes ?: 0L

    private fun said(words: String?) {
        if (words != null) screen?.toast?.show(words, null)
    }

    /** The paperclip: Photos · Camera · File, then that picker. */
    override fun chooseFiles(done: (List<AttachmentFiles.Picked>) -> Unit) {
        val shown = screen ?: return
        shown.ui.hideKeyboard(shown.layers.root)
        shown.layers.fitted { content, close ->
            fun row(icon: Int, words: Int, kind: AttachmentFiles.PickKind) = SheetKit.menuRow(shown.ui, icon, getString(words)) {
                close()
                attachments.pick(kind, fileLimit(), done)
            }
            content.addView(row(R.drawable.qa_image, R.string.widget_sheet_photos, AttachmentFiles.PickKind.PHOTOS))
            content.addView(row(R.drawable.qa_camera, R.string.widget_sheet_camera, AttachmentFiles.PickKind.CAMERA))
            content.addView(row(R.drawable.qa_file, R.string.widget_sheet_file, AttachmentFiles.PickKind.ANY))
        }
    }

    /** The notes' paperclip: each picked file is stored, then all attach at once; a refusal is said. */
    private fun attachToNotes() {
        chooseFiles { picked ->
            val staged = ArrayList<String>()
            var waiting = 0
            var asked = false
            fun finish() {
                if (asked && waiting == 0 && staged.isNotEmpty()) write(SheetAction.NotesFiles(staged))
            }
            picked.forEach { file ->
                if (file.tooBig) return@forEach said(overLimitWords(this, fileLimit()))
                if (file.path.isEmpty()) return@forEach said(getString(R.string.widget_sheet_file_failed))
                waiting++
                importFile(file.path) { result ->
                    waiting--
                    when (result) {
                        is SheetResult.Ok -> staged.add(result.value.staged)
                        is SheetResult.Failed -> said(result.message ?: getString(R.string.widget_sheet_file_failed))
                        else -> said(getString(R.string.widget_sheet_file_failed))
                    }
                    finish()
                }
            }
            asked = true
            finish()
        }
    }

    override fun importFile(path: String, done: (SheetResult<Imported>) -> Unit) = session.importFile(path, done)

    /** A tap: the file opens in the system's app; one still on its way says when it arrives. */
    override fun openFile(file: AttachedFile) {
        if (!file.filePresent || file.path == null) return said(file.arrives)
        said(attachments.open(stored(file)))
    }

    /** A long-press: Copy · Share · Save to… · Remove (only Remove for a file not on this phone yet). */
    override fun fileMenu(file: AttachedFile, owner: FileOwner) {
        val shown = screen ?: return
        shown.ui.hideKeyboard(shown.layers.root)
        val here = file.filePresent && file.path != null
        shown.layers.fitted { content, close ->
            fun row(icon: Int, words: Int, danger: Boolean = false, act: () -> Unit) {
                val palette = shown.ui.palette
                val ink = if (danger) palette.danger else palette.ink
                content.addView(SheetKit.menuRow(shown.ui, icon, getString(words), ink, if (danger) palette.danger else palette.muted) {
                    close()
                    act()
                })
            }
            if (here) {
                row(R.drawable.qa_copy, R.string.widget_sheet_copy_file) {
                    said(attachments.copy(stored(file)))
                    // From Android 13 the system confirms a copy itself.
                    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) said(getString(R.string.widget_sheet_copied))
                }
                row(R.drawable.qa_share, R.string.widget_sheet_share_file) { said(attachments.share(stored(file))) }
                row(R.drawable.qa_download, R.string.widget_sheet_save_file) {
                    attachments.save(stored(file)) { error -> if (error != AttachmentActions.CANCELLED) said(error) }
                }
            }
            row(R.drawable.qa_trash, R.string.widget_sheet_remove_file, danger = true) {
                write(SheetAction.FileRemove(owner, file.id, file.name))
            }
        }
    }

    private fun deleteComment(comment: Comment) = write(SheetAction.CommentDelete(comment.id))

    private fun store(fields: EditFields, done: (Boolean) -> Unit) = write(SheetAction.Save(fields, session.id)) { done(it is SheetResult.Ok) }

    companion object {
        private const val EXTRA_TASK_ID = "task_id"
        private const val EXTRA_FROM = "from"
        private const val DATE = "date"
        private const val MATCH = android.view.ViewGroup.LayoutParams.MATCH_PARENT

        /** The share of its height the sheet starts at, fading in, as the reference recordings. */
        private const val ENTER_FROM = 0.7f

        /**
         * The sheet of [taskId] over the sheet of [from] (a Sub-task over its parent, or back): it joins
         * the task of the sheet that opens it, so Back returns there.
         */
        fun stacked(context: Context, taskId: String, widgetId: Int, from: String): Intent =
            Intent(context, TaskSheetActivity::class.java)
                // A different data URI makes this intent unequal to the task's root intent (extras do not
                // count), so Android pushes a new sheet on that task instead of just bringing it to front.
                .setData(android.net.Uri.parse("mnemora-sheet://task/$taskId"))
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                .putExtra(EXTRA_TASK_ID, taskId)
                .putExtra(EXTRA_FROM, from)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId)

        /** The sheet of [taskId], in the theme of the widget [widgetId]. A fresh task each time. */
        fun intent(context: Context, taskId: String, widgetId: Int): Intent =
            Intent(context, TaskSheetActivity::class.java)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK)
                .putExtra(EXTRA_TASK_ID, taskId)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId)
    }
}
