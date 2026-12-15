package com.hemang.mnemora.widget.quickadd

import android.content.Context
import android.graphics.Canvas
import android.graphics.CornerPathEffect
import android.graphics.Paint
import android.graphics.Path
import android.text.Layout
import android.text.Spanned
import android.text.style.ForegroundColorSpan
import android.view.KeyEvent
import android.widget.EditText

/**
 * The Quick add title field. It paints a solid, slightly rounded fill behind the words Rust
 * recognised and sets them in a light colour, as the app's Capture box does, but only while the
 * marks belong to exactly the text on screen, so the fill never sits on the wrong letters.
 */
class CaptureEditText(context: Context) : EditText(context) {
    private var marks: List<TextSpan> = emptyList()
    private var marksFor: String = ""
    private val path = Path()
    private var markInk = 0
    // Nullable: the framework changes the text before this class's fields are set.
    private var lit: List<ForegroundColorSpan>? = null
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
        pathEffect = CornerPathEffect(4f * resources.displayMetrics.density)
    }

    /** Called when the caret or selection moves (the `#` suggestions follow the caret). */
    var onCaretMoved: (() -> Unit)? = null

    /**
     * Called for Back while the keyboard is up, before the keyboard takes it to hide itself: an open
     * menu closes first. Returns whether it handled the key.
     */
    var onBack: (() -> Boolean)? = null

    /** The marked words get a [fill] behind them and [ink] letters. */
    fun setHighlight(fill: Int, ink: Int) {
        paint.color = fill
        markInk = ink
    }

    /** Marks [spans] of [text]; they show only while the field still holds [text]. */
    fun setMarks(spans: List<TextSpan>, text: String) {
        marks = spans
        marksFor = text
        paintInk()
        invalidate()
    }

    /** The marked ranges take the light letters; anything left from an earlier mark is cleared. */
    private fun paintInk() {
        val editable = text ?: return
        lit?.forEach { editable.removeSpan(it) }
        lit = if (markInk == 0 || editable.toString() != marksFor) {
            emptyList()
        } else {
            marks.filter { it.start < it.end && it.end <= editable.length }.map {
                ForegroundColorSpan(markInk).also { span ->
                    editable.setSpan(span, it.start, it.end, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE)
                }
            }
        }
    }

    // A changed text is no longer what the marks were read from: the letters go back to plain.
    override fun onTextChanged(text: CharSequence?, start: Int, lengthBefore: Int, lengthAfter: Int) {
        super.onTextChanged(text, start, lengthBefore, lengthAfter)
        val old = lit ?: return
        if (old.isNotEmpty()) {
            (this.text)?.let { e -> old.forEach { e.removeSpan(it) } }
            lit = emptyList()
        }
    }

    /** The character under the point, or null past the end of its line. */
    fun offsetUnder(x: Float, y: Float): Int? {
        val l = layout ?: return null
        val across = x - totalPaddingLeft + scrollX
        val line = l.getLineForVertical((y - totalPaddingTop + scrollY).toInt())
        if (across < l.getLineLeft(line) || across > l.getLineRight(line)) return null
        val nearest = l.getOffsetForHorizontal(line, across)
        return if (l.getPrimaryHorizontal(nearest) > across) maxOf(0, nearest - 1) else nearest
    }

    override fun onKeyPreIme(keyCode: Int, event: KeyEvent): Boolean {
        if (keyCode == KeyEvent.KEYCODE_BACK && event.action == KeyEvent.ACTION_UP && !event.isCanceled) {
            if (onBack?.invoke() == true) return true
        }
        return super.onKeyPreIme(keyCode, event)
    }

    override fun onSelectionChanged(selStart: Int, selEnd: Int) {
        super.onSelectionChanged(selStart, selEnd)
        onCaretMoved?.invoke()
    }

    private fun lines(l: Layout) = object : MarkLines {
        override fun lineForOffset(offset: Int) = l.getLineForOffset(offset)
        override fun lineStart(line: Int) = l.getLineStart(line)
        override fun lineEnd(line: Int) = l.getLineEnd(line)
        override fun horizontal(line: Int, offset: Int) = l.getPrimaryHorizontal(offset)
        override fun lineRight(line: Int) = l.getLineRight(line)
        override fun lineTop(line: Int) = l.getLineTop(line).toFloat()
        override fun lineBottom(line: Int) = l.getLineBottom(line).toFloat()
    }

    override fun onDraw(canvas: Canvas) {
        val l = layout
        if (l != null && marks.isNotEmpty() && text.toString() == marksFor) {
            canvas.save()
            canvas.translate(compoundPaddingLeft.toFloat(), extendedPaddingTop.toFloat())
            for (m in marks) {
                if (m.start < m.end && m.end <= text.length) {
                    for (r in markRects(text, m.start, m.end, lines(l))) {
                        path.rewind()
                        path.addRect(r.left, r.top, r.right, r.bottom, Path.Direction.CW)
                        canvas.drawPath(path, paint)
                    }
                }
            }
            canvas.restore()
        }
        super.onDraw(canvas)
    }
}
