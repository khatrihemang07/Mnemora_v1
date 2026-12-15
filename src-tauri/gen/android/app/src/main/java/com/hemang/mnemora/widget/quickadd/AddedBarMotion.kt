package com.hemang.mnemora.widget.quickadd

/** The "Added to …" bar's motion, measured from the reference recording. Lengths dp, times ms. */
object BarMotion {
    const val BAR_DP = 48
    const val GAP_DP = 16

    /** How far the card lifts to make room: the bar and the gap above it. */
    const val LIFT_DP = BAR_DP + GAP_DP
    const val LIFT_MS = 300L
    const val FADE_IN_MS = 300L
    const val SCALE_FROM = 0.92f

    /** The first keystroke: the bar fades out, then, a beat later, the card drops back. */
    const val FADE_OUT_MS = 100L
    const val DROP_WAIT_MS = 150L
    const val DROP_AFTER_KEY_MS = FADE_OUT_MS + DROP_WAIT_MS
    const val DROP_MS = 300L

    /** The bar's scale at [progress] (0..1) of its fade in. */
    fun scale(progress: Float): Float = SCALE_FROM + (1f - SCALE_FROM) * progress

    /** The card's translationY in px at [progress] (0..1) of the lift: up is negative. */
    fun lift(progress: Float, density: Float): Float = -LIFT_DP * density * progress
}

/** What the activity does for a change in the bar's state. */
enum class BarStep { SHOW, UPDATE_TEXT, LEAVE, NOTHING }

/**
 * The bar's state: up after an add, gone on the first keystroke. A second add while it is up only
 * changes its text; there is no timer.
 */
class AddedBarState {
    private enum class Phase { HIDDEN, UP, LEAVING }

    private var phase = Phase.HIDDEN
    private var shut = false

    val isUp: Boolean get() = phase == Phase.UP

    /** A Task was added. */
    fun added(): BarStep = if (shut) BarStep.NOTHING else when (phase) {
        Phase.UP -> BarStep.UPDATE_TEXT
        Phase.HIDDEN, Phase.LEAVING -> BarStep.SHOW.also { phase = Phase.UP }
    }

    /** The title changed by the user's hand. */
    fun typed(): BarStep = if (phase == Phase.UP) BarStep.LEAVE.also { phase = Phase.LEAVING } else BarStep.NOTHING

    /** The card has dropped back. */
    fun dropped() {
        if (phase == Phase.LEAVING) phase = Phase.HIDDEN
    }

    /** The card began to close: a late reply must not lift it or show the bar. */
    fun shut() {
        shut = true
        phase = Phase.HIDDEN
    }

    /** The card closed or hid: nothing is left to animate. */
    fun closed() {
        phase = Phase.HIDDEN
    }
}
