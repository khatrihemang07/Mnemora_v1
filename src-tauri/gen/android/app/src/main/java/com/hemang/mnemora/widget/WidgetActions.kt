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
     * Ticks the Task [id]. [tickSteps] answers its open steps (null asks first). The row is struck
     * before the write when nothing can stop it ([TickedRows.toStrike]); otherwise nothing is kept
     * until the write says it is done. Either way every Todo widget is redrawn afterwards with the
     * row where it was, for [TickedRows.DURATION_MS].
     */
    fun complete(context: Context, id: String, tickSteps: Boolean?): TickReply {
        // A second tap on a row that is not redrawn yet: a repeating Task must not be done twice.
        if (TickedRows.isDone(TickedStore.all(context), id, System.currentTimeMillis())) return TickReply.Completed
        return strikeAround(context, id, tickSteps) {
            ReplyParser.parseTick(
                WidgetBridge.call(context, WidgetRequests.complete(id, tickSteps, System.currentTimeMillis(), ZoneId.systemDefault())),
            )
        }
    }

    /**
     * Strikes the row of [id] around [write], which completes the Task: the tick's own request, or
     * the Task sheet's.
     */
    fun strikeAround(context: Context, id: String, tickSteps: Boolean?, write: () -> TickReply): TickReply {
        val now = System.currentTimeMillis()
        // The open-steps dialog may already have struck it.
        var rows = TickedRows.live(TickedStore.all(context), id, now)
        var struck = rows.isNotEmpty()
        if (!struck) {
            // Read where the row is before the database lets it go. A row that is sure to go is kept
            // before the write: the app's own change signal may redraw while the write is still going.
            rows = capture(context, id, now) { SnapshotCache.get(it) ?: read(context, it, now) }
            val ahead = TickedRows.toStrike(rows, tickSteps, now)
            struck = ahead.isNotEmpty()
            strike(context, ahead)
        }
        val reply = write()
        if (reply != TickReply.Completed) {
            // Nothing was done: take the strike back and show what is true now.
            TickedStore.remove(context, id)
            WidgetUpdater.redrawNow(context)
            return reply
        }
        // A row that had to wait for the answer starts its time now, however long the write took.
        val answeredAt = System.currentTimeMillis()
        val done = rows.map { (if (struck) it else it.startedAt(answeredAt)).copy(done = true) }
        TickedStore.put(context, done)
        WidgetUpdater.redrawNow(context)
        lightTick(context)
        // And counts it from when it is drawn struck.
        if (!struck) {
            val drawnAt = System.currentTimeMillis()
            TickedStore.put(context, done.map { it.startedAt(drawnAt) })
        }
        WidgetJobs.armExpiry(context)
        return reply
    }

    /**
     * Strikes the row the moment the open-steps dialog is answered, from what was last drawn: no
     * database, so it is safe on the main thread. [complete] writes, and takes it back if it cannot.
     */
    fun mark(context: Context, id: String, tickSteps: Boolean) {
        val now = System.currentTimeMillis()
        val rows = capture(context, id, now) { SnapshotCache.get(it) }
        strike(context, TickedRows.toStrike(rows, tickSteps, now))
    }

    private fun strike(context: Context, rows: List<TickedRow>) {
        if (rows.isEmpty()) return
        TickedStore.put(context, rows)
        // Armed before the write too: a process that dies now must not leave the row struck.
        WidgetJobs.armExpiry(context)
        WidgetUpdater.drawCached(context, rows.map { it.view }.toSet())
    }

    private fun read(context: Context, view: String, now: Long): Snapshot? {
        val reply = ReplyParser.parse(
            WidgetBridge.call(context, WidgetRequests.snapshot(view, now, ZoneId.systemDefault())),
        )
        return (reply as? Reply.Ok)?.snapshot?.also { SnapshotCache.put(it) }
    }

    /** The row of [id] in each view a widget shows, as [snapshotOf] that view has it. */
    private fun capture(context: Context, id: String, now: Long, snapshotOf: (String) -> Snapshot?): List<TickedRow> {
        val widgets = AppWidgetManager.getInstance(context)
            .getAppWidgetIds(ComponentName(context, TodoWidgetProvider::class.java))
        val ticked = TickedStore.all(context)
        return widgets.map { WidgetConfigStore.get(context, it).view }.distinct().mapNotNull { view ->
            snapshotOf(view)?.let { TickedRows.capture(TickedRows.merge(it, ticked, now), id, now) }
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
