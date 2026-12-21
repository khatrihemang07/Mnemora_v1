package com.hemang.mnemora.widget.tasksheet

import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.quickadd.Ui

/**
 * "Comments N", folded at first. Unfolded: the newest one (three lines) and "Show all". [onOpen]
 * asks for the Comments sheet, with the cursor in the composer when true.
 */
class CommentsFold(private val ui: Ui, private val files: FileActions, private val onOpen: (focus: Boolean) -> Unit) {
    /** Told when the newest Comment has just unfolded. */
    var onUnfold: () -> Unit = {}

    private var open = false
    private var comments = Comments(0, false, emptyList())

    private val count = ui.text("", 15f, ui.palette.muted)
    private val chevron = SheetKit.icon(ui, R.drawable.qa_chevron, ui.palette.muted)
    private val words = RichTextView(ui, 15f).apply {
        onElsewhere = { onOpen(false) }
        clamp(3)
    }
    /** The newest Comment's thumbnails (the first few, "+N" for the rest), under its words. */
    private val strip = FileStrip(ui, files, limit = THUMBS)
    private val stamp = ui.text("", 12f, ui.palette.muted).apply { setPadding(0, ui.dp(6), 0, 0) }
    private val newest = SheetKit.pressableCard(ui) { onOpen(false) }.apply {
        orientation = LinearLayout.VERTICAL
        gravity = Gravity.NO_GRAVITY
        setPadding(ui.dp(16), ui.dp(16), ui.dp(16), ui.dp(14))
        addView(words, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        addView(strip.view, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { topMargin = ui.dp(8) })
        addView(stamp, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
    }
    private val all = SheetKit.pressableCard(ui) { onOpen(false) }.apply {
        gravity = Gravity.CENTER
        minimumHeight = ui.dp(48)
        addView(ui.text(ui.context.getString(R.string.widget_sheet_show_all), 15f, ui.palette.todo, bold = true))
    }

    val view = LinearLayout(ui.context).apply { orientation = LinearLayout.VERTICAL }

    init {
        val head = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = ui.dp(52)
            setPadding(ui.dp(24), ui.dp(8), ui.dp(24), 0)
            background = ui.pressable(ui.round(0, 12), 12)
            addView(ui.text(ui.context.getString(R.string.widget_sheet_comments), 15f, ui.palette.ink, bold = true, serif = true))
            addView(count, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { marginStart = ui.dp(8) })
            addView(chevron, SheetKit.sized(ui, 16))
            setOnClickListener { tapped() }
        }
        view.addView(head, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        view.addView(newest, SheetKit.cardParams(ui))
        view.addView(all, SheetKit.cardParams(ui))
        view.setPadding(0, ui.dp(12), 0, ui.dp(10))
    }

    private fun tapped() {
        when (SheetRules.foldTap(open, comments.count)) {
            FoldTap.OPEN_COMPOSER -> onOpen(true)
            FoldTap.UNFOLD -> open = true
            FoldTap.FOLD -> open = false
        }
        draw()
        if (open) onUnfold()
    }

    fun bind(next: Comments) {
        comments = next
        draw()
    }

    private fun draw() {
        count.text = comments.count.toString()
        chevron.rotation = if (open) 180f else 0f
        val last = comments.list.lastOrNull()
        newest.visibility = if (open && last != null) View.VISIBLE else View.GONE
        all.visibility = if (open && comments.showAll) View.VISIBLE else View.GONE
        if (last != null) {
            words.show(MarkdownRuns.inline(last.spans))
            // A Comment of files alone has no words: the card is its thumbnails.
            words.visibility = if (last.raw.isBlank()) View.GONE else View.VISIBLE
            strip.bind(last.files, FileOwner.OnComment(last.id))
            stamp.text = last.foldStamp
        }
    }

    private companion object {
        /** How many thumbnails the fold shows before "+N". */
        const val THUMBS = 3
    }
}
