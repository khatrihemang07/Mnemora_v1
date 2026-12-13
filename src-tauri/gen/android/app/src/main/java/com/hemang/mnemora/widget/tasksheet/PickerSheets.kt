package com.hemang.mnemora.widget.tasksheet

import android.view.Gravity
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.quickadd.datesheet.sheetHeading

/** "Move to list" and "Priority": a tap applies and closes. */
class PickerSheets(private val layers: SheetLayers) {
    private val ui = layers.ui
    private val palette = ui.palette

    fun lists(rows: List<ListRow>, pick: (String?) -> Unit) {
        layers.fitted { content, close ->
            content.addView(sheetHeading(ui, ui.context.getString(R.string.widget_sheet_move)))
            rows.forEach { row ->
                val line = LinearLayout(ui.context).apply {
                    gravity = Gravity.CENTER_VERTICAL
                    minimumHeight = ui.dp(52)
                    setPadding(ui.dp(20), 0, ui.dp(20), 0)
                    background = ui.pressable(ui.round(if (row.current) palette.active else 0, 0), 0)
                    addView(SheetKit.listGlyph(ui, row.id, row.emoji), SheetKit.sized(ui, 20, end = 18))
                    addView(ui.oneLine(ui.text(row.name, 16f, palette.ink)), LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
                    if (row.current) addView(SheetKit.icon(ui, R.drawable.qa_check, palette.todo), SheetKit.sized(ui, 18))
                    contentDescription = row.name
                    isSelected = row.current
                    setOnClickListener {
                        close()
                        pick(row.id)
                    }
                }
                content.addView(line, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
            }
        }
    }

    fun priority(options: List<PriorityTile>, pick: (Int) -> Unit) {
        layers.fitted { content, close ->
            content.addView(sheetHeading(ui, ui.context.getString(R.string.widget_quick_add_priority)))
            val gap = ui.dp(12)
            val screen = ui.context.resources.displayMetrics.widthPixels
            val side = ui.dp(12)
            // Four square tiles across the sheet.
            val size = minOf((screen - 2 * side - 3 * gap) / 4, ui.dp(96))
            val row = LinearLayout(ui.context).apply { gravity = Gravity.CENTER }
            options.forEachIndexed { i, option ->
                val color = SheetKit.priorityColor(palette, option.value)
                val tile = LinearLayout(ui.context).apply {
                    orientation = LinearLayout.VERTICAL
                    gravity = Gravity.CENTER
                    // The current one is outlined and tinted in its own colour.
                    val face = if (option.current) {
                        ui.round(Palette.withAlpha(color, 0.16f), 12, color, 2f)
                    } else {
                        ui.round(palette.surface2, 12, palette.line)
                    }
                    background = ui.pressable(face, 12)
                    val flag = if (option.value == 4) R.drawable.qa_flag else R.drawable.qa_flag_fill
                    addView(SheetKit.icon(ui, flag, color), SheetKit.sized(ui, 24))
                    addView(
                        ui.text(option.tile, 14f, palette.ink).apply { setPadding(0, ui.dp(8), 0, 0) },
                        LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT),
                    )
                    contentDescription = option.name
                    isSelected = option.current
                    setOnClickListener {
                        close()
                        pick(option.value)
                    }
                }
                row.addView(tile, LinearLayout.LayoutParams(size, size).apply { if (i > 0) marginStart = gap })
            }
            content.addView(row, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { setMargins(side, ui.dp(8), side, ui.dp(8)) })
        }
    }
}
