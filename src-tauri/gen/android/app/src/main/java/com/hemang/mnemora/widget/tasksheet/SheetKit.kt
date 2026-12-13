package com.hemang.mnemora.widget.tasksheet

import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.quickadd.Ui

/** The app's cards, rows and icon buttons, as the Task sheet and the sheets over it draw them. */
object SheetKit {
    private const val CARD_RADIUS = 12

    /** A card's fill: `surface-2` with a hairline. */
    fun cardFace(ui: Ui) = ui.round(ui.palette.surface2, CARD_RADIUS, ui.palette.line)

    fun card(ui: Ui, orientation: Int = LinearLayout.HORIZONTAL) = LinearLayout(ui.context).apply {
        this.orientation = orientation
        background = cardFace(ui)
    }

    fun pressableCard(ui: Ui, onClick: () -> Unit) = card(ui).apply {
        background = ui.pressable(cardFace(ui), CARD_RADIUS)
        gravity = Gravity.CENTER_VERTICAL
        setOnClickListener { onClick() }
    }

    /** A card's place in the stack: 8 dp from the sides, 2 dp under the one above. */
    fun cardParams(ui: Ui, height: Int = WRAP_CONTENT, top: Int = 2) =
        LinearLayout.LayoutParams(MATCH_PARENT, height).apply { setMargins(ui.dp(8), ui.dp(top), ui.dp(8), 0) }

    fun icon(ui: Ui, res: Int, color: Int): ImageView = ui.image(res, color)

    fun sized(ui: Ui, size: Int, start: Int = 0, end: Int = 0) =
        LinearLayout.LayoutParams(ui.dp(size), ui.dp(size)).apply {
            marginStart = ui.dp(start)
            marginEnd = ui.dp(end)
        }

    fun iconButton(ui: Ui, res: Int, color: Int, label: String, onClick: (View) -> Unit): ImageView =
        ui.iconButton(res, color, 44, 20, label) {}.apply {
            background = ui.pressable(ui.round(0, 22), 22)
            setOnClickListener { onClick(it) }
        }

    /** A menu's row: a 24 dp outline icon and its words, 56 dp high and full width. */
    fun menuRow(ui: Ui, icon: Int?, words: String, ink: Int = ui.palette.ink, iconInk: Int = ui.palette.muted, onClick: () -> Unit): LinearLayout =
        LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = ui.dp(56)
            setPadding(ui.dp(20), 0, ui.dp(20), 0)
            background = ui.pressable(ui.round(0, 0), 0)
            if (icon != null) addView(icon(ui, icon, iconInk), sized(ui, 24, end = 20))
            addView(ui.text(words, 16f, ink), LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
            contentDescription = words
            setOnClickListener { onClick() }
        }

    fun hairline(ui: Ui, color: Int = ui.palette.line): View = View(ui.context).apply {
        setBackgroundColor(color)
        layoutParams = LinearLayout.LayoutParams(MATCH_PARENT, maxOf(1, ui.dp(1)))
    }

    /** A line of muted words, as under a History heading. */
    fun muted(ui: Ui, words: String, sp: Float = 15f): TextView = ui.text(words, sp, ui.palette.muted)

    /** A List's mark: its emoji, else the list icon (the inbox one for the Inbox). */
    fun listGlyph(ui: Ui, id: String?, emoji: String?): View =
        if (!emoji.isNullOrEmpty()) {
            ui.text(emoji, 15f, ui.palette.ink).apply { gravity = Gravity.CENTER }
        } else {
            icon(ui, if (id == null) com.hemang.mnemora.R.drawable.qa_inbox else com.hemang.mnemora.R.drawable.qa_list, ui.palette.muted)
        }

    /** The colour of a When's icon, as the app tones it. */
    fun whenColor(palette: Palette, tone: String): Int = when (tone) {
        "today" -> palette.success
        "tomorrow" -> palette.warningInk
        "week" -> palette.hueAi
        "far" -> palette.faint
        "overdue" -> palette.danger
        else -> palette.muted
    }

    fun priorityColor(palette: Palette, priority: Int): Int = when (priority) {
        1 -> palette.danger
        2 -> palette.warning
        3 -> palette.accent
        else -> palette.faint
    }
}
