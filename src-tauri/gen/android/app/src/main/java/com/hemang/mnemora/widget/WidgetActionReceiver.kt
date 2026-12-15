package com.hemang.mnemora.widget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.os.Build
import android.util.Log
import com.hemang.mnemora.MainActivity
import com.hemang.mnemora.widget.quickadd.QuickAddActivity
import com.hemang.mnemora.widget.quickadd.RescheduleActivity
import com.hemang.mnemora.widget.tasksheet.TaskSheetActivity
import java.util.concurrent.Executors

/**
 * Taps on the Todo widget: a row's diamond ticks, the rest of it opens the Task sheet over home,
 * the header's view name opens the view picker, the + opens Quick add and the Overdue heading's
 * Reschedule opens the Date sheet. Not exported;
 * only this app's own PendingIntents reach it. The work runs off the main thread under `goAsync`.
 */
class WidgetActionReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action == ACTION_PICK) {
            // Straight away, on the main thread: the launcher's tap is what allows the start.
            val widgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
            context.startQuietly(ViewPickerActivity.intent(context, widgetId))
            return
        }
        // Only Android 12+ draws a Todo widget, so only there can its + be tapped.
        if (intent.action == ACTION_ADD && Build.VERSION.SDK_INT >= 31) {
            val widgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
            val view = intent.getStringExtra(EXTRA_VIEW) ?: return
            // The launcher's source bounds ride along: the card's window grows from them.
            context.startQuietly(QuickAddActivity.intent(context, view, widgetId).also { it.sourceBounds = intent.sourceBounds })
            return
        }
        if (intent.action != ACTION_ROW) return
        // A row (not its diamond) opens the Task sheet over home, straight away for the same reason.
        val taskId = intent.getStringExtra(EXTRA_TASK_ID)
        if (intent.getStringExtra(EXTRA_KIND) == KIND_SHEET && taskId != null && Build.VERSION.SDK_INT >= 31) {
            val widgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
            context.startQuietly(TaskSheetActivity.intent(context, taskId, widgetId))
            return
        }
        // The red "Reschedule" on the Overdue heading opens the Date sheet over home, in the same way.
        // Never reaches row(): below Android 12 there is no such widget, and nothing is done.
        if (intent.getStringExtra(EXTRA_KIND) == KIND_RESCHEDULE) {
            if (Build.VERSION.SDK_INT >= 31) {
                val widgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
                context.startQuietly(RescheduleActivity.intent(context, widgetId))
            }
            return
        }
        val app = context.applicationContext
        val pending = goAsync()
        executor.execute {
            try {
                row(app, intent)
            } catch (e: Throwable) {
                Log.w(TAG, "widget action failed", e)
            } finally {
                pending.finish()
            }
        }
    }

    private fun row(context: Context, intent: Intent) {
        when (intent.getStringExtra(EXTRA_KIND)) {
            // The steps dialog's answer: tickSteps says which of its two completing choices was taken.
            KIND_COMPLETE -> {
                val id = intent.getStringExtra(EXTRA_TASK_ID) ?: return
                WidgetActions.complete(context, id, intent.getBooleanExtra(EXTRA_TICK_STEPS, false))
            }
            KIND_TICK -> {
                val id = intent.getStringExtra(EXTRA_TASK_ID) ?: return
                val reply = WidgetActions.complete(context, id, null)
                if (reply is TickReply.OpenSteps) {
                    val widgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
                    context.startQuietly(StepsDialogActivity.intent(context, reply, widgetId))
                }
            }
            // A heading or the "+N more" line opens the app on the widget's view.
            KIND_OPEN -> {
                val link = intent.getStringExtra(EXTRA_LINK)
                val open = if (link != null && WidgetLinks.isLink(link)) {
                    WidgetLinks.intent(context, link)
                } else {
                    Intent(context, MainActivity::class.java)
                        .setAction(Intent.ACTION_MAIN)
                        .addCategory(Intent.CATEGORY_LAUNCHER)
                }
                context.startActivity(open.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            }
        }
    }

    companion object {
        private const val TAG = "TodoWidget"
        const val ACTION_ROW = "com.hemang.mnemora.widget.ROW"
        private const val ACTION_PICK = "com.hemang.mnemora.widget.PICK_VIEW"
        private const val ACTION_ADD = "com.hemang.mnemora.widget.QUICK_ADD"
        private const val EXTRA_VIEW = "view"
        const val EXTRA_KIND = "kind"
        const val EXTRA_TASK_ID = "task_id"
        const val EXTRA_LINK = "link"
        const val KIND_TICK = "tick"
        const val KIND_OPEN = "open"
        const val KIND_SHEET = "sheet"
        const val KIND_RESCHEDULE = "reschedule"
        const val KIND_COMPLETE = "complete"
        /** A line that does nothing: a heading, or a row already ticked. */
        const val KIND_NONE = "none"
        const val EXTRA_TICK_STEPS = "tick_steps"

        /** The header's view name of the widget [appWidgetId]: opens the view picker. */
        fun pickView(context: Context, appWidgetId: Int): PendingIntent {
            val intent = Intent(context, WidgetActionReceiver::class.java)
                .setAction(ACTION_PICK)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, appWidgetId)
            // The widget id is the request code: each widget gets its own PendingIntent.
            return PendingIntent.getBroadcast(
                context, appWidgetId, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
        }

        /**
         * The + of the widget [appWidgetId], showing [view]: opens Quick add. Through this receiver,
         * so the window can be grown from the source bounds the launcher sends along (see [QuickAddActivity]) instead of the launcher's own zoom.
         */
        fun quickAdd(context: Context, view: String, appWidgetId: Int): PendingIntent {
            val intent = Intent(context, WidgetActionReceiver::class.java)
                .setAction(ACTION_ADD)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, appWidgetId)
                .putExtra(EXTRA_VIEW, view)
            return PendingIntent.getBroadcast(
                context, appWidgetId, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
        }

        /** The broadcast that completes a Task with the answer to its open steps. Explicit, so only this app's receiver gets it. */
        fun complete(context: Context, taskId: String, tickSteps: Boolean): Intent =
            Intent(context, WidgetActionReceiver::class.java)
                .setAction(ACTION_ROW)
                .putExtra(EXTRA_KIND, KIND_COMPLETE)
                .putExtra(EXTRA_TASK_ID, taskId)
                .putExtra(EXTRA_TICK_STEPS, tickSteps)

        private val executor = Executors.newSingleThreadExecutor()
    }
}
