package com.hemang.mnemora.widget

import android.appwidget.AppWidgetHostView
import android.appwidget.AppWidgetManager
import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.Path
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.widget.FrameLayout
import android.widget.RemoteViews
import androidx.annotation.RequiresApi

/** The settings screen's live preview: the widget's own card, inert, over a backdrop of two soft hills. */
@RequiresApi(31)
class SetupPreview(context: Context, private val appWidgetId: Int, palette: Palette) : FrameLayout(context) {
    private var host: AppWidgetHostView? = null

    private val hills = Hills(context, palette)

    init {
        addView(hills, LayoutParams(MATCH_PARENT, MATCH_PARENT))
    }

    /** Colours the backdrop for the widget's look. */
    fun wear(palette: Palette) = hills.wear(palette)

    /** Puts [views] on the card. Collection items only inflate inside an AppWidgetHostView, as on the home screen. */
    fun show(views: RemoteViews) {
        val card = host ?: AppWidgetHostView(context).also { created ->
            val info = AppWidgetManager.getInstance(context).getAppWidgetInfo(appWidgetId)
            // The host needs the provider's info to build its remote context (else it logs an NPE).
            if (info != null) created.setAppWidget(appWidgetId, info)
            created.setPadding(0, 0, 0, 0)
            val dp = resources.displayMetrics.density
            val side = (SIDE_DP * dp).toInt()
            val end = (END_DP * dp).toInt()
            addView(created, LayoutParams(MATCH_PARENT, MATCH_PARENT).apply { setMargins(side, end, side, end) })
            // A preview is not interactive: a transparent layer swallows touches.
            addView(View(context).apply { isClickable = true }, LayoutParams(MATCH_PARENT, MATCH_PARENT))
            host = created
        }
        card.updateAppWidget(views)
    }

    private class Hills(context: Context, palette: Palette) : View(context) {
        private var base = 0
        private val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        private val path = Path()

        init {
            wear(palette)
        }

        fun wear(palette: Palette) {
            base = Palette.blend(palette.todo, palette.card, 0.22f)
            paint.color = Palette.blend(palette.todo, palette.card, 0.36f)
            invalidate()
        }

        override fun onDraw(canvas: Canvas) {
            val w = width.toFloat()
            val h = height.toFloat()
            canvas.drawColor(base)
            // Behind the card's top right, and again along its bottom left.
            path.reset()
            path.moveTo(0f, h * 0.22f)
            path.cubicTo(w * 0.22f, h * 0.34f, w * 0.48f, h * 0.02f, w * 0.72f, h * 0.03f)
            path.cubicTo(w * 0.86f, h * 0.04f, w * 0.94f, h * 0.12f, w, h * 0.14f)
            path.lineTo(w, h * 0.3f)
            path.lineTo(0f, h * 0.5f)
            path.close()
            canvas.drawPath(path, paint)
            path.reset()
            path.moveTo(0f, h * 0.86f)
            path.cubicTo(w * 0.2f, h * 0.83f, w * 0.34f, h * 0.9f, w * 0.46f, h)
            path.lineTo(0f, h)
            path.close()
            canvas.drawPath(path, paint)
        }
    }

    companion object {
        private const val SIDE_DP = 18
        private const val END_DP = 32
    }
}
