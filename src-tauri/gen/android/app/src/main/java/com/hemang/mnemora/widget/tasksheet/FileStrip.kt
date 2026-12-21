package com.hemang.mnemora.widget.tasksheet

import android.graphics.Outline
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.ViewOutlineProvider
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.quickadd.Ui

/** What a tap or a long-press on a file does. */
interface FileActions {
    /** Opens the file in the system's app; a file still on its way says when it arrives. */
    fun openFile(file: AttachedFile)

    /** The long-press menu: Copy · Share · Save to… · Remove. */
    fun fileMenu(file: AttachedFile, owner: FileOwner)
}

/**
 * The files of a Comment or the notes, as the app's `AttachmentStrip`: image thumbnails first
 * (rounded squares), then file chips (icon · name · size). A tap opens, a long-press opens the
 * menu. A file that has not arrived shows its thumbnail, or a grey chip, with a cloud badge.
 * With [onRemove] (the editing look) every file has a ✕ and nothing is removed until Save.
 * [limit] shows that many thumbnails and "+N" for the rest (the Comments fold).
 */
class FileStrip(private val ui: Ui, private val actions: FileActions, private val limit: Int? = null) {
    private val palette = ui.palette
    private val thumbs = LinearLayout(ui.context)
    private val scroller = HorizontalScrollView(ui.context).apply {
        isHorizontalScrollBarEnabled = false
        overScrollMode = View.OVER_SCROLL_NEVER
        addView(thumbs, FrameLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
    }
    private val chips = LinearLayout(ui.context).apply { orientation = LinearLayout.VERTICAL }

    val view = LinearLayout(ui.context).apply {
        orientation = LinearLayout.VERTICAL
        visibility = View.GONE
        addView(scroller, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        addView(chips, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
    }

    fun bind(
        files: List<AttachedFile>,
        owner: FileOwner,
        hidden: Set<String> = emptySet(),
        onRemove: ((AttachedFile) -> Unit)? = null,
    ) {
        val shown = files.filter { it.id !in hidden }
        thumbs.removeAllViews()
        chips.removeAllViews()
        view.visibility = if (shown.isEmpty()) View.GONE else View.VISIBLE
        val pictures = shown.filter { it.isImage }
        val others = shown.filter { !it.isImage }
        val visible = if (limit == null) pictures else pictures.take(limit)
        visible.forEachIndexed { at, file ->
            val more = if (limit != null && at == visible.lastIndex) pictures.size - visible.size else 0
            thumbs.addView(tile(file, owner, onRemove, more), LinearLayout.LayoutParams(ui.dp(TILE_DP), ui.dp(TILE_DP)).apply { marginEnd = ui.dp(6); bottomMargin = ui.dp(2) })
        }
        scroller.visibility = if (visible.isEmpty()) View.GONE else View.VISIBLE
        // The fold shows thumbnails only; the Comments sheet lists every file.
        if (limit == null) others.forEach { chips.addView(chip(it, owner, onRemove), LinearLayout.LayoutParams(MATCH_PARENT, ui.dp(CHIP_DP)).apply { topMargin = ui.dp(6) }) }
    }

    private fun press(target: View, file: AttachedFile, owner: FileOwner) {
        target.setOnClickListener { actions.openFile(file) }
        target.setOnLongClickListener {
            actions.fileMenu(file, owner)
            true
        }
    }

    private fun tile(file: AttachedFile, owner: FileOwner, onRemove: ((AttachedFile) -> Unit)?, more: Int): View {
        val radius = ui.dp(10).toFloat()
        val frame = FrameLayout(ui.context).apply {
            background = ui.round(palette.active, 10, palette.line)
            clipToOutline = true
            outlineProvider = object : ViewOutlineProvider() {
                override fun getOutline(view: View, outline: Outline) = outline.setRoundRect(0, 0, view.width, view.height, radius)
            }
            contentDescription = file.name
        }
        val picture = ImageView(ui.context).apply { scaleType = ImageView.ScaleType.CENTER_CROP }
        frame.addView(picture, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        Thumbs.show(picture, file.thumbPath, ui.dp(TILE_DP))
        if (file.thumbPath == null) {
            frame.addView(ui.image(R.drawable.qa_image, palette.muted), FrameLayout.LayoutParams(ui.dp(24), ui.dp(24), Gravity.CENTER))
        }
        if (!file.filePresent) frame.addView(cloud(), FrameLayout.LayoutParams(ui.dp(22), ui.dp(22), Gravity.BOTTOM or Gravity.END).apply { setMargins(0, 0, ui.dp(4), ui.dp(4)) })
        if (more > 0) {
            val shade = ui.text(ui.context.getString(R.string.widget_sheet_more_files, more), 15f, 0xFFFFFFFF.toInt(), bold = true).apply {
                gravity = Gravity.CENTER
                setBackgroundColor(0x99000000.toInt())
            }
            frame.addView(shade, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        }
        if (onRemove != null) {
            // On a picture the ✕ sits on a dark disc, so it reads on any photo.
            val mark = removeMark(file, onRemove).apply {
                background = ui.round(0x99000000.toInt(), 12)
                imageTintList = android.content.res.ColorStateList.valueOf(0xFFFFFFFF.toInt())
                setPadding(ui.dp(5), ui.dp(5), ui.dp(5), ui.dp(5))
            }
            frame.addView(mark, FrameLayout.LayoutParams(ui.dp(24), ui.dp(24), Gravity.TOP or Gravity.END).apply { setMargins(0, ui.dp(4), ui.dp(4), 0) })
        }
        press(frame, file, owner)
        return frame
    }

    private fun chip(file: AttachedFile, owner: FileOwner, onRemove: ((AttachedFile) -> Unit)?): View {
        val row = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(ui.dp(12), 0, ui.dp(4), 0)
            background = ui.pressable(ui.round(palette.active, 10, palette.line), 10)
            alpha = if (file.filePresent) 1f else CLOUD_ALPHA
            contentDescription = file.name
        }
        row.addView(ui.image(R.drawable.qa_file, palette.muted), SheetKit.sized(ui, 20, end = 10))
        row.addView(ui.oneLine(ui.text(file.name, 14f, palette.ink)), LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
        row.addView(ui.text(file.sizeText, 13f, palette.muted), LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { marginStart = ui.dp(8) })
        if (!file.filePresent) row.addView(cloud(), SheetKit.sized(ui, 18, start = 8))
        if (onRemove != null) row.addView(removeMark(file, onRemove), SheetKit.sized(ui, 36))
        else row.setPadding(ui.dp(12), 0, ui.dp(12), 0)
        press(row, file, owner)
        return row
    }

    private fun cloud(): ImageView = ui.image(R.drawable.qa_cloud, palette.muted).apply {
        contentDescription = ui.context.getString(R.string.widget_sheet_file_cloud)
    }

    private fun removeMark(file: AttachedFile, onRemove: (AttachedFile) -> Unit): ImageView =
        SheetKit.iconButton(ui, R.drawable.qa_x, palette.muted, ui.context.getString(R.string.widget_sheet_remove_attached, file.name)) { onRemove(file) }

    companion object {
        const val TILE_DP = 84
        const val CHIP_DP = 44
        private const val CLOUD_ALPHA = 0.6f
    }
}
