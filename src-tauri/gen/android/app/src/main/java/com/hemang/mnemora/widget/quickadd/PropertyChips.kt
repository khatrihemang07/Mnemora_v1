package com.hemang.mnemora.widget.quickadd

import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.HorizontalScrollView
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.Palette

/**
 * The List, Date and Priority chips of the docked card, as the app draws them: pills that scroll
 * sideways, tinted when they hold something other than the default.
 */
class PropertyChips(
    private val ui: Ui,
    onList: (View) -> Unit,
    onDate: () -> Unit,
    onPriority: (View) -> Unit,
) {
    private val palette = ui.palette
    private val list = chip().apply { setOnClickListener { reveal(it) { onList(it) } } }
    private val date = chip().apply { setOnClickListener { onDate() } }
    private val priority = chip().apply { setOnClickListener { reveal(it) { onPriority(it) } } }

    val view = HorizontalScrollView(ui.context).apply {
        isHorizontalScrollBarEnabled = false
        isFocusable = false
        overScrollMode = View.OVER_SCROLL_NEVER
        addView(
            LinearLayout(ui.context).apply {
                gravity = Gravity.CENTER_VERTICAL
                listOf(list, date, priority).forEachIndexed { i, chip ->
                    addView(chip, LinearLayout.LayoutParams(WRAP_CONTENT, ui.dp(40)).apply { if (i > 0) marginStart = ui.dp(8) })
                }
            },
        )
    }

    /** A chip half under the strip's edge comes fully into view before its menu is placed. */
    private fun reveal(chip: View, then: () -> Unit) {
        val x = when {
            chip.left < view.scrollX -> chip.left
            chip.right > view.scrollX + view.width -> chip.right - view.width
            else -> return then()
        }
        view.scrollTo(x, 0)
        view.post(then)
    }

    /** Stays lit while its menu is up. */
    fun light(chip: View, on: Boolean) {
        chip.isActivated = on
    }

    fun render(reading: Reading, lists: List<PickList>) {
        val fields = reading.fields
        val chosen = reading.listIsNew || fields.listId != null
        val emoji = lists.firstOrNull { it.id == fields.listId }?.emoji
        val listIcon = when {
            reading.listIsNew -> R.drawable.qa_list_plus
            fields.listId == null -> R.drawable.qa_inbox
            emoji.isNullOrEmpty() -> R.drawable.qa_list
            else -> null
        }
        paint(list, reading.listLabel, listIcon, palette.todo.takeIf { chosen })
        list.contentDescription = "List: ${reading.listLabel}. Choose a List"
        val dated = fields.date != null || fields.time != null
        paint(date, reading.whenLabel, if (fields.hasRepeat) R.drawable.qa_repeat else R.drawable.qa_calendar, palette.todo.takeIf { dated })
        date.contentDescription = "When: ${reading.whenLabel}"
        val p = fields.priority
        val hue = when (p) {
            1 -> palette.danger
            2 -> palette.warning
            3 -> palette.accent
            else -> null
        }
        paint(priority, if (p < 4) "P$p" else ui.context.getString(R.string.widget_quick_add_priority), R.drawable.qa_flag, hue)
        priority.contentDescription = "Priority: $p"
    }

    private fun chip() = ui.oneLine(ui.text("", 14f, palette.ink, bold = true)).apply {
        gravity = Gravity.CENTER_VERTICAL
        setPadding(ui.dp(12), 0, ui.dp(12), 0)
        maxWidth = ui.dp(220)
        compoundDrawablePadding = ui.dp(6)
    }

    private fun paint(chip: android.widget.TextView, label: String, iconRes: Int?, hue: Int?) {
        val ink = if (hue == null) palette.ink else Palette.blend(hue, palette.ink, 0.65f)
        val fill = if (hue == null) palette.active else Palette.withAlpha(hue, 0.24f)
        chip.text = label
        chip.setTextColor(ink)
        chip.background = ui.pressable(ui.round(fill, 20), 20)
        chip.setCompoundDrawablesRelative(
            iconRes?.let { ui.icon(it, ink) },
            null,
            ui.icon(R.drawable.qa_chevron, Palette.withAlpha(ink, 0.7f), 12),
            null,
        )
    }
}
