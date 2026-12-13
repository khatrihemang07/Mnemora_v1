package com.hemang.mnemora.widget.tasksheet

import android.annotation.SuppressLint
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.view.MotionEvent
import android.view.View
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.quickadd.Ui

/**
 * The Task's checkbox, as the app's `TaskCheckbox`: a rounded square turned 45 degrees with an
 * upright tick, coloured by Priority or Overdue; grey with a cross when it is Won't do.
 */
@SuppressLint("ViewConstructor")
class DiamondView(private val ui: Ui) : View(ui.context) {
    private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val box = RectF()
    private val mark = Path()
    private var state = Checkbox(checked = false, wont = false, tone = "plain")

    fun bind(next: Checkbox, label: String) {
        state = next
        contentDescription = label
        invalidate()
    }

    override fun onDraw(canvas: Canvas) {
        val palette = ui.palette
        val (edge, fill) = when {
            state.wont -> palette.faint to palette.surface2
            state.checked -> palette.todo to palette.todo
            state.tone == "p1" -> palette.danger to palette.ringFill("p1")
            state.tone == "p2" -> palette.warning to palette.ringFill("p2")
            state.tone == "p3" -> palette.accent to palette.ringFill("p3")
            state.tone == "overdue" -> Palette.blend(palette.danger, palette.faint, 0.7f) to 0
            else -> palette.faint to 0
        }
        val cx = width / 2f
        val cy = height / 2f
        val half = ui.density * 9.5f
        box.set(cx - half, cy - half, cx + half, cy + half)
        canvas.save()
        canvas.rotate(45f, cx, cy)
        val radius = ui.density * 4f
        paint.style = Paint.Style.FILL
        paint.color = fill
        canvas.drawRoundRect(box, radius, radius, paint)
        paint.style = Paint.Style.STROKE
        paint.strokeWidth = ui.density * 1.6f
        paint.color = edge
        canvas.drawRoundRect(box, radius, radius, paint)
        canvas.restore()
        if (!state.checked) return
        paint.color = if (state.wont) palette.muted else palette.onTodo
        paint.strokeWidth = ui.density * 2f
        paint.strokeCap = Paint.Cap.ROUND
        mark.reset()
        val d = ui.density
        if (state.wont) {
            mark.moveTo(cx - 3.5f * d, cy - 3.5f * d)
            mark.lineTo(cx + 3.5f * d, cy + 3.5f * d)
            mark.moveTo(cx + 3.5f * d, cy - 3.5f * d)
            mark.lineTo(cx - 3.5f * d, cy + 3.5f * d)
        } else {
            mark.moveTo(cx - 4.5f * d, cy)
            mark.lineTo(cx - 1.5f * d, cy + 3f * d)
            mark.lineTo(cx + 4.5f * d, cy - 3f * d)
        }
        canvas.drawPath(mark, paint)
    }

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> animate().scaleX(0.85f).scaleY(0.85f).setDuration(80)
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> animate().scaleX(1f).scaleY(1f).setDuration(120)
        }
        return super.onTouchEvent(event)
    }
}
