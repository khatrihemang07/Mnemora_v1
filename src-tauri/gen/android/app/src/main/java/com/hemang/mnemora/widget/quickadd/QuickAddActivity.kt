package com.hemang.mnemora.widget.quickadd

import android.appwidget.AppWidgetManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.os.Bundle
import android.os.SystemClock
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
import com.hemang.mnemora.widget.DialogWindow
import com.hemang.mnemora.widget.Look
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.WidgetConfig
import com.hemang.mnemora.widget.WidgetConfigStore
import com.hemang.mnemora.widget.WidgetRenderer
import com.hemang.mnemora.widget.WidgetTheme
import com.hemang.mnemora.widget.quickadd.datesheet.DateSheet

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
    private val reveal = CardReveal()
    private var focusedAt = 0L
    private val revealRunnable = Runnable { revealWhenQuiet() }
    private var busy = false
    private var widgetId = AppWidgetManager.INVALID_APPWIDGET_ID
    private var closing = false
    private var light = false
    private var keyboardShown = false

    /** The text toolbar that is up, if any. */
    private var textMode: ActionMode? = null

    /** The Date sheet is up, or waiting for the reading it opens on. */
    private var dating = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        widgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
        val config = WidgetConfigStore.get(this, widgetId)
        val asked = if (intent.action == ACTION_ADD_TASK) INBOX else intent.getStringExtra(EXTRA_VIEW)
        val view = asked?.takeIf { WidgetConfig.isView(it) } ?: config.view
        val look = WidgetTheme.resolve(config, WidgetConfigStore.appTheme(this), WidgetRenderer.phoneNight(this))
        ui = Ui(this, Palette.from(this, look))
        light = look == Look.LIGHT
        setFinishOnTouchOutside(false)
        DialogWindow.edgeToEdgeForTyping(window)
        session = QuickAddSession(applicationContext, view) { title.text }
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
            focusedAt = SystemClock.elapsedRealtime()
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
        root.removeCallbacks(revealRunnable)
        session.close()
        super.onDestroy()
    }

    // --- Building ------------------------------------------------------------------------------------

    private fun build() {
        root = FrameLayout(this)
        scrim = View(this).apply {
            setBackgroundColor(ui.palette.scrim)
            setOnClickListener { requestClose() }
        }
        title = TitleInput(ui, session, getString(R.string.widget_quick_add_task_name))
        card = CardView(ui, title, this)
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
        root.addView(sheetLayer, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        root.addView(menuLayer, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        root.addView(dialogLayer, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        setContentView(root)

        WindowInsetsFollower.follow(
            root,
            object : EdgesListener {
                override fun onTarget(edges: ScreenEdges, sliding: Boolean) = layOutAt(edges, sliding)
                override fun onSlideStart() = showCard()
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
        enter()
    }

    private fun wire() {
        title.onChanged = {
            menu.close()
            session.read()
            refresh()
        }
        title.onSubmit = { add() }
        title.onShiftEnter = { card.openNotes(focus = true) }
        title.onPastedNotes = { card.appendNotes(it) }
        title.onMarksChanged = { draw() }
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
        }
        card.column.translationY = dock.target(target.bottom, sliding)
        if (!sliding) edges = target
        // An IME that sends no animation: it jumped here, once, with nothing per frame after it.
        if (!sliding && reveal.jumped(target.keyboardUp)) fadeIn()
        // Sized once for the smaller room of where it is and where it goes, so a tall draft never
        // grows under the status bar as the keyboard hides, and nothing refits per frame.
        fitCard(if (sliding) ScreenEdges(target.top, maxOf(target.bottom, edges.bottom), target.keyboardUp) else target)
        dateSheet.setEdges(if (sliding) edges else target)
    }

    private fun ride(frame: ScreenEdges) {
        edges = frame
        card.column.translationY = dock.frame(frame.bottom)
        dateSheet.setEdges(frame)
    }

    private fun settle(end: ScreenEdges) {
        edges = end
        card.column.translationY = dock.end()
        fitCard(end)
        dateSheet.setEdges(end)
    }

    private fun fitCard(at: ScreenEdges = edges) {
        val height = root.height.takeIf { it > 0 } ?: resources.displayMetrics.heightPixels
        card.fit(height - at.bottom)
    }

    private fun enter() {
        scrim.alpha = 0f
        card.column.alpha = 0f
        scrim.animate().alpha(1f).setDuration(MOVE_MS)
        root.postDelayed(revealRunnable, REVEAL_WAIT_MS)
        // The card stays invisible until the keyboard moves ([reveal]); its translationY is the keyboard's alone.
    }

    /** The keyboard started moving: fade the card in as it rides. */
    private fun showCard() {
        if (closing) return
        if (reveal.reveal()) fadeIn()
    }

    private fun fadeIn() {
        if (closing) return
        card.column.animate().alpha(1f).setDuration(MOVE_MS)
    }

    /**
     * No keyboard came (hidden, or an IME that does nothing): show the card where it is. The wait
     * counts from when the window got focus, which is when the keyboard is asked for.
     */
    private fun revealWhenQuiet() {
        if (closing) return
        val waited = if (focusedAt == 0L) 0L else SystemClock.elapsedRealtime() - focusedAt
        if (waited >= REVEAL_WAIT_MS) showCard() else root.postDelayed(revealRunnable, REVEAL_WAIT_MS - waited)
    }

    // --- Drawing -------------------------------------------------------------------------------------

    /** The reading arrived, or was changed by ⌫. */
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
            card.column.animate().alpha(0f).setDuration(MOVE_MS).withEndAction { card.column.visibility = View.INVISIBLE }
            DialogWindow.navigationBar(window, ui.palette.pop, light)
            dateSheet.open(
                value,
                save = { picked ->
                    session.hand = session.hand.copy(picked = picked)
                    session.decided("date", "time", "repeat")
                    session.streak = null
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

    override fun keep(word: MarkedWord) {
        session.words = CaptureRules.ignoreWord(session.words, word.key)
        session.read()
    }

    override fun use(word: MarkedWord) {
        session.words = CaptureRules.preferWord(session.words, WordRef(word.kind, word.key))
        session.read()
    }

    override fun readAgain(word: MarkedWord) {
        // Reading it again ends a run of ⌫, which would keep it as text again.
        session.streak = null
        session.words = CaptureRules.recogniseAgain(session.words, word.key)
        session.read()
    }

    override fun notesChanged() = Unit

    override fun add() {
        // While suggestions show, Enter takes the first one and never adds the Task.
        title.suggestions().firstOrNull()?.let { return title.accept(it) }
        val typed = title.text
        if (!CardRules.canAdd(typed, busy)) return
        busy = true
        refresh()
        session.add(typed, card.notesText) { reply ->
            busy = false
            if (reply is QuickResult.Ok) added(typed) else failed(reply)
        }
    }

    /** The card stays where it is and only clears: no bar, no toast, the keyboard stays up. */
    private fun added(typed: String) {
        session.reset()
        card.closeNotes()
        card.chips.rewind()
        // What was typed while it was being added is kept.
        if (title.text == typed) title.field.setText("") else session.read()
        refresh()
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
        reveal.cancel()
        root.removeCallbacks(revealRunnable)
        ui.hideKeyboard(title.field)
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
        private const val INBOX = "inbox"
        private const val ACTION_ADD_TASK = "com.hemang.mnemora.widget.ADD_TASK"
        private const val MOVE_MS = 220L
        private const val REVEAL_WAIT_MS = 600L

        /** The card for the widget showing [view]. A fresh task each time, so a stale draft is never reopened. */
        fun intent(context: Context, view: String, widgetId: Int): Intent =
            Intent(context, QuickAddActivity::class.java)
                .putExtra(EXTRA_VIEW, view)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK)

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
