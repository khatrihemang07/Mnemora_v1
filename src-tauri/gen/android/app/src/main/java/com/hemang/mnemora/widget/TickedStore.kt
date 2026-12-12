package com.hemang.mnemora.widget

import android.content.Context

/** Keeps the ticked rows ([TickedRows]) across processes: the tick, the draw and the expiry job may differ. */
object TickedStore {
    private const val FILE = "todo_widget_ticked"
    private const val KEY = "rows"

    private fun prefs(context: Context) =
        context.applicationContext.getSharedPreferences(FILE, Context.MODE_PRIVATE)

    @Synchronized
    fun all(context: Context): List<TickedRow> = TickedRows.fromJson(prefs(context).getString(KEY, null))

    @Synchronized
    private fun save(context: Context, rows: List<TickedRow>) {
        val edit = prefs(context).edit()
        if (rows.isEmpty()) edit.remove(KEY) else edit.putString(KEY, TickedRows.toJson(rows))
        edit.apply()
    }

    /** Adds rows, replacing any for the same Task in the same view. */
    @Synchronized
    fun put(context: Context, rows: List<TickedRow>) {
        val replaced = rows.map { it.view to it.row.id }.toSet()
        save(context, all(context).filter { (it.view to it.row.id) !in replaced } + rows)
    }

    /** Forgets a Task's rows: the tick did not happen. */
    @Synchronized
    fun remove(context: Context, taskId: String) = save(context, all(context).filter { it.row.id != taskId })

    /** Drops the rows whose time is up, so a title does not outlive its row. */
    @Synchronized
    fun settle(context: Context, now: Long) {
        val rows = all(context)
        val live = rows.filter { TickedRows.isShown(it.until, now) }
        if (live.size != rows.size) save(context, live)
    }
}
