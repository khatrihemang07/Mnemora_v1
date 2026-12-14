package com.hemang.mnemora.widget.quickadd.datesheet

import android.text.Editable
import android.text.TextWatcher
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.Toast
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.quickadd.BridgeThread
import com.hemang.mnemora.widget.quickadd.MenuPlacement
import com.hemang.mnemora.widget.quickadd.PhoneMenu
import com.hemang.mnemora.widget.quickadd.QuickResult
import com.hemang.mnemora.widget.quickadd.ScreenEdges
import com.hemang.mnemora.widget.quickadd.Ui
import com.hemang.mnemora.widget.quickadd.WhenPick
import java.time.ZoneId
import java.util.concurrent.atomic.AtomicInteger

/**
 * The Date sheet of Quick add and of the Task sheet: the app's When sheet, without Custom repeat. Everything it shows is
 * the bridge's `when_sheet`; what was done is sent back with the pick of the last reply. Nothing
 * applies until Save.
 */
class DateSheet(
    private val ui: Ui,
    private val layer: FrameLayout,
    private val menu: PhoneMenu,
    private val session: BridgeThread,
    /** Dims what is behind: off over Quick add's own dim. */
    private val dimmed: Boolean = false,
    /** The Task being dated, left out of the calendar's counts. */
    private val exclude: String? = null,
    /** Reschedule mode: opens with nothing picked, always offers No date (it clears many Tasks at once). */
    private val alwaysClear: Boolean = false,
) {
    /** One opening: its views and what it has heard so far. */
    private inner class Opening(val value: WhenPick, val save: (WhenPick) -> Unit, val closed: () -> Unit) {
        /** The pick of the last reply. Only the bridge's thread reads or writes it. */
        var selection: WhenPick? = null

        /** Months drawn; only the bridge's thread writes it after opening. */
        var loaded = FIRST_MONTHS

        val typed = AtomicInteger()
        var model: SheetModel? = null
        val gate = SaveGate()
        var writing = false
        var paging = false
        var more = true
        var shown = false

        /** No date was tapped (or typed over it): in Reschedule mode a pick with no date is then meant. */
        var cleared = false

        /** The week the sheet opened through, and the quick rows drawn now: what its height goes by. */
        var openWeek: Int? = null
        var quickRows = 0
        var timeSheet: TimeSheet? = null

        val footer = DateFooter(
            ui,
            onTime = { openTimes() },
            onClearTime = { act(SheetAction.Time(null)) },
            onRepeat = { openRepeat() },
            onClearRepeat = { act(SheetAction.Repeat(null)) },
            onSave = { onSave() },
        )
        val sheet = DragSheet(ui, footer, dimmed) { close() }
        val field = SheetField(ui, R.drawable.qa_calendar, ui.context.getString(R.string.widget_date_hint), 56)
        val quick = LinearLayout(ui.context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(ui.dp(8), 0, ui.dp(8), 0)
        }
        val calendar = CalendarCard(ui) { act(SheetAction.Day(it)) }
        val sticky = StickyMonth(ui) { sheet.scrollToTop() }
    }

    private var opening: Opening? = null
    private var edges = ScreenEdges(0, 0, false)

    val isOpen: Boolean get() = opening != null

    fun setEdges(next: ScreenEdges) {
        edges = next
        opening?.sheet?.setEdges(next)
        opening?.timeSheet?.setEdges(next)
    }

    fun open(value: WhenPick, save: (WhenPick) -> Unit, closed: () -> Unit) {
        if (opening != null) return
        val o = Opening(value, save, closed)
        opening = o
        build(o)
        layer.addView(o.sheet, fill())
        o.sheet.setEdges(edges)
        o.sheet.requestFocus()
        ask(o, null)
    }

    /** Back: the Time sheet first, then this one, changing nothing. */
    fun back() {
        val o = opening ?: return
        o.timeSheet?.close() ?: close()
    }

    /** The card comes back as the sheet starts to fall, so there is no gap between them. */
    private fun close() {
        val o = opening ?: return
        opening = null
        menu.close()
        o.timeSheet?.close()
        ui.hideKeyboard(o.sheet)
        o.sheet.close {}
        o.closed()
    }

    private fun onSave() {
        val o = opening ?: return
        if (o.gate.press()) saveAndClose(o)
    }

    private fun saveAndClose(o: Opening) {
        val pick = o.model?.selection ?: return
        // Reschedule opens with nothing picked: Save then changes nothing, unless No date was chosen.
        if (alwaysClear && pick.date == null && !o.cleared) return close()
        o.save(pick)
        close()
    }

    private fun build(o: Opening) {
        val content = o.sheet.content
        content.addView(sheetHeading(ui, ui.context.getString(R.string.widget_date_title)))
        content.addView(o.field, sheetFieldParams(ui))
        content.addView(o.quick, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        content.addView(
            o.calendar,
            LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { setMargins(ui.dp(8), ui.dp(8), ui.dp(8), ui.dp(8)) },
        )
        o.sheet.pinned.addView(o.sticky.view)
        o.sheet.onScrolled = { scrolled(o) }
        typing(o)
    }

    // --- The field -----------------------------------------------------------------------------------

    private fun typing(o: Opening) {
        val input = o.field.input
        input.setOnFocusChangeListener { _, focused ->
            if (focused) {
                write(o, o.model?.fieldText.orEmpty())
                input.post { input.selectAll() }
            } else if (!o.gate.unreadable && !o.gate.typedPending) {
                write(o, o.model?.fieldText.orEmpty())
            }
        }
        input.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) = Unit
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) = Unit
            override fun afterTextChanged(s: Editable?) {
                if (o.writing) return
                o.cleared = false
                ask(o, SheetAction.Typed(s?.toString().orEmpty()))
                warn(o)
            }
        })
        // Enter drops the focus, and the keyboard with it.
        input.setOnEditorActionListener { _, _, _ ->
            ui.hideKeyboard(input)
            o.sheet.requestFocus()
            true
        }
    }

    /** The field's warning, and Save looking off, while the typed text cannot be read. */
    private fun warn(o: Opening) {
        o.field.warn(o.gate.unreadable)
        o.footer.showSaveOn(!o.gate.unreadable)
    }

    private fun write(o: Opening, words: String) {
        o.writing = true
        o.field.input.setText(words)
        o.writing = false
    }

    // --- The bridge ----------------------------------------------------------------------------------

    private fun act(action: SheetAction) {
        opening?.let {
            when (action) {
                is SheetAction.Day -> it.cleared = action.date == null
                is SheetAction.Typed -> it.cleared = false
                else -> Unit
            }
            ask(it, action)
        }
    }

    /** Sends [action] with the pick as the bridge last gave it, for every month drawn. */
    private fun ask(o: Opening, action: SheetAction?) {
        val typed = if (action is SheetAction.Typed) o.typed.incrementAndGet() else null
        o.gate.asked(action)
        session.ask({
            // A text that has been typed over is not worth reading.
            if (typed != null && typed != o.typed.get()) {
                null
            } else {
                val reply = read(o, action, 0, o.loaded)
                val stale = typed != null && typed != o.typed.get()
                if (reply is QuickResult.Ok && !stale) o.selection = reply.value.selection
                if (stale) null else reply
            }
        }) { reply -> if (opening === o) answered(o, action, reply) }
    }

    private fun read(o: Opening, action: SheetAction?, from: Int, count: Int): QuickResult<SheetModel> =
        DateSheetReplies.sheet(
            session.bridge(
                DateSheetRequests.sheet(o.value, o.selection, action, from, count, System.currentTimeMillis(), ZoneId.systemDefault(), exclude, alwaysClear),
            ),
        )

    private fun answered(o: Opening, action: SheetAction?, reply: QuickResult<SheetModel>?) {
        val answer = when (reply) {
            null -> SheetAnswer.Superseded
            is QuickResult.Ok -> SheetAnswer.Read(reply.value.typedUnreadable)
            else -> SheetAnswer.Failed
        }
        val save = o.gate.answered(action, answer)
        if (reply != null) show(o, action, reply)
        warn(o)
        if (save) saveAndClose(o)
    }

    private fun show(o: Opening, action: SheetAction?, reply: QuickResult<SheetModel>) {
        if (reply !is QuickResult.Ok) {
            val words = (reply as? QuickResult.Failed)?.message ?: ui.context.getString(R.string.widget_quick_add_failed)
            Toast.makeText(ui.context.applicationContext, words, Toast.LENGTH_SHORT).show()
            if (!o.shown) close()
            return
        }
        val model = reply.value
        val keepText = when (action) {
            // Typed text stays as typed while it cannot be read, or while the finger is still in it.
            is SheetAction.Typed -> o.gate.unreadable || o.field.input.hasFocus()
            null -> false
            else -> o.gate.unreadable || o.gate.typedPending
        }
        if (!keepText) write(o, model.fieldText)
        o.model = model
        // A day came of a time or Repeat on top of No date: it is no longer cleared.
        if (model.selection.date != null) o.cleared = false
        val resizes = SheetMotion.dateResizes(o.quickRows, model.quick.size, action is SheetAction.Repeat)
        o.quickRows = model.quick.size
        render(o, model)
        if (!o.shown) {
            o.shown = true
            o.openWeek = model.openWeek
            o.sheet.open { viewport -> openHeight(o, viewport) }
        } else {
            if (resizes) o.sheet.resize()
            o.sheet.post { scrolled(o) }
        }
    }

    private fun render(o: Opening, model: SheetModel) {
        o.quick.removeAllViews()
        model.quick.forEach { row ->
            o.quick.addView(
                quickRow(ui, row, picked = row.key == "none" && o.cleared) { act(SheetAction.Day(row.date)) },
                LinearLayout.LayoutParams(MATCH_PARENT, ui.dp(52)).apply { bottomMargin = ui.dp(2) },
            )
        }
        o.calendar.bindHead(model.weekdays, model.info)
        o.calendar.show(model.months)
        o.sticky.head.bind(model.weekdays, model.info)
        o.footer.bind(model.timeChip, model.repeatChip)
        o.more = model.moreMonths
    }

    /** Through the bottom of the week the sheet opens on, plus the footer. */
    private fun openHeight(o: Opening, viewport: Float): Float {
        val row = o.openWeek?.let { o.calendar.weekRows.getOrNull(it) } ?: return 0.75f * viewport
        return SheetMotion.dateOpenHeight(
            viewport,
            (topIn(o.sheet.content, row) + row.height).toFloat(),
            o.footer.height.toFloat(),
            ui.dp(6).toFloat(),
        )
    }

    // --- Scrolling: the sticky month and more months -------------------------------------------------

    private fun topIn(ancestor: View, view: View): Int {
        var top = 0
        var at = view
        while (at !== ancestor) {
            top += at.top
            at = at.parent as? View ?: break
        }
        return top
    }

    private fun scrolled(o: Opening) {
        if (opening !== o || !o.shown) return
        val content = o.sheet.content
        val scrollY = o.sheet.scrollY0
        more(o, content.height - scrollY - o.sheet.height)
        val stuck = scrollY + o.sheet.gripHeight + o.sticky.titleHeight > topIn(content, o.calendar) + 1
        val under = scrollY + o.sheet.gripHeight + o.sticky.view.height + 1
        val current = o.calendar.months.lastOrNull { month -> month.label?.let { topIn(content, it) <= under } ?: true }
        o.sticky.show(stuck, current?.title.orEmpty())
        // The month in view is named once: its own label hides while it sticks.
        o.calendar.months.forEach { it.label?.visibility = if (stuck && it === current) View.INVISIBLE else View.VISIBLE }
    }

    /** One more month whenever the end comes within a screen or so, to ten years. */
    private fun more(o: Opening, left: Int) {
        if (!o.more || o.paging || o.model == null || left >= ui.dp(NEAR_END)) return
        o.paging = true
        session.ask({
            val reply = read(o, null, o.loaded, 1)
            if (reply is QuickResult.Ok) o.loaded += 1
            reply
        }) { reply ->
            o.paging = false
            if (opening !== o || reply !is QuickResult.Ok) return@ask
            o.more = reply.value.moreMonths
            o.calendar.append(reply.value.months)
            o.sheet.post { scrolled(o) }
        }
    }

    // --- Time and Repeat -----------------------------------------------------------------------------

    private fun openTimes() {
        val o = opening ?: return
        if (o.timeSheet != null) return
        ui.hideKeyboard(o.sheet)
        o.sheet.requestFocus()
        o.timeSheet = TimeSheet(
            ui,
            layer,
            session,
            edges,
            current = o.model?.selection?.time,
            onPick = { act(SheetAction.Time(it)) },
            onClosed = {
                o.timeSheet = null
                o.sheet.requestFocus()
            },
        )
    }

    private fun openRepeat() {
        val o = opening ?: return
        val choices = o.model?.repeatMenu ?: return
        val todo = ui.palette.todo
        val rows = choices.options.map { option ->
            menu.row(option.label, null, ui.palette.ink, checked = option.checked, tick = todo) { act(SheetAction.Repeat(option.repeat)) }
        }.toMutableList()
        if (choices.clear) {
            rows.add(menu.separator())
            rows.add(menu.row(ui.context.getString(R.string.widget_date_clear), null, todo, bold = true) { act(SheetAction.Repeat(null)) })
        }
        val anchor = o.footer.repeatRow
        anchor.isActivated = true
        menu.show(anchor, null, MenuPlacement.Align.END, rows, minOf(ui.dp(336), layer.width - ui.dp(64))) { anchor.isActivated = false }
    }

    private companion object {
        const val FIRST_MONTHS = 3
        const val NEAR_END = 900
    }
}
