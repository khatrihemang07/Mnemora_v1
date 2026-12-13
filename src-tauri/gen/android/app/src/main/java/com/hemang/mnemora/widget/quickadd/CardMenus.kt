package com.hemang.mnemora.widget.quickadd

import android.view.View
import com.hemang.mnemora.R

/** The card's three menus (+, List, Priority), as the app's phone card has them. */
class CardMenus(private val ui: Ui, private val menu: PhoneMenu, private val card: CardView) {
    private val palette = ui.palette

    private fun show(anchor: View, align: MenuPlacement.Align, rows: List<View>) {
        card.chips.light(anchor, true)
        menu.show(anchor, card.card, align, rows) { card.chips.light(anchor, false) }
    }

    fun plus(anchor: View, onNotes: () -> Unit, onDate: () -> Unit) {
        fun row(label: Int, icon: Int, onPick: () -> Unit) =
            menu.row(ui.context.getString(label), ui.icon(icon, palette.muted, 20), palette.ink, onPick = onPick)
        show(
            anchor,
            MenuPlacement.Align.START,
            listOf(
                row(R.string.widget_quick_add_notes, R.drawable.qa_note, onNotes),
                row(R.string.widget_quick_add_time, R.drawable.qa_clock, onDate),
                row(R.string.widget_quick_add_repeat, R.drawable.qa_repeat, onDate),
            ),
        )
    }

    fun list(anchor: View, lists: List<PickList>, current: String?, isNew: Boolean, onPick: (String?) -> Unit) {
        val inbox = menu.row(
            ui.context.getString(R.string.widget_quick_add_inbox),
            ui.icon(R.drawable.qa_inbox, palette.muted, 18),
            palette.ink,
            checked = current == null && !isNew,
            tick = palette.accent,
        ) { onPick(null) }
        val rows = lists.map { list ->
            val glyph = if (list.emoji.isNullOrEmpty()) ui.icon(R.drawable.qa_list, palette.muted, 18) else null
            menu.row(list.label, glyph, palette.ink, checked = current == list.id, tick = palette.accent) { onPick(list.id) }
        }
        show(anchor, MenuPlacement.Align.CENTER, listOf(inbox) + rows)
    }

    fun priority(anchor: View, current: Int, onPick: (Int) -> Unit) {
        val names = listOf(
            R.string.widget_quick_add_priority_1,
            R.string.widget_quick_add_priority_2,
            R.string.widget_quick_add_priority_3,
            R.string.widget_quick_add_priority_4,
        )
        val rows = names.mapIndexed { i, name ->
            val flag = if (i == 3) {
                ui.icon(R.drawable.qa_flag, palette.faint, 20)
            } else {
                ui.icon(R.drawable.qa_flag_fill, listOf(palette.danger, palette.warning, palette.accent)[i], 20)
            }
            menu.row(ui.context.getString(name), flag, palette.ink, checked = current == i + 1) { onPick(i + 1) }
        }
        show(anchor, MenuPlacement.Align.CENTER, rows)
    }
}
