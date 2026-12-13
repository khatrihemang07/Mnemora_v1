package com.hemang.mnemora.widget.tasksheet

import android.annotation.SuppressLint
import android.content.Intent
import android.graphics.Canvas
import android.graphics.DashPathEffect
import android.graphics.Paint
import android.graphics.Typeface
import android.net.Uri
import android.text.Spanned
import android.text.StaticLayout
import android.text.TextUtils
import android.util.TypedValue
import android.view.MotionEvent
import android.view.ViewConfiguration
import android.widget.TextView
import android.widget.Toast
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.quickadd.Ui
import kotlin.math.abs

/**
 * Rendered Markdown in the content font. A tap on a link opens it, on a Checklist box ticks it
 * ([onCheck]), and anywhere else does [onElsewhere].
 */
@SuppressLint("ViewConstructor", "AppCompatCustomView")
class RichTextView(private val ui: Ui, sp: Float, lineSpacing: Float = 1.25f) : TextView(ui.context) {
    var onCheck: ((line: Int, checked: Boolean) -> Unit)? = null
    var onElsewhere: (() -> Unit)? = null

    private var tapX = 0f
    private var tapY = 0f
    private var downX = 0f
    private var downY = 0f

    /** The finger came down with nothing selected: a tap then is not one that clears a selection. */
    private var freshTap = false
    private val dots = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = ui.density
        color = ui.palette.faint
        pathEffect = DashPathEffect(floatArrayOf(2 * ui.density, 2 * ui.density), 0f)
    }

    init {
        setTextSize(TypedValue.COMPLEX_UNIT_SP, sp)
        setTextColor(ui.palette.ink)
        typeface = Typeface.SERIF
        includeFontPadding = false
        setLineSpacing(0f, lineSpacing)
        highlightColor = 0
        // Selectable text spends its first tap on taking focus: its taps are read from the touch.
        setOnClickListener { if (!isTextSelectable) tapped() }
    }

    fun show(rich: RichText) {
        text = RichSpans.of(ui, rich)
    }

    /** Cuts the text to [lines] with "…", or shows it all. */
    fun clamp(lines: Int?) {
        maxLines = lines ?: Int.MAX_VALUE
        ellipsize = if (lines == null) null else TextUtils.TruncateAt.END
    }

    /** Whether the text runs past [lines] at [width] px. */
    fun runsPast(lines: Int, width: Int): Boolean =
        width > 0 && StaticLayout.Builder.obtain(text, 0, text.length, paint, width)
            .setLineSpacing(0f, lineSpacingMultiplier)
            .setIncludePad(false)
            .build()
            .lineCount > lines

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent): Boolean {
        if (event.actionMasked == MotionEvent.ACTION_DOWN) {
            downX = event.x
            downY = event.y
            freshTap = !hasSelection()
        }
        tapX = event.x
        tapY = event.y
        val handled = super.onTouchEvent(event)
        if (event.actionMasked == MotionEvent.ACTION_UP && isTextSelectable && freshTap && still(event)) tapped()
        return handled
    }

    /** Lifted before a long press and without having moved: a tap. */
    private fun still(up: MotionEvent): Boolean =
        up.eventTime - up.downTime < ViewConfiguration.getLongPressTimeout() &&
            maxOf(abs(up.x - downX), abs(up.y - downY)) <= ViewConfiguration.get(context).scaledTouchSlop

    private fun tapped() {
        // A long press that selected words is not a tap.
        if (hasSelection()) return
        val l = layout
        val spanned = text as? Spanned
        if (l != null && spanned != null) {
            val x = tapX - totalPaddingLeft + scrollX
            val line = l.getLineForVertical((tapY - totalPaddingTop + scrollY).toInt())
            val onWords = x >= l.getLineLeft(line) && x <= l.getLineRight(line)
            if (onWords) {
                val at = l.getOffsetForHorizontal(line, x)
                spanned.getSpans(at, at, RichSpans.LinkRange::class.java)
                    .firstOrNull { at >= spanned.getSpanStart(it) && at < spanned.getSpanEnd(it) }
                    ?.let { return open(it.href) }
            }
            val check = onCheck
            if (check != null) {
                val from = l.getLineStart(line)
                spanned.getSpans(from, l.getLineEnd(line), RichSpans.CheckRange::class.java)
                    // The box is drawn on the item's first line only.
                    .firstOrNull { from == spanned.getSpanStart(it) }
                    ?.takeIf { SheetRules.onBox(x, l.getParagraphLeft(line).toFloat(), it.boxWidth.toFloat()) }
                    ?.let { return check(it.line, !it.checked) }
            }
        }
        onElsewhere?.invoke()
    }

    private fun open(href: String) {
        try {
            context.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(href)).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        } catch (e: Exception) {
            Toast.makeText(context.applicationContext, R.string.widget_sheet_no_link, Toast.LENGTH_SHORT).show()
        }
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val l = layout ?: return
        val spanned = text as? Spanned ?: return
        for (mark in spanned.getSpans(0, spanned.length, RichSpans.Understood::class.java)) {
            val start = spanned.getSpanStart(mark)
            val end = spanned.getSpanEnd(mark)
            for (line in l.getLineForOffset(start)..l.getLineForOffset(end)) {
                if (line >= lineCount) break
                val left = if (line == l.getLineForOffset(start)) l.getPrimaryHorizontal(start) else l.getLineLeft(line)
                val right = if (line == l.getLineForOffset(end)) l.getPrimaryHorizontal(end) else l.getLineRight(line)
                val y = totalPaddingTop + l.getLineBaseline(line) + 3 * ui.density
                canvas.drawLine(totalPaddingLeft + left, y, totalPaddingLeft + right, y, dots)
            }
        }
    }
}
