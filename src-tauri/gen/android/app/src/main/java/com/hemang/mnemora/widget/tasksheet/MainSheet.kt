package com.hemang.mnemora.widget.tasksheet

import android.annotation.SuppressLint
import android.content.res.ColorStateList
import android.graphics.drawable.GradientDrawable
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.quickadd.Ui
import com.hemang.mnemora.widget.quickadd.datesheet.DragSheet

/** What a tap on the main sheet asks for. */
interface MainActions : SubtaskActions, FileActions {
    fun toggle()
    fun openList()
    fun openParent()
    fun moreMenu()
    fun edit(inNotes: Boolean)
    fun tick(line: Int, checked: Boolean)
    fun date()
    fun priority()
    fun comments(focus: Boolean)
    fun dismiss()
}

/**
 * The Task sheet itself, as the app's phone `TaskSheetBody`: the List and ⋯, the title, the Notes,
 * When, Priority, chips for what is unset and the Comments fold, over a pinned "Add a comment".
 */
class MainSheet(private val ui: Ui, private val actions: MainActions) {
    private val palette = ui.palette

    private val glyph = LinearLayout(ui.context).apply { gravity = Gravity.CENTER }
    private val listName = ui.oneLine(ui.text("", 15f, palette.ink, bold = true))
    private val box = DiamondView(ui).apply { setOnClickListener { actions.toggle() } }
    private val title = RichTextView(ui, 20f, 1.15f).apply { onElsewhere = { actions.edit(false) } }
    private val titleCard = SheetKit.pressableCard(ui) { actions.edit(false) }
    private val notes = NotesCard(ui, actions, actions::tick) { actions.edit(true) }
    private val whenIcon = SheetKit.icon(ui, R.drawable.qa_calendar, palette.muted)
    private val whenLabel = ui.text("", 15f, palette.ink)
    private val whenTime = ui.text("", 15f, palette.ink)
    private val repeat = SheetKit.icon(ui, R.drawable.qa_repeat, palette.muted)
    private val whenRow = SheetKit.pressableCard(ui) { actions.date() }
    private val flag = SheetKit.icon(ui, R.drawable.qa_flag_fill, palette.faint)
    private val priorityName = ui.text("", 15f, palette.ink)
    private val priorityRow = SheetKit.pressableCard(ui) { actions.priority() }
    private val notesChip = chip(R.drawable.qa_note, R.string.widget_quick_add_notes) { actions.edit(true) }
    private val priorityChip = chip(R.drawable.qa_flag, R.string.widget_quick_add_priority) { actions.priority() }
    private val chips = SheetKit.card(ui)
    private val subtasks = SubtasksSection(ui, actions)
    private val fold = CommentsFold(ui, actions, actions::comments)
    private val parentName = ui.oneLine(ui.text("", 15f, palette.ink, bold = true)).apply { maxWidth = ui.dp(PARENT_MAX_DP) }
    private val parentCrumb = LinearLayout(ui.context)
    private val compact = CompactBar(ui, actions::toggle, actions::moreMenu)

    val sheet = DragSheet(ui, footer(), dimmed = true) { actions.dismiss() }

    init {
        val content = sheet.content
        content.addView(header(), LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        titleCard.apply {
            gravity = Gravity.TOP
            minimumHeight = ui.dp(52)
            setPadding(ui.dp(6), ui.dp(4), ui.dp(16), ui.dp(14))
            addView(box, SheetKit.sized(ui, 44))
            addView(title, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { topMargin = ui.dp(11); marginStart = ui.dp(4) })
        }
        content.addView(titleCard, SheetKit.cardParams(ui, top = 0))
        content.addView(notes.view, SheetKit.cardParams(ui))

        row(whenRow, whenIcon, whenLabel)
        whenRow.addView(whenTime, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { marginStart = ui.dp(8) })
        whenRow.addView(repeat, SheetKit.sized(ui, 16, start = 8))
        content.addView(whenRow, SheetKit.cardParams(ui))
        row(priorityRow, flag, priorityName)
        content.addView(priorityRow, SheetKit.cardParams(ui))

        val strip = HorizontalScrollView(ui.context).apply {
            isHorizontalScrollBarEnabled = false
            overScrollMode = View.OVER_SCROLL_NEVER
            addView(
                LinearLayout(ui.context).apply {
                    setPadding(ui.dp(12), ui.dp(10), ui.dp(12), ui.dp(10))
                    addView(notesChip, LinearLayout.LayoutParams(WRAP_CONTENT, ui.dp(36)).apply { marginEnd = ui.dp(8) })
                    addView(priorityChip, LinearLayout.LayoutParams(WRAP_CONTENT, ui.dp(36)))
                },
            )
        }
        chips.addView(strip, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        content.addView(chips, SheetKit.cardParams(ui))
        content.addView(subtasks.view, SheetKit.cardParams(ui))
        content.addView(fold.view, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))

        sheet.pinned.addView(compact.view)
        sheet.onScrolled = { followScroll() }
        fold.onUnfold = { sheet.reveal(fold.view) }
    }

    private fun followScroll() {
        compact.show(SheetRules.compactBar(sheet.scrollY0, titleCard.bottom, sheet.gripHeight + ui.dp(CompactBar.HEIGHT)))
    }

    private fun row(row: LinearLayout, icon: View, label: View) {
        row.minimumHeight = ui.dp(52)
        row.setPadding(ui.dp(16), 0, ui.dp(16), 0)
        row.addView(icon, SheetKit.sized(ui, 20, end = 16))
        row.addView(label)
    }

    private fun header() = LinearLayout(ui.context).apply {
        gravity = Gravity.CENTER_VERTICAL
        setPadding(ui.dp(16), 0, ui.dp(8), ui.dp(2))
        val list = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = ui.dp(48)
            setPadding(ui.dp(8), 0, ui.dp(8), 0)
            background = ui.pressable(ui.round(0, 12), 12)
            addView(glyph, SheetKit.sized(ui, 20, end = 12))
            addView(listName)
            addView(SheetKit.icon(ui, R.drawable.qa_chevron_right, palette.muted), SheetKit.sized(ui, 16, start = 6))
            setOnClickListener { actions.openList() }
        }
        addView(list, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
        // A Sub-task's header goes on: "List › Parent ›"; the parent's crumb opens its sheet.
        parentCrumb.apply {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = ui.dp(48)
            setPadding(ui.dp(8), 0, ui.dp(8), 0)
            background = ui.pressable(ui.round(0, 12), 12)
            visibility = View.GONE
            addView(parentName)
            addView(SheetKit.icon(ui, R.drawable.qa_chevron_right, palette.muted), SheetKit.sized(ui, 16, start = 6))
            setOnClickListener { actions.openParent() }
        }
        addView(parentCrumb, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { marginStart = ui.dp(-2) })
        addView(View(ui.context), LinearLayout.LayoutParams(0, 1, 1f))
        val more = SheetKit.iconButton(ui, R.drawable.qa_ellipsis, palette.muted, ui.context.getString(R.string.widget_sheet_actions)) { actions.moreMenu() }
        addView(more, SheetKit.sized(ui, 44))
    }

    /** A full-radius "Add a comment", with the sheet's colour fading in above it. */
    @SuppressLint("ClickableViewAccessibility")
    private fun footer(): View = LinearLayout(ui.context).apply {
        orientation = LinearLayout.VERTICAL
        val fade = View(ui.context).apply {
            background = GradientDrawable(GradientDrawable.Orientation.TOP_BOTTOM, intArrayOf(Palette.withAlpha(ui.palette.pop, 0f), ui.palette.pop))
        }
        addView(fade, LinearLayout.LayoutParams(MATCH_PARENT, ui.dp(16)))
        val pill = ui.text(ui.context.getString(R.string.widget_sheet_add_comment), 15f, ui.palette.muted).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(ui.dp(24), 0, ui.dp(24), 0)
            background = ui.pressable(ui.round(ui.palette.active, 28), 28)
            setOnClickListener { actions.comments(true) }
            setOnTouchListener { v, e ->
                val down = e.actionMasked == MotionEvent.ACTION_DOWN
                if (down || e.actionMasked == MotionEvent.ACTION_UP || e.actionMasked == MotionEvent.ACTION_CANCEL) {
                    val scale = if (down) 0.98f else 1f
                    v.animate().scaleX(scale).scaleY(scale).setDuration(100)
                }
                false
            }
        }
        val strip = LinearLayout(ui.context).apply {
            setBackgroundColor(ui.palette.pop)
            setPadding(ui.dp(8), ui.dp(2), ui.dp(8), ui.dp(14))
            addView(pill, LinearLayout.LayoutParams(MATCH_PARENT, ui.dp(56)))
        }
        addView(strip, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
    }

    private fun chip(icon: Int, label: Int, onClick: () -> Unit) = ui.text(ui.context.getString(label), 14f, palette.ink).apply {
        gravity = Gravity.CENTER_VERTICAL
        compoundDrawablePadding = ui.dp(8)
        setCompoundDrawablesRelative(ui.icon(icon, palette.muted, 16), null, null, null)
        setPadding(ui.dp(14), 0, ui.dp(14), 0)
        background = ui.pressable(ui.round(palette.active, 18, palette.lineStrong), 18)
        setOnClickListener { onClick() }
    }

    /** A closed Task's controls look off, as the app's. */
    private fun enable(view: View, enabled: Boolean) {
        view.isEnabled = enabled
        view.alpha = if (enabled) 1f else DISABLED
    }

    fun bind(data: SheetData) {
        glyph.removeAllViews()
        glyph.addView(SheetKit.listGlyph(ui, data.list.id, data.list.emoji), SheetKit.sized(ui, 20))
        listName.text = data.list.name
        parentCrumb.visibility = if (data.parent == null) View.GONE else View.VISIBLE
        parentName.text = data.parent?.title.orEmpty()
        parentCrumb.contentDescription = data.parent?.let { ui.context.getString(R.string.widget_sheet_parent_crumb, it.title) }
        val label = ui.context.getString(if (data.isOpen) R.string.widget_sheet_complete else R.string.widget_sheet_reopen)
        box.bind(data.checkbox, label)
        title.setTextColor(if (data.isOpen) palette.ink else palette.muted)
        title.show(MarkdownRuns.inline(data.title.spans))
        notes.bind(data.notes)

        val date = data.whenCard
        val overdue = date.tone == "overdue"
        val ink = if (overdue) palette.danger else if (date.tone == "none") palette.muted else palette.ink
        whenIcon.imageTintList = ColorStateList.valueOf(SheetKit.whenColor(palette, date.tone))
        whenLabel.text = date.label
        whenLabel.setTextColor(ink)
        whenTime.text = date.time.orEmpty()
        whenTime.setTextColor(ink)
        whenTime.visibility = if (date.time == null) View.GONE else View.VISIBLE
        repeat.visibility = if (date.repeats) View.VISIBLE else View.GONE
        enable(whenRow, date.enabled)

        priorityRow.visibility = if (data.priority.showCard) View.VISIBLE else View.GONE
        enable(priorityRow, data.priority.enabled)
        flag.imageTintList = ColorStateList.valueOf(SheetKit.priorityColor(palette, data.priority.value))
        priorityName.text = data.priority.name

        notesChip.visibility = if (data.chips.notes) View.VISIBLE else View.GONE
        priorityChip.visibility = if (data.chips.priority) View.VISIBLE else View.GONE
        enable(priorityChip, data.priority.enabled)
        chips.visibility = if (data.chips.notes || data.chips.priority) View.VISIBLE else View.GONE

        subtasks.bind(data.subtasks)
        fold.bind(data.comments)
        compact.bind(data, label)
        sheet.post { followScroll() }
    }

    private companion object {
        const val DISABLED = 0.6f

        /** A parent's title in the header takes at most this much. */
        const val PARENT_MAX_DP = 180
    }
}
