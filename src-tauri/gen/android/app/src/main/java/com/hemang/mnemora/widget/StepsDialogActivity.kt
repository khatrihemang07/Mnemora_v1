package com.hemang.mnemora.widget

import android.appwidget.AppWidgetManager
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.graphics.Color
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.LinearLayout
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.annotation.RequiresApi
import com.hemang.mnemora.R

/**
 * "N steps are still open": the question a tick asks when the Task's notes hold unticked Checklist
 * items, as a translucent dialog over the home screen, dressed in the tapped widget's theme. The
 * choices are the app's: Tick all and complete, Complete, Cancel (which changes nothing).
 */
@RequiresApi(31)
class StepsDialogActivity : ComponentActivity() {
    private var scrim: View? = null
    private var card: View? = null
    private var busy = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val taskId = intent.getStringExtra(EXTRA_TASK_ID)
        val title = intent.getStringExtra(EXTRA_TITLE).orEmpty()
        val count = intent.getIntExtra(EXTRA_COUNT, 0)
        if (taskId == null || count <= 0) {
            finish()
            return
        }
        val widgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
        val config = WidgetConfigStore.get(this, widgetId)
        val look = WidgetTheme.resolve(config, WidgetConfigStore.appTheme(this), WidgetRenderer.phoneNight(this))
        val palette = Palette.from(this, look)
        DialogWindow.edgeToEdge(window)
        onBackPressedDispatcher.addCallback(
            this,
            object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() = close()
            },
        )

        val views = DialogViews(this, palette)
        val card = views.card(CORNER_DP, palette.background).apply {
            setPadding(views.dp(20), views.dp(20), views.dp(20), views.dp(12))
        }
        val heading = if (count == 1) getString(R.string.widget_steps_one) else getString(R.string.widget_steps_many, count)
        card.addView(views.text(heading, 18f, palette.ink, bold = true))
        card.addView(
            views.text(getString(R.string.widget_steps_line, title), 13f, palette.muted)
                .apply { setPadding(0, views.dp(6), 0, views.dp(14)) },
        )
        fun action(label: Int, run: () -> Unit) = views.text(getString(label), 13.5f, palette.todo, bold = true).apply {
            setPadding(views.dp(10), views.dp(10), views.dp(10), views.dp(10))
            gravity = Gravity.END
            isClickable = true
            setOnClickListener { run() }
        }
        card.addView(action(R.string.widget_steps_tick_all) { answer(taskId, true) }, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        card.addView(action(R.string.widget_steps_complete) { answer(taskId, false) }, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        card.addView(action(R.string.widget_steps_cancel) { close() }, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))

        val scrim = View(this).apply { setBackgroundColor(Palette.withAlpha(Color.BLACK, DialogMotion.DIM)) }
        val root = FrameLayout(this)
        root.addView(scrim, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        root.addView(card, FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, Gravity.CENTER).apply {
            marginStart = views.dp(20)
            marginEnd = views.dp(20)
        })
        // A tap outside the card is Cancel.
        scrim.setOnClickListener { close() }
        setContentView(root)
        this.scrim = scrim
        this.card = card
        if (savedInstanceState == null) DialogMotion.enter(scrim, card)
    }

    private fun close() {
        val dim = scrim
        val shown = card
        if (dim == null || shown == null) leave() else DialogMotion.leave(dim, shown) { leave() }
    }

    private fun leave() {
        finish()
        @Suppress("DEPRECATION")
        overridePendingTransition(0, 0)
    }

    /**
     * Strikes the row at once, then hands the answer to the receiver and closes. The write must not
     * run here: once this activity is gone the process is cached and its threads are held back for
     * seconds, while a receiver's `goAsync` keeps it running (a tick from the dialog took 3.4 s that
     * way).
     */
    private fun answer(taskId: String, tickSteps: Boolean) {
        if (busy) return
        busy = true
        WidgetActions.mark(applicationContext, taskId, tickSteps)
        applicationContext.sendBroadcast(WidgetActionReceiver.complete(this, taskId, tickSteps))
        close()
    }

    companion object {
        private const val CORNER_DP = 24
        private const val EXTRA_TASK_ID = "task_id"
        private const val EXTRA_TITLE = "title"
        private const val EXTRA_COUNT = "count"

        fun intent(context: Context, question: TickReply.OpenSteps, widgetId: Int): Intent =
            Intent(context, StepsDialogActivity::class.java)
                // Never bring forward a question left open for another Task.
                .addFlags(Intent.FLAG_ACTIVITY_CLEAR_TASK)
                .putExtra(EXTRA_TASK_ID, question.taskId)
                .putExtra(EXTRA_TITLE, question.title)
                .putExtra(EXTRA_COUNT, question.count)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId)
    }
}
