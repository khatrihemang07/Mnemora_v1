package com.hemang.mnemora.widget.quickadd

import android.appwidget.AppWidgetManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.os.Bundle
import android.animation.ValueAnimator
import android.view.ActionMode
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.annotation.RequiresApi
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.DialogMotion
import com.hemang.mnemora.widget.DialogWindow
import com.hemang.mnemora.widget.Look
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.WidgetConfig
import com.hemang.mnemora.widget.WidgetConfigStore
import com.hemang.mnemora.widget.WidgetRenderer
import com.hemang.mnemora.widget.WidgetTheme
import com.hemang.mnemora.widget.quickadd.datesheet.DateSheet
import com.hemang.mnemora.widget.startQuietly
import com.hemang.mnemora.widget.tasksheet.TaskSheetActivity

/**
 * Quick add over the home screen: a native copy of the app's phone Quick add card (ADR 0016),
 * opened by the widget's +, in the tapped widget's theme, or by the "Add task" shortcut, on the
 * Inbox in the default settings' theme. It docks above the keyboard, stays open
 * after adding, and has the app's Date sheet. It never has rules of its own: the words are read,
 * the sheet is worked out and the Task added by the bridge (the app's Rust rules).
 */
@RequiresApi(31)
class QuickAddActivity : ComponentActivity(), CardView.Actions {
    private lateinit var ui: Ui
    private lateinit var session: QuickAddSession
    private lateinit var title: TitleInput
    private lateinit var card: CardView
    private lateinit var menu: PhoneMenu
    private lateinit var menus: CardMenus
    private lateinit var dialog: DiscardDialog
    private lateinit var dateSheet: DateSheet
    private lateinit var scrim: View
    private lateinit var root: FrameLayout

    private var edges = ScreenEdges(0, 0, false)
    private val dock = CardDock(shown = 0)
    private val barState = AddedBarState()
    private lateinit var bar: ActionBarView

    /** The card's translationY from the keyboard ([dock]), and the lift the bar's room adds, in px. */
    private var shift = 0f
    private var lift = 0f
    private var liftAnim: ValueAnimator? = null
    private val dropRunnable = Runnable { drop() }

    /** Typing that is the card's own (it clears after an add) is not a keystroke. */
    private var clearing = false
    private var busy = false
    private var widgetId = AppWidgetManager.INVALID_APPWIDGET_ID
    private var closing = false
    private var light = false
    private var keyboardShown = false

    /** The Task this card adds Sub-tasks to, if opened from the Task sheet: no List chip, and no jump to the added Task. */
    private var parentId: String? = null

    /** The text toolbar that is up, if any. */
    private var textMode: ActionMode? = null

    /** The Date sheet is up, or waiting for the reading it opens on. */
    private var dating = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // No system fade of its own: the launcher grows the window from the widget, dim and card together.
        @Suppress("DEPRECATION")
        overridePendingTransition(0, 0)
        widgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
        val config = WidgetConfigStore.get(this, widgetId)
        parentId = intent.getStringExtra(EXTRA_PARENT_ID)
        val asked = if (intent.action == ACTION_ADD_TASK || parentId != null) INBOX else intent.getStringExtra(EXTRA_VIEW)
        val view = asked?.takeIf { WidgetConfig.isView(it) } ?: config.view
        val look = WidgetTheme.resolve(config, WidgetConfigStore.appTheme(this), WidgetRenderer.phoneNight(this))
        ui = Ui(this, Palette.from(this, look))
        light = look == Look.LIGHT
        setFinishOnTouchOutside(false)
        DialogWindow.edgeToEdgeForTyping(window)
        session = QuickAddSession(applicationContext, view, parentId) { title.text }
        build()
        if (intent.action == ACTION_ADD_TASK) restoreDraft()
        onBackPressedDispatcher.addCallback(
            this,
            object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() = goBack()
            },
        )
        title.field.requestFocus()
        loadContext()
        session.read()
    }

    /** The shortcut was tapped while a card is still around: a draft is kept, an empty card starts over. */
    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        if (intent.action != ACTION_ADD_TASK || closing) return
        val fresh = session.view == INBOX && session.hand == QuickHand()
        if (!fresh && !busy && !CardRules.hasDraft(title.text, card.notesText)) {
            setIntent(intent)
            recreate()
        } else if (!dialog.isOpen && !dateSheet.isOpen) {
            ui.showKeyboard(currentFocus ?: title.field)
        }
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        // The keyboard comes up with the card, not after a tap. Once: put away, it stays away.
        if (hasFocus && !keyboardShown) {
            keyboardShown = true
            ui.showKeyboard(title.field)
        }
    }

    override fun onActionModeStarted(mode: ActionMode) {
        super.onActionModeStarted(mode)
        textMode = mode
    }

    override fun onActionModeFinished(mode: ActionMode) {
        super.onActionModeFinished(mode)
        if (textMode === mode) textMode = null
    }

    /**
     * Home destroys the shortcut's card (a task kept out of Recents is trimmed), so its draft is held
     * here for the next tap. Closing it on purpose (Discard, an empty card) holds nothing.
     */
    override fun onStop() {
        super.onStop()
        if (intent.action != ACTION_ADD_TASK) return
        val draft = !closing && CardRules.hasDraft(title.text, card.notesText)
        kept = if (draft) KeptDraft(title.text, card.notesText, session.words, session.hand) else null
    }

    private fun restoreDraft() {
        val draft = kept ?: return
        kept = null
        session.words = draft.words
        session.hand = draft.hand
        title.field.setText(draft.title)
        title.field.setSelection(title.field.text.length)
        if (draft.notes.isNotEmpty()) card.appendNotes(draft.notes)
    }

    override fun onDestroy() {
        root.removeCallbacks(dropRunnable)
        session.close()
        super.onDestroy()
    }

    // --- Building ------------------------------------------------------------------------------------

    private fun build() {
        root = FrameLayout(this)
        scrim = View(this).apply {
            // 50%, as in the reference; the light theme keeps its own dim.
            setBackgroundColor(if (light) ui.palette.scrim else Palette.withAlpha(Color.BLACK, DialogMotion.DIM))
            setOnClickListener { requestClose() }
        }
        val name = intent.getStringExtra(EXTRA_PARENT_TITLE)?.let { getString(R.string.widget_quick_add_subtask_of, it) }
        title = TitleInput(ui, session, name ?: getString(R.string.widget_quick_add_task_name))
        card = CardView(ui, title, this)
        if (parentId != null) card.chips.hideList()
        bar = ActionBarView(ui)
        val sheetLayer = FrameLayout(this)
        val menuLayer = FrameLayout(this)
        val dialogLayer = FrameLayout(this)
        menu = PhoneMenu(ui, menuLayer) { edges }
        menus = CardMenus(ui, menu, card)
        dialog = DiscardDialog(ui, dialogLayer)
        dateSheet = DateSheet(ui, sheetLayer, menu, session)

        root.addView(scrim, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        root.addView(
            card.column,
            FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.BOTTOM).apply { setMargins(ui.dp(8), 0, ui.dp(8), ui.dp(8)) },
        )
        root.addView(
            bar,
            FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.BOTTOM).apply { setMargins(ui.dp(8), 0, ui.dp(8), ui.dp(8)) },
        )
        root.addView(sheetLayer, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        root.addView(menuLayer, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        root.addView(dialogLayer, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        setContentView(root)

        WindowInsetsFollower.follow(
            root,
            object : EdgesListener {
                override fun onTarget(edges: ScreenEdges, sliding: Boolean) = layOutAt(edges, sliding)
                override fun onFrame(edges: ScreenEdges) = ride(edges)
                override fun onEnd(edges: ScreenEdges) = settle(edges)
            },
        )
        // A rotation: the insets arrive before the new height does.
        root.addOnLayoutChangeListener { _, _, top, _, bottom, _, oldTop, _, oldBottom ->
            if (oldBottom > oldTop && bottom - top != oldBottom - oldTop) {
                menu.close()
                root.post { fitCard() }
            }
        }
        wire()
        // The shortcut and the legacy broadcast are not grown by the launcher: a short dim fade stands in.
        if (intent.action == ACTION_ADD_TASK || intent.getBooleanExtra(EXTRA_FADE, false)) {
            scrim.alpha = 0f
            scrim.animate().alpha(1f).setDuration(SCRIM_FADE_MS)
        }
    }

    private fun wire() {
        title.onChanged = {
            if (!clearing && barState.typed() == BarStep.LEAVE) leaveBar()
            menu.close()
            session.read()
            refresh()
        }
        title.onSubmit = { add() }
        title.onShiftEnter = { card.openNotes(focus = true) }
        title.onPastedNotes = { card.appendNotes(it) }
        title.onCaret = { card.showSuggestions(title.suggestions()) { title.accept(it) } }
        title.field.onBack = { back() }
        session.onReading = { draw() }
    }

    /**
     * The card is laid out once, at where the keyboard ends up; [ride] then moves it with
     * translationY, which relayouts nothing, so it keeps to the keyboard frame for frame.
     */
    private fun layOutAt(target: ScreenEdges, sliding: Boolean) {
        val column = card.column.layoutParams as FrameLayout.LayoutParams
        val margin = target.bottom + ui.dp(8)
        if (column.bottomMargin != margin) {
            column.bottomMargin = margin
            card.column.layoutParams = column
            bar.layoutParams = (bar.layoutParams as FrameLayout.LayoutParams).apply { bottomMargin = margin }
        }
        place(dock.target(target.bottom, sliding))
        if (!sliding) edges = target
        // Sized once for the smaller room of where it is and where it goes, so a tall draft never
        // grows under the status bar as the keyboard hides, and nothing refits per frame.
        fitCard(if (sliding) ScreenEdges(target.top, maxOf(target.bottom, edges.bottom), target.keyboardUp) else target)
        dateSheet.setEdges(if (sliding) edges else target)
    }

    private fun ride(frame: ScreenEdges) {
        edges = frame
        place(dock.frame(frame.bottom))
        dateSheet.setEdges(frame)
    }

    private fun settle(end: ScreenEdges) {
        edges = end
        place(dock.end())
        fitCard(end)
        dateSheet.setEdges(end)
    }

    private fun fitCard(at: ScreenEdges = edges) {
        val height = root.height.takeIf { it > 0 } ?: resources.displayMetrics.heightPixels
        card.fit(height - at.bottom)
    }

    /** The card is drawn where the keyboard puts it, plus the room for the bar; the bar goes with the keyboard alone. */
    private fun place(keyboardShift: Float) {
        shift = keyboardShift
        card.column.translationY = shift + lift
        bar.translationY = shift
    }

    // --- The Added bar -------------------------------------------------------------------------------

    /** Lifts the card to make room for the bar, which fades and scales in. */
    private fun showBar(words: String, taskId: String?) {
        if (closing) return
        bar.setText(words, taskId?.let { id -> { show(id) } })
        root.removeCallbacks(dropRunnable)
        bar.appear()
        moveLift(1f, BarMotion.LIFT_MS)
    }

    /** The first keystroke: the bar fades, then the card drops back a beat later. */
    private fun leaveBar() {
        if (closing) return
        bar.leave()
        root.removeCallbacks(dropRunnable)
        root.postDelayed(dropRunnable, BarMotion.DROP_AFTER_KEY_MS)
    }

    private fun drop() {
        moveLift(0f, BarMotion.DROP_MS) { barState.dropped() }
    }

    /** Animates the lift to [to] (0 down, 1 up) from where it is. */
    private fun moveLift(to: Float, ms: Long, then: () -> Unit = {}) {
        liftAnim?.cancel()
        val from = progress()
        liftAnim = ValueAnimator.ofFloat(from, to).apply {
            duration = ms
            interpolator = Ui.fastOutSlowIn()
            addUpdateListener {
                lift = BarMotion.lift(it.animatedValue as Float, ui.density)
                place(shift)
            }
            addListener(object : android.animation.AnimatorListenerAdapter() {
                private var cancelled = false
                override fun onAnimationCancel(animation: android.animation.Animator) {
                    cancelled = true
                }

                override fun onAnimationEnd(animation: android.animation.Animator) {
                    if (!cancelled) then()
                }
            })
            start()
        }
    }

    private fun progress(): Float = (lift / BarMotion.lift(1f, ui.density)).coerceIn(0f, 1f)

    /** Nothing left to animate: the card closed or hid. */
    private fun stopBar() {
        root.removeCallbacks(dropRunnable)
        liftAnim?.cancel()
        barState.closed()
        bar.vanish()
        lift = 0f
        place(shift)
    }

    /** Opens the Task sheet on the Task just added, in place of the card. */
    private fun show(taskId: String) {
        ui.hideKeyboard(title.field)
        startQuietly(TaskSheetActivity.intent(this, taskId, widgetId))
        finish()
    }

    // --- Drawing -------------------------------------------------------------------------------------

    /** The reading arrived. */
    private fun draw() {
        val reading = session.reading
        val fresh = title.text == session.readingFor
        title.field.setMarks(reading?.spans.orEmpty().map { TextSpan(it.start, it.end) }, session.readingFor)
        card.render(reading, session.context?.lists.orEmpty())
        if (fresh) refresh()
    }

    private fun refresh() {
        val text = title.text
        card.setAddEnabled(CardRules.canAdd(text, busy))
        card.showLimit(session.reading?.titleLimit?.takeIf { CardRules.overLimit(text) })
        card.showSuggestions(title.suggestions()) { title.accept(it) }
    }

    private fun loadContext() {
        session.loadContext { reply ->
            if (reply is QuickResult.Ok) {
                draw()
            } else {
                // Not set up, needs an update, or broken: nothing to add to. Say so and close.
                toast(failureText(reply))
                finish()
            }
        }
    }

    private fun failureText(reply: QuickResult<*>): String = when (reply) {
        QuickResult.NotSetUp -> getString(R.string.widget_not_set_up_title) + " " + getString(R.string.widget_not_set_up_line)
        QuickResult.NeedsUpdate -> getString(R.string.widget_needs_update_title)
        is QuickResult.Failed -> reply.message ?: getString(R.string.widget_quick_add_failed)
        is QuickResult.Ok -> getString(R.string.widget_quick_add_failed)
    }

    private fun toast(message: String) {
        Toast.makeText(applicationContext, message, Toast.LENGTH_SHORT).show()
    }

    // --- The card's actions --------------------------------------------------------------------------

    override fun swipedDown() = requestClose()

    override fun plus(anchor: View) = menus.plus(anchor, onNotes = { card.openNotes(focus = true) }, onDate = ::date)

    override fun list(anchor: View) {
        val reading = session.reading ?: return
        menus.list(anchor, session.context?.lists.orEmpty(), reading.fields.listId, reading.listIsNew) { id ->
            session.hand = session.hand.copy(listTouched = true, listId = id)
            session.decided("list")
            session.read()
        }
    }

    override fun priority(anchor: View) {
        val reading = session.reading ?: return
        menus.priority(anchor, reading.fields.priority) { p ->
            session.hand = session.hand.copy(priority = p)
            session.decided("prio")
            session.read()
        }
    }

    override fun date() {
        if (dating) return
        dating = true
        session.whenRead {
            val value = session.reading?.fields?.pick
            if (value == null) {
                dating = false
                return@whenRead
            }
            menu.close()
            ui.hideKeyboard(title.field)
            stopBar()
            card.column.animate().alpha(0f).setDuration(MOVE_MS).withEndAction { card.column.visibility = View.INVISIBLE }
            DialogWindow.navigationBar(window, ui.palette.pop, light)
            dateSheet.open(
                value,
                save = { picked ->
                    session.hand = session.hand.copy(picked = picked)
                    session.decided("date", "time", "repeat")
                    session.read()
                },
                closed = {
                    dating = false
                    DialogWindow.navigationBar(window, Color.TRANSPARENT, false)
                    card.column.animate().cancel()
                    card.column.visibility = View.VISIBLE
                    card.column.animate().alpha(1f).setDuration(MOVE_MS)
                    ui.showKeyboard(title.field)
                },
            )
        }
    }

    override fun notesChanged() {
        if (!clearing && barState.typed() == BarStep.LEAVE) leaveBar()
    }

    override fun add() {
        // While suggestions show, Enter takes the first one and never adds the Task.
        title.suggestions().firstOrNull()?.let { return title.accept(it) }
        val typed = title.text
        if (!CardRules.canAdd(typed, busy)) return
        busy = true
        refresh()
        session.add(typed, card.notesText) { reply ->
            busy = false
            if (reply is QuickResult.Ok) added(typed, reply.value) else failed(reply)
        }
    }

    /** The card clears and lifts for the Added bar; the keyboard stays up. */
    private fun added(typed: String, added: Added) {
        if (closing) return
        session.reset()
        clearing = true
        card.closeNotes()
        card.chips.rewind()
        // What was typed while it was being added is kept.
        if (title.text == typed) title.field.setText("") else session.read()
        clearing = false
        refresh()
        val words = getString(R.string.widget_quick_add_added, added.place)
        // Adding Sub-tasks: the card stays for the next one, and the bar does not jump to the added Task.
        val opens = added.taskId.takeIf { parentId == null }
        when (barState.added()) {
            BarStep.SHOW -> showBar(words, opens)
            BarStep.UPDATE_TEXT -> bar.setText(words, opens?.let { id -> { show(id) } })
            else -> Unit
        }
    }

    /** Nothing was added: say why and keep what was typed. */
    private fun failed(reply: QuickResult<*>) {
        refresh()
        toast(failureText(reply))
        if (reply !is QuickResult.Failed) finish()
    }

    // --- Leaving -------------------------------------------------------------------------------------

    /** Back with the keyboard up is the keyboard's, unless a menu, question or suggestions show. */
    override fun back(): Boolean {
        if (!dialog.isOpen && !menu.isOpen && !suggesting()) return false
        goBack()
        return true
    }

    private fun suggesting() = !dateSheet.isOpen && title.suggestions().isNotEmpty()

    private fun goBack() {
        when {
            dialog.isOpen -> dialog.cancel()
            menu.isOpen -> menu.close()
            dateSheet.isOpen -> dateSheet.back()
            suggesting() -> title.dismissSuggestions()
            else -> requestClose()
        }
    }

    /** Closes an empty card; one with a draft asks first. */
    private fun requestClose() {
        if (closing || dialog.isOpen) return
        menu.close()
        if (!CardRules.hasDraft(title.text, card.notesText)) return close()
        val keyboardWasUp = edges.keyboardUp
        val focused = currentFocus ?: title.field
        ui.hideKeyboard(focused)
        // The text toolbar and its handles would float over the question.
        textMode?.finish()
        focused.clearFocus()
        dialog.show(
            cancelled = {
                focused.requestFocus()
                if (keyboardWasUp) ui.showKeyboard(focused)
            },
            discard = { close() },
        )
    }

    private fun close() {
        if (closing) return
        closing = true
        barState.shut()
        ui.hideKeyboard(title.field)
        root.removeCallbacks(dropRunnable)
        liftAnim?.cancel()
        bar.fadeAway(MOVE_MS)
        scrim.animate().alpha(0f).setDuration(MOVE_MS)
        card.column.animate().alpha(0f).setDuration(MOVE_MS).withEndAction {
            finish()
            @Suppress("DEPRECATION")
            overridePendingTransition(0, 0)
        }
    }

    private class KeptDraft(val title: String, val notes: String, val words: CaptureWords, val hand: QuickHand)

    companion object {
        /** In memory only: it lasts as long as the process. */
        private var kept: KeptDraft? = null
        private const val EXTRA_VIEW = "view"
        private const val EXTRA_PARENT_ID = "parent_id"
        private const val EXTRA_PARENT_TITLE = "parent_title"
        private const val INBOX = "inbox"
        private const val ACTION_ADD_TASK = "com.hemang.mnemora.widget.ADD_TASK"
        private const val MOVE_MS = 220L
        private const val SCRIM_FADE_MS = 150L

        /** Set by a start the launcher does not animate (the legacy broadcast): the dim fades in itself. */
        const val EXTRA_FADE = "fade"

        /** The card for the widget showing [view]. A fresh task each time, so a stale draft is never reopened. */
        fun intent(context: Context, view: String, widgetId: Int): Intent =
            Intent(context, QuickAddActivity::class.java)
                .putExtra(EXTRA_VIEW, view)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK)

        /**
         * The card for adding Sub-tasks of [parentId] (the Task sheet's "Add sub-task", ADR 0029): the
         * Task takes the parent's List, so there is no List chip, and the card stays open after each add.
         * [parentTitle] is the parent's plain title, for the placeholder.
         */
        fun subtaskIntent(context: Context, parentId: String, parentTitle: String, widgetId: Int): Intent =
            intent(context, INBOX, widgetId)
                .putExtra(EXTRA_PARENT_ID, parentId)
                .putExtra(EXTRA_PARENT_TITLE, parentTitle)
                .putExtra(EXTRA_FADE, true)

        /**
         * The card for the "Add task" shortcut: always the Inbox. Single top and no clear, so a tap
         * while a card is alive reaches that card ([onNewIntent]) and its draft survives. The launcher
         * stores this intent: never rename the action or the class.
         */
        fun shortcutIntent(context: Context): Intent =
            Intent(context, QuickAddActivity::class.java)
                .setAction(ACTION_ADD_TASK)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
    }
}
