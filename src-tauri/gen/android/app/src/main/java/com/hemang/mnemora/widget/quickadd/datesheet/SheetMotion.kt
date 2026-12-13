package com.hemang.mnemora.widget.quickadd.datesheet

import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToLong

/**
 * The finger rules of the app's phone Sheet (`sheet-drag.ts`, `sheet-motion.ts`) and the Date
 * sheet's opening height (`when-sheet.ts`). Positions are px: [State.v] is how much of the sheet
 * shows, [State.scroll] how far its content has scrolled once it is full. Speeds are px/ms,
 * positive going down.
 */
object SheetMotion {
    private const val PROJECT_MS = 160f
    private const val CLOSE_AT = 0.45f
    private const val BEGAN_AT_OPEN = 4f
    private const val MAX_OPEN = 0.9f

    data class Geometry(val openH: Float, val full: Float, val maxScroll: Float)

    data class State(val v: Float, val scroll: Float)

    enum class Stop { CLOSED, OPEN, FULL }

    /** One finger step: the sheet follows 1:1, the content takes what is left. */
    fun drag(s: State, dy: Float, g: Geometry): State {
        if (dy < 0) {
            val lift = min(-dy, max(0f, g.full - s.v))
            return State(s.v + lift, min(g.maxScroll, s.scroll - dy - lift))
        }
        val back = min(dy, s.scroll)
        return State(max(0f, s.v - (dy - back)), s.scroll - back)
    }

    /**
     * The sheet raised, and past full scrolled, until the content from [top] to [bottom] shows
     * between [headH] pinned on top and [footerH] at the bottom. A stretch too tall keeps its top.
     */
    fun reveal(s: State, top: Float, bottom: Float, headH: Float, footerH: Float, g: Geometry): State {
        val hidden = max(0f, bottom - s.scroll - (s.v - footerH))
        val v = s.v + min(hidden, max(0f, g.full - s.v))
        val scroll = min(max(s.scroll, bottom - (v - footerH)), top - headH)
        return State(v, max(0f, min(g.maxScroll, scroll)))
    }

    /**
     * Where a released sheet settles, or null when the content carries its own momentum. Only a
     * gesture that began at or below the opening height can close.
     */
    fun release(v: Float, scroll: Float, velocity: Float, startV: Float, g: Geometry): Stop? {
        if (scroll > 0) return null
        val projected = v - velocity * PROJECT_MS
        if (startV <= g.openH + BEGAN_AT_OPEN && projected <= g.openH * CLOSE_AT) return Stop.CLOSED
        if (projected <= g.openH) return Stop.OPEN
        return if (projected - g.openH < g.full - projected) Stop.OPEN else Stop.FULL
    }

    fun height(stop: Stop, g: Geometry): Float = when (stop) {
        Stop.CLOSED -> 0f
        Stop.OPEN -> g.openH
        Stop.FULL -> g.full
    }

    /** How long a settle of [distance] px takes. */
    fun settleMs(distance: Float, density: Float): Long =
        (160f + abs(distance / density) * 0.2f).coerceIn(180f, 280f).roundToLong()

    /** The sheet's top through the bottom of the chosen week, plus the footer and a little air; at most 90%. */
    fun dateOpenHeight(viewportH: Float, weekBottom: Float, footerH: Float, air: Float): Float =
        min(weekBottom + footerH + air, MAX_OPEN * viewportH)

    /**
     * Whether the Date sheet's height is worked out again: the quick rows above the calendar went
     * from [shownRows] to [rows], and the calendar keeps its room. A Repeat never moves the sheet.
     */
    fun dateResizes(shownRows: Int, rows: Int, byRepeat: Boolean): Boolean = !byRepeat && rows != shownRows
}
