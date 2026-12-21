package com.hemang.mnemora.widget.tasksheet

import android.view.Gravity
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.quickadd.datesheet.sheetHeading

/** What the ⋯ menu's rows do. */
interface MenuActions {
    fun edit()
    fun moveToList()
    fun completeOne()
    fun skip()
    fun stopRepeating()
    fun wontDo()
    fun copyLink()
    fun delete()
}

/** The app's `TaskMenuSheet` and its History sheet. */
class MenuSheets(private val layers: SheetLayers, private val actions: MenuActions) {
    private val ui = layers.ui
    private val palette = ui.palette

    fun menu(data: SheetData) {
        layers.fitted(SheetRules.MENU_SHARE) { content, close ->
            fun row(icon: Int, label: String, ink: Int = palette.ink, iconInk: Int = palette.muted, run: () -> Unit) =
                content.addView(
                    SheetKit.menuRow(ui, icon, label, ink, iconInk) {
                        close()
                        run()
                    },
                )
            fun text(id: Int) = ui.context.getString(id)
            val menu = data.menu
            content.addView(SheetKit.muted(ui, menu.created, 14f).apply { setPadding(ui.dp(20), ui.dp(12), ui.dp(20), ui.dp(16)) })
            content.addView(SheetKit.hairline(ui))
            row(R.drawable.qa_pencil, text(R.string.widget_sheet_edit_task)) { actions.edit() }
            // A Sub-task stays in its parent's List.
            if (menu.canMove) row(R.drawable.qa_folder_input, text(R.string.widget_sheet_move_to)) { actions.moveToList() }
            if (menu.repeating && data.isOpen) {
                content.addView(SheetKit.hairline(ui))
                content.addView(
                    ui.text(text(R.string.widget_sheet_repeating), 15f, palette.ink, bold = true).apply {
                        gravity = Gravity.CENTER_VERTICAL
                        minHeight = ui.dp(48)
                        setPadding(ui.dp(20), ui.dp(8), ui.dp(20), 0)
                    },
                )
                row(R.drawable.qa_circle_check, text(R.string.widget_sheet_complete_one)) { actions.completeOne() }
                menu.skip?.let { row(R.drawable.qa_skip, it) { actions.skip() } }
                row(R.drawable.qa_repeat, text(R.string.widget_sheet_stop_repeating)) { actions.stopRepeating() }
            }
            content.addView(SheetKit.hairline(ui))
            if (menu.wontDo) row(R.drawable.qa_circle_slash, text(R.string.widget_sheet_wont_do)) { actions.wontDo() }
            row(R.drawable.qa_link, text(R.string.widget_sheet_copy_link)) { actions.copyLink() }
            // History opens over the menu, which stays.
            content.addView(SheetKit.menuRow(ui, R.drawable.qa_history, text(R.string.widget_sheet_view_history)) { history(data) })
            content.addView(SheetKit.hairline(ui))
            row(R.drawable.qa_trash, text(R.string.widget_sheet_delete_task), palette.danger, palette.danger) { actions.delete() }
        }
    }

    private fun history(data: SheetData) {
        layers.fitted { content, _ ->
            content.addView(sheetHeading(ui, ui.context.getString(R.string.widget_sheet_history)))
            val body = LinearLayout(ui.context).apply {
                orientation = LinearLayout.VERTICAL
                setPadding(ui.dp(20), ui.dp(4), ui.dp(20), ui.dp(4))
            }
            fun line(words: String, under: String? = null) {
                body.addView(
                    SheetKit.muted(ui, words).apply { setPadding(0, ui.dp(6), 0, if (under == null) ui.dp(6) else ui.dp(2)) },
                    LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT),
                )
                if (under != null) {
                    body.addView(ui.text(under, 12f, palette.faint).apply { setPadding(0, 0, 0, ui.dp(6)) })
                }
            }
            line(data.menu.created)
            data.menu.done?.let { line(it) }
            if (data.history.isEmpty()) line(ui.context.getString(R.string.widget_sheet_no_changes))
            data.history.forEach { h -> line(h.line, listOfNotNull(h.at, h.device).joinToString(" · ")) }
            content.addView(body, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        }
    }
}
