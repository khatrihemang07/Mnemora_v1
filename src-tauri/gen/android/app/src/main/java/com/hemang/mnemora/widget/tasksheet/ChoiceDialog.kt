package com.hemang.mnemora.widget.tasksheet

import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.LinearLayout
import com.hemang.mnemora.widget.DialogMotion

/** One button of a question. [primary] is filled with the Todo colour. */
class Choice(val label: String, val primary: Boolean = false, val enabled: Boolean = true, val run: () -> Unit)

/** The app's Dialog over the sheet: a title, a line and its choices. Outside or Back is the way out. */
class ChoiceDialog(private val layers: SheetLayers) {
    private val ui = layers.ui
    private var shown: Pair<View, View>? = null

    fun show(title: String, line: String, choices: List<Choice>) {
        if (shown != null) return
        val scrim = View(ui.context).apply {
            setBackgroundColor(ui.palette.scrim)
            setOnClickListener { dismiss() }
        }
        val card = LinearLayout(ui.context).apply {
            orientation = LinearLayout.VERTICAL
            background = ui.round(ui.palette.pop, 24, ui.palette.line)
            isClickable = true
            setPadding(ui.dp(24), ui.dp(22), ui.dp(16), ui.dp(12))
        }
        card.addView(ui.text(title, 20f, ui.palette.ink, bold = true, serif = true))
        card.addView(
            ui.text(line, 15f, ui.palette.muted).apply { setPadding(0, ui.dp(12), ui.dp(8), ui.dp(16)) },
        )
        val actions = LinearLayout(ui.context).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.END
        }
        choices.forEach { choice ->
            val ink = if (choice.primary) ui.palette.onTodo else ui.palette.todo
            val button = ui.text(choice.label, 15f, ink, bold = true).apply {
                gravity = Gravity.CENTER
                minHeight = ui.dp(44)
                minWidth = ui.dp(88)
                setPadding(ui.dp(16), 0, ui.dp(16), 0)
                background = ui.pressable(ui.round(if (choice.primary) ui.palette.todo else 0, 22), 22)
                isEnabled = choice.enabled
                alpha = if (choice.enabled) 1f else 0.4f
                setOnClickListener {
                    // Still on screen while it leaves: a second tap must not run it again.
                    if (shown?.second !== card) return@setOnClickListener
                    dismiss()
                    choice.run()
                }
            }
            actions.addView(button, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { topMargin = ui.dp(4) })
        }
        card.addView(actions, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        layers.dialogs.addView(scrim, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        layers.dialogs.addView(
            card,
            FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.CENTER).apply { setMargins(ui.dp(28), 0, ui.dp(28), 0) },
        )
        shown = scrim to card
        layers.back.push(LayerKind.DIALOG, this) { dismiss() }
        DialogMotion.enter(scrim, card)
    }

    private fun dismiss() {
        val (scrim, card) = shown ?: return
        shown = null
        layers.back.remove(this)
        DialogMotion.leave(scrim, card) {
            layers.dialogs.removeView(scrim)
            layers.dialogs.removeView(card)
        }
    }
}
