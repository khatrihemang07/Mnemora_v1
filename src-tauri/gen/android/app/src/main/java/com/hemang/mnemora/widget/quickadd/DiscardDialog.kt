package com.hemang.mnemora.widget.quickadd

import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.DialogMotion

/** "Discard changes?" over a card with a draft: Cancel keeps it, Discard throws it away. */
class DiscardDialog(private val ui: Ui, private val layer: FrameLayout) {
    private var shown: Pair<View, View>? = null
    private var onCancel: (() -> Unit)? = null

    val isOpen: Boolean get() = shown != null

    fun show(cancelled: () -> Unit, discard: () -> Unit) {
        if (isOpen) return
        onCancel = cancelled
        val scrim = View(ui.context).apply {
            setBackgroundColor(ui.palette.scrim)
            setOnClickListener { cancel() }
        }
        val card = LinearLayout(ui.context).apply {
            orientation = LinearLayout.VERTICAL
            background = ui.round(ui.palette.pop, 24, ui.palette.line)
            isClickable = true
            setPadding(ui.dp(24), ui.dp(22), ui.dp(12), ui.dp(10))
        }
        card.addView(ui.text(ui.context.getString(R.string.widget_quick_add_discard_title), 20f, ui.palette.ink, bold = true, serif = true))
        card.addView(
            ui.text(ui.context.getString(R.string.widget_quick_add_discard_line), 15f, ui.palette.ink).apply {
                setPadding(0, ui.dp(14), ui.dp(12), ui.dp(16))
            },
        )
        val actions = LinearLayout(ui.context).apply { gravity = Gravity.END }
        fun button(label: Int, run: () -> Unit) = ui.text(ui.context.getString(label), 15f, ui.palette.todo, bold = true).apply {
            gravity = Gravity.CENTER
            minHeight = ui.dp(44)
            setPadding(ui.dp(14), 0, ui.dp(14), 0)
            background = ui.pressable(ui.round(0, 8), 8)
            setOnClickListener { run() }
        }
        actions.addView(button(R.string.widget_quick_add_cancel) { cancel() })
        actions.addView(
            button(R.string.widget_quick_add_discard) {
                dismiss()
                discard()
            },
        )
        card.addView(actions, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        layer.addView(scrim, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        layer.addView(card, FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.CENTER).apply { setMargins(ui.dp(36), 0, ui.dp(36), 0) })
        shown = scrim to card
        DialogMotion.enter(scrim, card)
    }

    fun cancel() {
        val after = onCancel
        dismiss()
        after?.invoke()
    }

    private fun dismiss() {
        val (scrim, card) = shown ?: return
        shown = null
        onCancel = null
        DialogMotion.leave(scrim, card) {
            layer.removeView(scrim)
            layer.removeView(card)
        }
    }
}
