package com.hemang.mnemora.widget.tasksheet

/** A Checklist tick to send, drawn against [baseNotes]. */
data class TickSend(val line: Int, val checked: Boolean, val baseNotes: String)

/** Ticks go one at a time, each based on the Notes the one before left, so none is dropped as stale. */
class TickQueue {
    private class Tick(val line: Int, val checked: Boolean)

    private var sent: Tick? = null
    private val waiting = ArrayList<Tick>()

    /** A tap on a box. The tick to send now, or null while another is out. */
    fun tap(line: Int, checked: Boolean, notes: String): TickSend? {
        // A box whose tick is still on its way has not been redrawn: this tap takes it back.
        val pending = waiting.lastOrNull { it.line == line } ?: sent?.takeIf { it.line == line }
        val tick = Tick(line, if (pending == null) checked else !pending.checked)
        if (sent != null) {
            waiting.add(tick)
            return null
        }
        return send(tick, notes)
    }

    /** The sent tick was answered with [notes]; null (failed or stale) drops what waited. */
    fun answered(notes: String?): TickSend? {
        sent = null
        if (notes == null) waiting.clear()
        if (notes == null || waiting.isEmpty()) return null
        return send(waiting.removeAt(0), notes)
    }

    private fun send(tick: Tick, notes: String): TickSend {
        sent = tick
        return TickSend(tick.line, tick.checked, notes)
    }
}
