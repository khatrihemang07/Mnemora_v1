package com.hemang.mnemora.widget.tasksheet

import android.appwidget.AppWidgetManager
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.view.Gravity
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.Toast as SystemToast
import androidx.activity.ComponentActivity
import androidx.annotation.RequiresApi
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.WidgetConfigStore
import com.hemang.mnemora.widget.WidgetRenderer
import com.hemang.mnemora.widget.WidgetTheme
import com.hemang.mnemora.widget.quickadd.Ui

/**
 * "Deleted ‹Task›  Undo" over the home screen once the Task sheet has gone. A window only as big
 * as the bar, so the home screen under it still takes touches; it needs no permission.
 */
@RequiresApi(31)
class UndoBarActivity : ComponentActivity() {
    private lateinit var session: SheetSession

    /** Undo was pressed: the bar stays until the Task is back. */
    private var undoing = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val taskId = intent.getStringExtra(EXTRA_TASK_ID)
        val message = intent.getStringExtra(EXTRA_MESSAGE)
        val undo = intent.getStringExtra(EXTRA_UNDO)
        if (taskId == null || message == null || undo == null) {
            finish()
            return
        }
        session = SheetSession(applicationContext, taskId)
        val widgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
        val config = WidgetConfigStore.get(this, widgetId)
        val look = WidgetTheme.resolve(config, WidgetConfigStore.appTheme(this), WidgetRenderer.phoneNight(this))
        val ui = Ui(this, Palette.from(this, look))
        val bar = ToastBar(ui) { if (!undoing) finish() }
        val holder = FrameLayout(this).apply {
            setPadding(ui.dp(12), ui.dp(8), ui.dp(12), ui.dp(8))
            addView(bar, FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT))
        }
        setContentView(holder)
        window.addFlags(WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL)
        window.clearFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND)
        window.setBackgroundDrawableResource(android.R.color.transparent)
        window.setLayout(MATCH_PARENT, WRAP_CONTENT)
        window.setGravity(Gravity.BOTTOM)
        window.attributes = window.attributes.apply { y = ui.dp(16) }
        bar.show(message) {
            undoing = true
            session.send(SheetAction.Undo(undo)) { result ->
                if (result !is SheetResult.Ok) {
                    val words = (result as? SheetResult.Failed)?.message ?: getString(R.string.widget_sheet_failed)
                    SystemToast.makeText(applicationContext, words, SystemToast.LENGTH_SHORT).show()
                }
                finish()
            }
        }
    }

    /** Another app or the home button: the bar does not wait behind it. */
    override fun onStop() {
        super.onStop()
        if (!isChangingConfigurations) finish()
    }

    override fun onDestroy() {
        if (::session.isInitialized) session.close()
        super.onDestroy()
    }

    override fun finish() {
        super.finish()
        @Suppress("DEPRECATION")
        overridePendingTransition(0, 0)
    }

    companion object {
        private const val EXTRA_TASK_ID = "task_id"
        private const val EXTRA_MESSAGE = "message"
        private const val EXTRA_UNDO = "undo"

        fun intent(context: Context, taskId: String, toast: Toast, widgetId: Int): Intent =
            Intent(context, UndoBarActivity::class.java)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK)
                .putExtra(EXTRA_TASK_ID, taskId)
                .putExtra(EXTRA_MESSAGE, toast.message)
                .putExtra(EXTRA_UNDO, toast.undo)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId)
    }
}
