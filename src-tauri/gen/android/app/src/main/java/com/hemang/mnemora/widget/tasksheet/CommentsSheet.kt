package com.hemang.mnemora.widget.tasksheet

import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.quickadd.ScreenEdges
import com.hemang.mnemora.widget.quickadd.datesheet.DragSheet
import com.hemang.mnemora.widget.quickadd.datesheet.sheetHeading

/**
 * The app's Comments sheet over the Task sheet: the heading, the Task's title and ›, a card per
 * Comment with ⋯ (Edit, Delete), and the composer above the keyboard. At most 80% of the screen.
 */
class CommentsSheet(
    private val layers: SheetLayers,
    private val files: ComposerFiles,
    private val send: (body: String, editing: Comment?, add: List<String>, remove: List<String>, done: (Boolean) -> Unit) -> Unit,
    private val delete: (Comment) -> Unit,
) {
    private val ui = layers.ui
    private val palette = ui.palette

    /** One opening: its own views, so nothing is left over from the last. */
    private inner class Opening {
        val composer: Composer = Composer(ui, files) { body, editing, add, remove, done ->
            send(body, editing, add, remove) { stored ->
                done(stored)
                if (stored && editing == null) sheet.scrollToEnd()
            }
        }
        val sheet: DragSheet = DragSheet(ui, composer.view, dimmed = true) { close() }
        val title = ui.oneLine(ui.text("", 14f, palette.muted, serif = true))
        val cards = LinearLayout(ui.context).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, ui.dp(8), 0, ui.dp(12))
        }
        val follower: (ScreenEdges) -> Unit = { sheet.setEdges(it) }
    }

    private var opening: Opening? = null

    fun open(data: SheetData, focus: Boolean) {
        if (opening != null) return
        val o = Opening()
        opening = o
        build(o)
        bind(data)
        layers.over.addView(o.sheet, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        layers.follow(o.follower)
        layers.back.push(LayerKind.COMMENTS, this) { close() }
        o.sheet.open { screen -> SheetRules.commentsHeight(screen) }
        if (focus) o.sheet.postDelayed({ if (opening === o) ui.showKeyboard(o.composer.input) }, FOCUS_DELAY_MS)
    }

    fun unsaved(): CommentDraft? = opening?.composer?.unsaved()

    fun restore(data: SheetData, draft: CommentDraft) {
        open(data, focus = true)
        val o = opening ?: return
        val edited = data.comments.list.indexOfFirst { it.id == draft.editingId }
        o.composer.restore(draft, data.comments.list.getOrNull(edited))
        if (edited >= 0) o.sheet.reveal(o.cards.getChildAt(edited))
    }

    private fun build(o: Opening) {
        o.sheet.footerDrags = false
        val space = View(ui.context)
        val heading = LinearLayout(ui.context).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(palette.pop)
            setPadding(ui.dp(4), 0, ui.dp(4), ui.dp(6))
            addView(sheetHeading(ui, ui.context.getString(R.string.widget_sheet_comments)))
            val back = LinearLayout(ui.context).apply {
                gravity = Gravity.CENTER_VERTICAL
                minimumHeight = ui.dp(36)
                setPadding(ui.dp(12), 0, ui.dp(12), 0)
                background = ui.pressable(ui.round(0, 8), 8)
                addView(o.title, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { marginEnd = ui.dp(8) })
                addView(SheetKit.icon(ui, R.drawable.qa_chevron_right, palette.muted), SheetKit.sized(ui, 16))
                setOnClickListener { close() }
            }
            addView(back, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        }
        o.sheet.content.addView(space, LinearLayout.LayoutParams(MATCH_PARENT, 0))
        o.sheet.content.addView(o.cards, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        o.sheet.pinned.addView(heading, FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        // The cards start under the heading, which stays put.
        heading.addOnLayoutChangeListener { view, _, _, _, _, _, _, _, _ ->
            val height = view.height
            if (space.layoutParams.height != height) {
                space.post { space.layoutParams = space.layoutParams.apply { this.height = height } }
            }
        }
    }

    fun close() {
        val gone = opening ?: return
        opening = null
        layers.back.remove(this)
        layers.drop(gone.follower)
        ui.hideKeyboard(gone.composer.input)
        gone.sheet.close {}
    }

    fun bind(data: SheetData) {
        val o = opening ?: return
        o.title.text = data.title.plain
        o.composer.dropIfGone(data.comments.list.map { it.id }.toSet())
        o.cards.removeAllViews()
        data.comments.list.forEach { o.cards.addView(card(o, it), SheetKit.cardParams(ui, top = 4)) }
        if (data.comments.list.isEmpty()) {
            o.cards.addView(
                SheetKit.muted(ui, ui.context.getString(R.string.widget_sheet_no_comments)).apply {
                    gravity = Gravity.CENTER
                    setPadding(0, ui.dp(24), 0, ui.dp(24))
                },
                LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT),
            )
        }
    }

    private fun card(o: Opening, comment: Comment): LinearLayout = SheetKit.card(ui, LinearLayout.VERTICAL).apply {
        val card = this
        setPadding(ui.dp(16), ui.dp(2), ui.dp(6), ui.dp(2))
        val top = LinearLayout(ui.context).apply {
            gravity = Gravity.CENTER_VERTICAL
            addView(SheetKit.muted(ui, comment.stamp, 13f), LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
            val more = SheetKit.iconButton(ui, R.drawable.qa_ellipsis, palette.muted, ui.context.getString(R.string.widget_sheet_comment_actions)) { actions(o, comment, card) }
            addView(more, SheetKit.sized(ui, 44))
        }
        addView(top, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        val body = RichTextView(ui, 15f, 1.3f).apply {
            setTextIsSelectable(true)
            highlightColor = Palette.withAlpha(palette.todo, 0.3f)
            show(MarkdownRuns.inline(comment.spans))
        }
        addView(body, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { setMargins(0, 0, ui.dp(10), if (comment.files.isEmpty()) ui.dp(12) else ui.dp(8)) })
        // Its files, as in the app: thumbnails first, then chips; tap opens, long-press for the menu.
        if (comment.files.isNotEmpty()) {
            val strip = FileStrip(ui, files).apply { bind(comment.files, FileOwner.OnComment(comment.id)) }
            addView(strip.view, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT).apply { setMargins(0, 0, ui.dp(10), ui.dp(12)) })
        }
    }

    private fun actions(o: Opening, comment: Comment, card: View) {
        ui.hideKeyboard(o.composer.input)
        layers.fitted { content, close ->
            content.addView(
                SheetKit.menuRow(ui, R.drawable.qa_pencil, ui.context.getString(R.string.widget_sheet_edit)) {
                    close()
                    o.composer.startEdit(comment)
                    o.sheet.reveal(card)
                },
            )
            content.addView(
                SheetKit.menuRow(ui, R.drawable.qa_trash, ui.context.getString(R.string.widget_sheet_delete), palette.danger, palette.danger) {
                    close()
                    delete(comment)
                },
            )
        }
    }

    private companion object {
        /** The sheet is this far up before the keyboard is asked for, so the two do not fight. */
        const val FOCUS_DELAY_MS = 350L
    }
}
