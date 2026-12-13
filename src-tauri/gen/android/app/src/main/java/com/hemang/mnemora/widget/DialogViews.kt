package com.hemang.mnemora.widget

import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.text.TextUtils
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.RadioButton
import android.widget.TextView
import com.hemang.mnemora.R

/** The pieces the view picker and the settings screen's dialogs are built from, in one palette. */
class DialogViews(private val context: Context, val palette: Palette) {
    /** A dialog's surface: a shade lifted off the screen's. */
    val surface: Int = Palette.blend(palette.ink, palette.card, 0.04f)

    fun dp(value: Int): Int =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, value.toFloat(), context.resources.displayMetrics).toInt()

    fun text(value: String, sp: Float, color: Int, bold: Boolean = false) = TextView(context).apply {
        text = value
        setTextSize(TypedValue.COMPLEX_UNIT_SP, sp)
        setTextColor(color)
        if (bold) typeface = Typeface.DEFAULT_BOLD
    }

    /** A title over a smaller line, the line cut to one. */
    fun words(title: String, hint: String?, titleSp: Float = 15f, bold: Boolean = false) = LinearLayout(context).apply {
        orientation = LinearLayout.VERTICAL
        addView(text(title, titleSp, palette.ink, bold))
        if (hint != null) {
            addView(
                text(hint, 13f, palette.muted).apply {
                    maxLines = 1
                    ellipsize = TextUtils.TruncateAt.END
                },
            )
        }
    }

    fun card(radiusDp: Int) = LinearLayout(context).apply {
        orientation = LinearLayout.VERTICAL
        background = GradientDrawable().apply {
            setColor(surface)
            cornerRadius = dp(radiusDp).toFloat()
        }
        // Taps inside are the dialog's own, never the dim around it.
        isClickable = true
    }

    fun title(value: String) = text(value, 20f, palette.ink).apply {
        setPadding(dp(24), dp(22), dp(24), dp(14))
    }

    fun tint() = ColorStateList(
        arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()),
        intArrayOf(palette.todo, palette.faint),
    )

    fun radio(checked: Boolean) = RadioButton(context).apply {
        isChecked = checked
        isClickable = false
        isFocusable = false
        buttonTintList = tint()
    }

    /** A row that presses like a list row. */
    fun row(heightDp: Int, onClick: () -> Unit) = LinearLayout(context).apply {
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = dp(heightDp)
        val press = TypedValue()
        context.theme.resolveAttribute(android.R.attr.selectableItemBackground, press, true)
        setBackgroundResource(press.resourceId)
        isClickable = true
        isFocusable = true
        setOnClickListener { onClick() }
    }

    /** A choice with its radio before the words, as the settings dialogs have it. */
    fun leadingRadioRow(label: String, hint: String?, checked: Boolean, onClick: () -> Unit): View =
        row(60, onClick).apply {
            setPadding(dp(18), dp(4), dp(20), dp(4))
            addView(radio(checked))
            addView(words(label, hint), LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { marginStart = dp(20) })
            contentDescription = listOfNotNull(label, hint).joinToString(", ")
            isSelected = checked
        }

    /** A choice with its radio at the far end, as the view picker has it. */
    fun trailingRadioRow(label: String, checked: Boolean, onClick: () -> Unit): View =
        row(52, onClick).apply {
            setPadding(dp(49), 0, dp(21), 0)
            addView(
                text(label, 15f, palette.ink).apply {
                    maxLines = 1
                    ellipsize = TextUtils.TruncateAt.END
                },
                LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f),
            )
            addView(radio(checked))
            contentDescription = label
            isSelected = checked
        }

    /** A folding section's head: a chevron, the name and, while folded, what is inside. */
    fun section(label: String, hint: String?, open: Boolean, onClick: () -> Unit): View =
        row(52, onClick).apply {
            setPadding(dp(20), dp(6), dp(21), dp(6))
            val chevron = ImageView(context).apply {
                setImageResource(R.drawable.qa_chevron)
                imageTintList = ColorStateList.valueOf(palette.ink)
                rotation = if (open) 180f else 0f
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            }
            addView(chevron, LinearLayout.LayoutParams(dp(20), dp(20)))
            addView(
                words(label, hint.takeUnless { open }, bold = true),
                LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { marginStart = dp(9) },
            )
        }

    /** A way elsewhere from the foot of a dialog: an icon and a name. */
    fun link(icon: Int, label: String, onClick: () -> Unit): View = row(52, onClick).apply {
        setPadding(dp(20), 0, dp(21), 0)
        val image = ImageView(context).apply {
            setImageResource(icon)
            imageTintList = ColorStateList.valueOf(palette.ink)
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }
        addView(image, LinearLayout.LayoutParams(dp(20), dp(20)))
        addView(
            text(label, 15f, palette.ink),
            LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f).apply { marginStart = dp(9) },
        )
        contentDescription = label
    }

    /** The dialog's way out, at the end of its last line. */
    fun cancel(label: String, onClick: () -> Unit) = LinearLayout(context).apply {
        gravity = Gravity.END
        setPadding(dp(16), dp(8), dp(24), dp(16))
        addView(
            text(label, 14f, palette.todo, bold = true).apply {
                setPadding(dp(14), dp(10), dp(14), dp(10))
                isClickable = true
                isFocusable = true
                setOnClickListener { onClick() }
            },
        )
    }

    companion object {
        val fullWidth get() = LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT)
    }
}
