package com.hemang.mnemora.widget.quickadd

import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Typeface
import android.graphics.drawable.Drawable
import android.graphics.drawable.GradientDrawable
import android.graphics.drawable.LayerDrawable
import android.graphics.drawable.StateListDrawable
import android.text.TextUtils
import android.util.TypedValue
import android.view.View
import android.view.ViewTreeObserver
import android.view.inputmethod.InputMethodManager
import android.widget.ImageView
import android.widget.TextView
import com.hemang.mnemora.widget.Palette

/**
 * The pieces Quick add, its menus and its sheets are built from, in one palette. Lengths follow the
 * app's tokens: radius 8 / 12 / 16 dp, content text in the serif, controls in the system sans.
 */
class Ui(val context: Context, val palette: Palette) {
    val density: Float = context.resources.displayMetrics.density

    fun dp(value: Number): Int = (value.toFloat() * density).toInt()

    fun round(fill: Int, radiusDp: Number, stroke: Int? = null, strokeDp: Float = 1f, dashed: Boolean = false) =
        GradientDrawable().apply {
            setColor(fill)
            cornerRadius = dp(radiusDp).toFloat()
            if (stroke != null) {
                val width = maxOf(1, dp(strokeDp))
                if (dashed) setStroke(width, stroke, dp(3).toFloat(), dp(3).toFloat()) else setStroke(width, stroke)
            }
        }

    /** [base] with a wash over it while pressed, or while lit (what opened the menu that is up). */
    fun pressable(base: GradientDrawable, radiusDp: Number): Drawable {
        val pressed = LayerDrawable(arrayOf(base.constantState!!.newDrawable().mutate(), round(Palette.withAlpha(palette.ink, LIT), radiusDp)))
        return StateListDrawable().apply {
            addState(intArrayOf(android.R.attr.state_pressed), pressed)
            addState(intArrayOf(android.R.attr.state_activated), pressed)
            addState(intArrayOf(), base)
        }
    }

    fun text(value: CharSequence, sp: Float, color: Int, bold: Boolean = false, serif: Boolean = false) = TextView(context).apply {
        text = value
        setTextSize(TypedValue.COMPLEX_UNIT_SP, sp)
        setTextColor(color)
        includeFontPadding = false
        typeface = Typeface.create(if (serif) Typeface.SERIF else Typeface.DEFAULT, if (bold) Typeface.BOLD else Typeface.NORMAL)
    }

    fun oneLine(view: TextView) = view.apply {
        maxLines = 1
        ellipsize = TextUtils.TruncateAt.END
    }

    fun icon(res: Int, color: Int, sizeDp: Number = 14): Drawable = context.getDrawable(res)!!.mutate().apply {
        setTint(color)
        setBounds(0, 0, dp(sizeDp), dp(sizeDp))
    }

    fun image(res: Int, color: Int) = ImageView(context).apply {
        setImageResource(res)
        imageTintList = ColorStateList.valueOf(color)
        importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
    }

    /** A button that is only an icon, [iconDp] in a [sizeDp] square. */
    fun iconButton(res: Int, color: Int, sizeDp: Number, iconDp: Number, label: String, onClick: () -> Unit) =
        image(res, color).apply {
            val pad = (dp(sizeDp) - dp(iconDp)) / 2
            setPadding(pad, pad, pad, pad)
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_YES
            contentDescription = label
            setOnClickListener { onClick() }
        }

    fun showKeyboard(field: View) {
        field.requestFocus()
        fun show() {
            field.post { inputMethods().showSoftInput(field, InputMethodManager.SHOW_IMPLICIT) }
        }
        if (field.hasWindowFocus()) return show()
        // A window that has only just opened: asked before it has focus, the keyboard stays away.
        field.viewTreeObserver.addOnWindowFocusChangeListener(object : ViewTreeObserver.OnWindowFocusChangeListener {
            override fun onWindowFocusChanged(hasFocus: Boolean) {
                if (!hasFocus) return
                field.viewTreeObserver.removeOnWindowFocusChangeListener(this)
                show()
            }
        })
    }

    fun hideKeyboard(from: View) {
        inputMethods().hideSoftInputFromWindow(from.windowToken, 0)
    }

    private fun inputMethods() = context.getSystemService(Context.INPUT_METHOD_SERVICE) as InputMethodManager

    companion object {
        /** Material's FastOutSlowIn, which the reference's lift and drop use. */
        fun fastOutSlowIn(): android.view.animation.Interpolator = android.view.animation.PathInterpolator(0.4f, 0f, 0.2f, 1f)

        /** The app's `lit` wash: ink at 14%. */
        const val LIT = 0.14f
    }
}
