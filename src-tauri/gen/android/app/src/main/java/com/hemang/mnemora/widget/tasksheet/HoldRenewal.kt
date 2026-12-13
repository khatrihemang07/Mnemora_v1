package com.hemang.mnemora.widget.tasksheet

/**
 * The editing holds of one opening of the Edit task view, as the app's `EditingHold`: renewed only
 * while the view shows, a failed call tried again at the next turn, and always released.
 */
class HoldRenewal(
    /** Takes or renews a hold; answers false with Sync off, null when the call failed. */
    private val hold: (HoldScope, answered: (Boolean?) -> Unit) -> Unit,
    private val release: (HoldScope) -> Unit,
    /** Runs `run` after the renewal interval, unless the returned function is called first. */
    private val later: (run: () -> Unit) -> (() -> Unit),
    private var visible: Boolean,
) {
    private var cancel: (() -> Unit)? = null
    private var syncOff = false
    private var over = false

    fun start() = renew()

    fun pause() {
        visible = false
        stopTimer()
    }

    fun resume() {
        if (visible) return
        visible = true
        renew()
    }

    fun letGo() {
        if (over) return
        over = true
        stopTimer()
        HoldScope.values().forEach(release)
    }

    private fun renew() {
        stopTimer()
        if (over || syncOff || !visible) return
        HoldScope.values().forEach { scope ->
            hold(scope) { held ->
                if (held == false) {
                    syncOff = true
                    stopTimer()
                }
            }
        }
        if (!syncOff) cancel = later { renew() }
    }

    private fun stopTimer() {
        cancel?.invoke()
        cancel = null
    }
}
