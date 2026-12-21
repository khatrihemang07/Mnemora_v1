package com.hemang.mnemora.widget.tasksheet

import android.graphics.Outline
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.ViewOutlineProvider
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.quickadd.Ui

/**
 * The chips above the composer's send row, as the app's `PendingFiles`: thumbnail (or file icon) ·
 * name · size · ✕. A file that is still being read shows "Adding…", and one that cannot be added
 * keeps its chip with the reason (in red) until its ✕. Every chip is redrawn on [bind].
 */
class PendingChips(private val ui: Ui, private val onRemove: (key: Int) -> Unit) {
    private val palette = ui.palette

    val view = LinearLayout(ui.context).apply {
        orientation = LinearLayout.VERTICAL
        visibility = View.GONE
        setPadding(ui.dp(16), ui.dp(8), ui.dp(12), 0)
    }

    fun bind(items: List<PendingFile>) {
        view.removeAllViews()
        view.visibility = if (items.isEmpty()) View.GONE else View.VISIBLE
        items.forEach { view.addView(chip(it), LinearLayout.LayoutParams(MATCH_PARENT, ui.dp(CHIP_DP)).apply { bottomMargin = ui.dp(4) }) }
    }

    private fun chip(item: PendingFile): View {
        val failed = item.state == PendingFile.State.ERROR
        val row = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(ui.dp(6), 0, ui.dp(2), 0)
            background = ui.round(palette.surface2, 10, if (failed) palette.danger else palette.line)
            contentDescription = item.name
        }
        row.addView(picture(item), LinearLayout.LayoutParams(ui.dp(THUMB_DP), ui.dp(THUMB_DP)).apply { marginEnd = ui.dp(10) })
        val words = LinearLayout(ui.context).apply { orientation = LinearLayout.VERTICAL }
        words.addView(ui.oneLine(ui.text(item.name, 14f, palette.ink)))
        val line = when (item.state) {
            PendingFile.State.IMPORTING -> ui.context.getString(R.string.widget_sheet_adding)
            PendingFile.State.ERROR -> item.error ?: ui.context.getString(R.string.widget_sheet_file_failed)
            PendingFile.State.READY -> item.sizeText
        }
        if (line.isNotEmpty()) words.addView(ui.oneLine(ui.text(line, 12f, if (failed) palette.danger else palette.muted)))
        row.addView(words, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        val remove = SheetKit.iconButton(ui, R.drawable.qa_x, palette.muted, ui.context.getString(R.string.widget_sheet_remove_attached, item.name)) { onRemove(item.key) }
        row.addView(remove, SheetKit.sized(ui, 40))
        return row
    }

    private fun picture(item: PendingFile): View {
        val frame = FrameLayout(ui.context).apply {
            background = ui.round(palette.active, 8)
            clipToOutline = true
            val radius = ui.dp(8).toFloat()
            outlineProvider = object : ViewOutlineProvider() {
                override fun getOutline(view: View, outline: Outline) = outline.setRoundRect(0, 0, view.width, view.height, radius)
            }
        }
        if (item.thumbPath != null) {
            val image = ImageView(ui.context).apply { scaleType = ImageView.ScaleType.CENTER_CROP }
            Thumbs.show(image, item.thumbPath, ui.dp(THUMB_DP))
            frame.addView(image, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        } else {
            frame.addView(ui.image(R.drawable.qa_file, palette.muted), FrameLayout.LayoutParams(ui.dp(20), ui.dp(20), Gravity.CENTER))
        }
        return frame
    }

    private companion object {
        const val CHIP_DP = 52
        const val THUMB_DP = 40
    }
}
