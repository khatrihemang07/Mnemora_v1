package com.hemang.mnemora.widget

import android.appwidget.AppWidgetManager
import android.content.ComponentName
import android.content.Context
import android.os.Build
import android.os.VibrationAttributes
import android.os.VibrationEffect
import android.os.Vibrator
import android.os.VibratorManager
import android.util.Log
import java.time.ZoneId

/**
 * What a tap on the Todo widget does to Tasks: tick. Blocking, so callers run it off the main
 * thread (the receiver's `goAsync`).
 */
object WidgetActions {
    private const val TAG = "TodoWidget"

    /**
     * Ticks the Task [id]. [tickSteps] answers its open steps (null asks first). A completion plays
     * the light haptic and redraws every Todo widget with the row struck through where it was, for
     * [TickedRows.DURATION_MS].
     */
    fun complete(context: Context, id: String, tickSteps: Boolean?): TickReply {
        val now = System.currentTimeMillis()
        // A second tap on a row that is not redrawn yet: a repeating Task must not be done twice.
        if (TickedStore.all(context).any { it.row.id == id && TickedRows.isShown(it.until, now) }) {
            return TickReply.Completed
        }
        // Read where the row is before the database lets it go, and keep it before the write: the
        // app's own change signal may redraw while the write is still going.
        val rows = capture(context, id, now)
        TickedStore.put(context, rows.map { it.startedAt(now, TickedRows.DIALOG_GRACE_MS) })
        val reply = ReplyParser.parseTick(
            WidgetBridge.call(context, WidgetRequests.complete(id, tickSteps, now, ZoneId.systemDefault())),
        )
        if (reply == TickReply.Completed) {
            WidgetUpdater.redrawNow(context)
            lightTick(context)
            // The time runs from when the row was drawn struck: the read and the draw take a second
            // or so. An answer from the dialog also waits for the launcher to come back.
            val grace = if (tickSteps != null) TickedRows.DIALOG_GRACE_MS else 0L
            val drawnAt = System.currentTimeMillis()
            TickedStore.put(context, rows.map { it.startedAt(drawnAt, grace) })
            WidgetJobs.armExpiry(context)
        } else {
            // Nothing was done: show what is true now.
            TickedStore.remove(context, id)
            WidgetUpdater.redrawNow(context)
        }
        return reply
    }

    /** The row of [id] in each view a widget shows, as that view stands now. */
    private fun capture(context: Context, id: String, now: Long): List<TickedRow> {
        val widgets = AppWidgetManager.getInstance(context)
            .getAppWidgetIds(ComponentName(context, TodoWidgetProvider::class.java))
        val ticked = TickedStore.all(context)
        return widgets.map { WidgetConfigStore.get(context, it).view }.distinct().mapNotNull { view ->
            val reply = ReplyParser.parse(
                WidgetBridge.call(context, WidgetRequests.snapshot(view, now, ZoneId.systemDefault())),
            )
            (reply as? Reply.Ok)?.let { TickedRows.capture(TickedRows.merge(it.snapshot, ticked, now), id, now) }
        }
    }

    /** A light tick, as in the app. Never fails: a haptic is not worth an error. */
    private fun lightTick(context: Context) {
        try {
            val vibrator: Vibrator = if (Build.VERSION.SDK_INT >= 31) {
                context.getSystemService(VibratorManager::class.java).defaultVibrator
            } else {
                @Suppress("DEPRECATION")
                context.getSystemService(Context.VIBRATOR_SERVICE) as Vibrator
            }
            val effect = VibrationEffect.createPredefined(VibrationEffect.EFFECT_TICK)
            if (Build.VERSION.SDK_INT >= 33) {
                // A receiver is a background process: the system drops touch-usage vibrations from one
                // ("ignored_background"), but lets notification-class feedback through.
                vibrator.vibrate(effect, VibrationAttributes.createForUsage(VibrationAttributes.USAGE_NOTIFICATION))
            } else {
                @Suppress("DEPRECATION")
                vibrator.vibrate(
                    effect,
                    android.media.AudioAttributes.Builder()
                        .setUsage(android.media.AudioAttributes.USAGE_NOTIFICATION)
                        .build(),
                )
            }
        } catch (e: Exception) {
            Log.w(TAG, "haptic failed", e)
        }
    }
}
