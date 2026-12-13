package com.hemang.mnemora.widget.tasksheet

import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.graphics.Typeface
import android.text.Layout
import android.text.SpannableString
import android.text.Spanned
import android.text.style.BackgroundColorSpan
import android.text.style.ForegroundColorSpan
import android.text.style.LeadingMarginSpan
import android.text.style.LineBackgroundSpan
import android.text.style.LineHeightSpan
import android.text.style.RelativeSizeSpan
import android.text.style.StrikethroughSpan
import android.text.style.StyleSpan
import android.text.style.TypefaceSpan
import android.text.style.UnderlineSpan
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.quickadd.Ui

/** [RichText] as Android spans, in the app's Markdown look (`markdown.css`). */
object RichSpans {
    private const val MARKER_DP = 26
    private const val NEST_DP = 22
    private const val QUOTE_DP = 14
    private const val GAP_DP = 7

    fun of(ui: Ui, rich: RichText): SpannableString {
        val palette = ui.palette
        val out = SpannableString(rich.text)
        fun set(what: Any, span: Span) = out.setSpan(what, span.start, span.end, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
        for (span in rich.spans) {
            when (val style = span.style) {
                Style.Bold -> set(StyleSpan(Typeface.BOLD), span)
                Style.Italic -> set(StyleSpan(Typeface.ITALIC), span)
                Style.Strike -> set(StrikethroughSpan(), span)
                Style.Mark -> set(BackgroundColorSpan(Palette.withAlpha(palette.warning, 0.3f)), span)
                Style.Code, Style.CodeBlock -> {
                    set(TypefaceSpan("monospace"), span)
                    set(BackgroundColorSpan(palette.active), span)
                }
                Style.Quote -> {
                    set(Bar(Palette.withAlpha(palette.ink, 0.25f), ui.dp(3), ui.dp(QUOTE_DP)), span)
                    set(ForegroundColorSpan(palette.muted), span)
                }
                Style.Gap -> set(Air(ui.dp(GAP_DP)), span)
                Style.Divider -> set(Line(palette.lineStrong, ui.dp(1).toFloat()), span)
                // Drawn by the view, under the words.
                Style.Understood -> set(Understood(), span)
                is Style.Link -> {
                    set(LinkRange(style.href), span)
                    set(ForegroundColorSpan(palette.accent), span)
                    set(UnderlineSpan(), span)
                }
                is Style.Heading -> {
                    set(RelativeSizeSpan(if (style.level == 1) 1.35f else if (style.level == 2) 1.2f else 1.08f), span)
                    set(StyleSpan(Typeface.BOLD), span)
                }
                is Style.Check -> {
                    set(CheckRange(style.line, style.checked, ui.dp(MARKER_DP)), span)
                    set(Box(ui, style.checked, ui.dp(style.depth * NEST_DP), ui.dp(MARKER_DP)), span)
                    if (style.checked) {
                        set(ForegroundColorSpan(palette.muted), span)
                        set(StrikethroughSpan(), span)
                    }
                }
                is Style.Marker -> set(Label(style.label, palette.muted, ui.dp(style.depth * NEST_DP), ui.dp(MARKER_DP)), span)
                is Style.Indent -> set(LeadingMarginSpan.Standard(ui.dp(style.depth * NEST_DP + MARKER_DP)), span)
            }
        }
        return out
    }

    /** Where a link is, for taps. */
    class LinkRange(val href: String)

    /** Where a Checklist line is, for taps. */
    class CheckRange(val line: Int, val checked: Boolean, val boxWidth: Int)

    /** A word to underline with dots. */
    class Understood

    /** True on the first drawn line of [span]'s own stretch. */
    private fun starts(text: CharSequence, start: Int, span: Any) = (text as Spanned).getSpanStart(span) == start

    private class Box(private val ui: Ui, private val checked: Boolean, private val indent: Int, private val width: Int) : LeadingMarginSpan {
        override fun getLeadingMargin(first: Boolean) = indent + width

        override fun drawLeadingMargin(
            c: Canvas, p: Paint, x: Int, dir: Int, top: Int, baseline: Int, bottom: Int,
            text: CharSequence, start: Int, end: Int, first: Boolean, layout: Layout?,
        ) {
            if (!starts(text, start, this)) return
            val d = ui.density
            val size = 15 * d
            val left = x + indent + d
            val middle = baseline + (p.fontMetrics.ascent + p.fontMetrics.descent) / 2f
            val rect = RectF(left, middle - size / 2, left + size, middle + size / 2)
            val paint = Paint(Paint.ANTI_ALIAS_FLAG)
            if (checked) {
                paint.color = ui.palette.todo
                c.drawRoundRect(rect, 3 * d, 3 * d, paint)
                paint.color = ui.palette.onTodo
                paint.style = Paint.Style.STROKE
                paint.strokeWidth = 1.8f * d
                paint.strokeCap = Paint.Cap.ROUND
                val tick = Path().apply {
                    moveTo(left + 3.5f * d, middle)
                    lineTo(left + 6.2f * d, middle + 2.8f * d)
                    lineTo(left + 11.5f * d, middle - 2.8f * d)
                }
                c.drawPath(tick, paint)
            } else {
                paint.color = ui.palette.faint
                paint.style = Paint.Style.STROKE
                paint.strokeWidth = 1.5f * d
                c.drawRoundRect(rect, 3 * d, 3 * d, paint)
            }
        }
    }

    private class Label(private val label: String, private val color: Int, private val indent: Int, private val width: Int) : LeadingMarginSpan {
        override fun getLeadingMargin(first: Boolean) = indent + width

        override fun drawLeadingMargin(
            c: Canvas, p: Paint, x: Int, dir: Int, top: Int, baseline: Int, bottom: Int,
            text: CharSequence, start: Int, end: Int, first: Boolean, layout: Layout?,
        ) {
            if (!starts(text, start, this)) return
            val paint = Paint(p)
            paint.color = color
            c.drawText(label, (x + indent).toFloat(), baseline.toFloat(), paint)
        }
    }

    private class Bar(private val color: Int, private val width: Int, private val margin: Int) : LeadingMarginSpan {
        override fun getLeadingMargin(first: Boolean) = margin

        override fun drawLeadingMargin(
            c: Canvas, p: Paint, x: Int, dir: Int, top: Int, baseline: Int, bottom: Int,
            text: CharSequence, start: Int, end: Int, first: Boolean, layout: Layout?,
        ) {
            val paint = Paint().apply { color = this@Bar.color }
            c.drawRect(x.toFloat(), top.toFloat(), (x + width).toFloat(), bottom.toFloat(), paint)
        }
    }

    private class Air(private val height: Int) : LineHeightSpan {
        override fun chooseHeight(text: CharSequence, start: Int, end: Int, spanstartv: Int, lineHeight: Int, fm: Paint.FontMetricsInt) {
            if (!starts(text, start, this)) return
            fm.ascent -= height
            fm.top -= height
        }
    }

    private class Line(private val color: Int, private val height: Float) : LineBackgroundSpan {
        override fun drawBackground(
            canvas: Canvas, paint: Paint, left: Int, right: Int, top: Int, baseline: Int, bottom: Int,
            text: CharSequence, start: Int, end: Int, lineNumber: Int,
        ) {
            val line = Paint().apply { color = this@Line.color }
            val middle = (top + bottom) / 2f
            canvas.drawRect(left.toFloat(), middle, right.toFloat(), middle + height, line)
        }
    }
}
