package com.hemang.mnemora.widget.quickadd.datesheet

import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.quickadd.Ui

/**
 * What sticks under the grab handle once the calendar scrolls that far: the month in view with a ^
 * back to the top, over the weekday letters and the info line.
 */
class StickyMonth(private val ui: Ui, onTop: () -> Unit) {
    val titleHeight = ui.dp(44)
    val head = CalendarHead(ui)
    private val name = ui.text("", 17f, ui.palette.ink, bold = true, serif = true).apply { gravity = Gravity.CENTER }
    private val card = LinearLayout(ui.context).apply {
        orientation = LinearLayout.VERTICAL
        background = ui.round(ui.palette.surface2, 0)
    }

    val view = FrameLayout(ui.context).apply {
        setBackgroundColor(ui.palette.pop)
        setPadding(ui.dp(8), 0, ui.dp(8), 0)
        visibility = View.INVISIBLE
        isClickable = true
    }

    init {
        val title = FrameLayout(ui.context)
        title.addView(name, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        title.addView(
            ui.iconButton(R.drawable.qa_chevron_up, ui.palette.ink, 44, 20, ui.context.getString(R.string.widget_date_to_top), onTop),
            FrameLayout.LayoutParams(titleHeight, titleHeight, Gravity.END),
        )
        card.addView(title, LinearLayout.LayoutParams(MATCH_PARENT, titleHeight))
        card.addView(head, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        view.addView(card, FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
    }

    fun show(stuck: Boolean, month: String) {
        name.text = month
        val next = if (stuck) View.VISIBLE else View.INVISIBLE
        if (view.visibility == next) return
        view.visibility = next
        if (stuck) {
            name.alpha = 0f
            name.animate().alpha(1f).setDuration(FADE_MS)
        }
    }

    private companion object {
        const val FADE_MS = 140L
    }
}
