package com.hemang.mnemora.widget

import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.Context
import android.util.Log
import java.time.ZoneId

/**
 * The Todo widget's timed redraws, as framework jobs rather than alarms. vivo's freezer freezes
 * this app seconds after it finishes work and then deletes every alarm it owns (`dumpsys alarm`
 * lists them removed, Reason=frozen), and DATE_CHANGED is never delivered to a manifest receiver.
 * A job belongs to the system, so it survives both and starts the process when it runs. It needs
 * no permission. It is not exact: it runs at the first device wake after its time, and within about
 * half a minute of it while the screen is on.
 */
object WidgetJobs {
    private const val TAG = "TodoWidget"

    /** The redraw at the next local midnight. Stable, so arming it again replaces the pending one. */
    const val MIDNIGHT_ID = 4401

    /** Keeps the process running until the ticked rows' time is up, redrawing as each one goes. */
    const val EXPIRY_ID = 4402

    /** A redraw after the last ticked row's time, in case the process died while [EXPIRY_ID] waited. */
    const val BACKSTOP_ID = 4403

    /** A little after a row's end, so the clock has certainly passed it. */
    const val EXPIRY_SLACK_MS = 150L

    private const val BACKSTOP_DELAY_MS = 6_000L

    private fun scheduler(context: Context): JobScheduler =
        context.applicationContext.getSystemService(JobScheduler::class.java)

    private fun schedule(context: Context, id: Int, delayMs: Long) {
        val info = JobInfo.Builder(id, ComponentName(context.applicationContext, WidgetJobService::class.java))
            // No deadline (it would add nothing) and no constraints.
            .setMinimumLatency(delayMs.coerceAtLeast(0L))
            .build()
        if (scheduler(context).schedule(info) != JobScheduler.RESULT_SUCCESS) Log.w(TAG, "job $id not scheduled")
    }

    /** Redraw soon after the next local midnight. Called on every redraw, so a clock or zone change corrects it. */
    fun armMidnight(context: Context, zone: ZoneId) {
        schedule(context, MIDNIGHT_ID, Midnight.delayFrom(System.currentTimeMillis(), zone))
    }

    fun cancelMidnight(context: Context) = scheduler(context).cancel(MIDNIGHT_ID)

    /**
     * Starts the job that waits for the ticked rows to end. It has no delay on purpose: a job that
     * is running keeps the process out of the freezer, which a timer or an alarm cannot, and a job
     * with a delay would run up to half a minute late. It reads the ends itself (see
     * [WidgetJobService]), so a newer tick simply replaces it.
     */
    fun armExpiry(context: Context) {
        schedule(context, EXPIRY_ID, 0L)
        schedule(context, BACKSTOP_ID, BACKSTOP_DELAY_MS)
    }

    fun cancelExpiry(context: Context) {
        scheduler(context).cancel(EXPIRY_ID)
        scheduler(context).cancel(BACKSTOP_ID)
    }
}

/**
 * Runs the jobs above. The midnight job redraws every Todo widget (which re-arms it); the expiry job
 * waits in this running service and redraws as each ticked row's time ends, which removes the row.
 * Not exported; only the system can bind it.
 */
class WidgetJobService : JobService() {
    @Volatile
    private var waiter: Thread? = null

    override fun onStartJob(params: JobParameters): Boolean {
        val app = applicationContext
        if (params.jobId != WidgetJobs.EXPIRY_ID) {
            WidgetUpdater.redrawAsync(app) { jobFinished(params, false) }
            return true
        }
        waiter = Thread {
            try {
                while (true) {
                    val rows = TickedStore.all(app)
                    if (rows.isEmpty()) break
                    val now = System.currentTimeMillis()
                    val next = TickedRows.nextExpiry(rows, now)
                    if (next != null) Thread.sleep(next - now + WidgetJobs.EXPIRY_SLACK_MS)
                    WidgetUpdater.redrawNow(app)
                    // Every row was already over: that redraw took the last of them off.
                    if (next == null) break
                }
                jobFinished(params, false)
            } catch (e: InterruptedException) {
                // Stopped by the system or replaced by a newer job: nothing to do.
            }
        }.also { it.start() }
        return true
    }

    /** Never retried: the next redraw drops a stale row anyway, by its timestamp. */
    override fun onStopJob(params: JobParameters): Boolean {
        waiter?.interrupt()
        return false
    }
}
