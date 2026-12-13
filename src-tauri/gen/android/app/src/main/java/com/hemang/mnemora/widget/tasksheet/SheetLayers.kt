package com.hemang.mnemora.widget.tasksheet

import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.widget.FrameLayout
import com.hemang.mnemora.widget.quickadd.PhoneMenu
import com.hemang.mnemora.widget.quickadd.ScreenEdges
import com.hemang.mnemora.widget.quickadd.Ui
import com.hemang.mnemora.widget.quickadd.datesheet.DragSheet

/**
 * What stands on the screen, bottom to top: the Task sheet, the Edit task view, the sheets opened
 * over them, menus, questions and the toast. It knows what Back closes and hands every sheet the
 * screen's edges.
 */
class SheetLayers(val ui: Ui) {
    val root = FrameLayout(ui.context)
    val main = FrameLayout(ui.context)
    val edit = FrameLayout(ui.context)
    val over = FrameLayout(ui.context)
    private val menus = FrameLayout(ui.context)
    val dialogs = FrameLayout(ui.context)
    val toasts = FrameLayout(ui.context)
    val back = BackStack<Any>()

    var edges = ScreenEdges(0, 0, false)
        private set

    val menu = PhoneMenu(ui, menus) { edges }

    /** Told when the edges move, for what is not a [DragSheet]. */
    private val followers = LinkedHashSet<(ScreenEdges) -> Unit>()

    init {
        listOf(main, edit, over, menus, dialogs, toasts).forEach { root.addView(it, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT)) }
    }

    fun setEdges(next: ScreenEdges) {
        edges = next
        followers.toList().forEach { it(next) }
    }

    /** Calls [follower] now and at every change, until it is dropped. */
    fun follow(follower: (ScreenEdges) -> Unit) {
        followers.add(follower)
        follower(edges)
    }

    fun drop(follower: (ScreenEdges) -> Unit) {
        followers.remove(follower)
    }

    /** A sheet over the Task sheet: its way out, and what to do once it has gone. */
    inner class Panel(val sheet: DragSheet, private val kind: LayerKind, private val closed: () -> Unit) {
        private val follower: (ScreenEdges) -> Unit = { sheet.setEdges(it) }
        private var open = true

        fun show(height: (Float) -> Float) {
            over.addView(sheet, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
            follow(follower)
            back.push(kind, this) { close() }
            sheet.open(openHeight = height)
        }

        fun close() {
            if (!open) return
            open = false
            back.remove(this)
            drop(follower)
            ui.hideKeyboard(sheet)
            sheet.close {}
            closed()
        }
    }

    /** A dimmed sheet as tall as its content, up to [share] of the screen; past that it scrolls. */
    fun fitted(share: Float = SheetRules.FIT_SHARE, build: (content: android.widget.LinearLayout, close: () -> Unit) -> Unit): Panel {
        var panel: Panel? = null
        val sheet = DragSheet(ui, footer = null, dimmed = true) { panel?.close() }
        sheet.fitsContent = true
        val made = Panel(sheet, LayerKind.MENU) {}
        panel = made
        build(sheet.content) { made.close() }
        sheet.content.addView(android.view.View(ui.context), android.widget.LinearLayout.LayoutParams(MATCH_PARENT, ui.dp(12)))
        made.show { screen -> SheetRules.fitHeight(screen, sheet.content.height.toFloat(), share) }
        return made
    }
}
