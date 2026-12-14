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
import com.hemang.mnemora.widget.WidgetLinks
import com.hemang.mnemora.widget.DialogWindow
import com.hemang.mnemora.widget.Look
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.WidgetConfigStore
import com.hemang.mnemora.widget.WidgetRenderer
import com.hemang.mnemora.widget.WidgetTheme
import com.hemang.mnemora.widget.quickadd.ScreenEdges
import com.hemang.mnemora.widget.quickadd.Ui
import com.hemang.mnemora.widget.quickadd.WindowInsetsFollower
import com.hemang.mnemora.widget.quickadd.datesheet.DateSheet
import android.widget.Toast as SystemToast

/**
 * The Task sheet over the home screen: a native copy of the app's phone Task sheet (ADR 0025),
 * opened by a tap on a row of the Todo widget, in that widget's theme. It reads and changes the
 * Task only through the bridge (`sheet`, ADR 0014); nothing here decides what a change means.
 */
@RequiresApi(31)
class TaskSheetActivity : ComponentActivity(), MainActions, MenuActions {
    private lateinit var session: SheetSession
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

    private inner class Screen(val ui: Ui, val light: Boolean) {
        val layers = SheetLayers(ui)
        val main = MainSheet(ui, this@TaskSheetActivity)
        val dialog = ChoiceDialog(layers)
        val toast = ToastBar(ui)
        val menus = MenuSheets(layers, this@TaskSheetActivity)
        val pickers = PickerSheets(layers)
        val comments = CommentsSheet(layers, ::sendComment, ::deleteComment)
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
        )
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val taskId = intent.getStringExtra(EXTRA_TASK_ID)
        if (taskId == null) {
            finish()
            return
        }
        widgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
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
                if (reply.close) {
                    if (toast != null) undoOverHome = toast else reply.message?.let { say(it) }
                    dismiss()
                } else if (toast != null) {
                    offered = toast
                    screen?.toast?.show(toast.message) { write(SheetAction.Undo(toast.undo)) }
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
        write(action) { busy = false }
    }

    private fun askSteps(ask: Ask) {
        screen?.dialog?.show(
            ask.title,
            ask.message,
            listOf(
                Choice(getString(R.string.widget_steps_cancel)) {},
                Choice(getString(R.string.widget_steps_tick_all)) { complete(SheetAction.Complete(true)) },
                Choice(getString(R.string.widget_steps_complete), primary = true) { complete(SheetAction.Complete(false)) },
            ),
        )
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

    override fun delete() = write(SheetAction.Delete)

    override fun copyLink() {
        val menu = data?.menu ?: return
        getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText(menu.link, menu.link))
        // From Android 13 the system confirms a copy itself.
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) screen?.toast?.show(menu.linkCopied, null)
    }

    // --- Comments and Save ---------------------------------------------------------------------------

    private fun sendComment(body: String, editing: Comment?, done: (Boolean) -> Unit) {
        val action = if (editing == null) SheetAction.CommentAdd(body) else SheetAction.CommentEdit(editing.id, body)
        write(action) { done(it is SheetResult.Ok) }
    }

    private fun deleteComment(comment: Comment) = write(SheetAction.CommentDelete(comment.id))

    private fun store(fields: EditFields, done: (Boolean) -> Unit) = write(SheetAction.Save(fields, session.id)) { done(it is SheetResult.Ok) }

    companion object {
        private const val EXTRA_TASK_ID = "task_id"
        private const val DATE = "date"
        private const val MATCH = android.view.ViewGroup.LayoutParams.MATCH_PARENT

        /** The share of its height the sheet starts at, fading in, as the reference recordings. */
        private const val ENTER_FROM = 0.7f

        /** The sheet of [taskId], in the theme of the widget [widgetId]. A fresh task each time. */
        fun intent(context: Context, taskId: String, widgetId: Int): Intent =
            Intent(context, TaskSheetActivity::class.java)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK)
                .putExtra(EXTRA_TASK_ID, taskId)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId)
    }
}
