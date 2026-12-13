package com.hemang.mnemora.widget.tasksheet

import org.junit.Assert.assertEquals
import org.junit.Test

class HoldRenewalTest {
    private var held: Boolean? = true
    private var holds = 0
    private val released = ArrayList<HoldScope>()
    private var timer: (() -> Unit)? = null

    private fun renewal(visible: Boolean = true) = HoldRenewal(
        hold = { _, answered ->
            holds++
            answered(held)
        },
        release = { released.add(it) },
        later = { next ->
            timer = next
            val cancel: () -> Unit = { if (timer === next) timer = null }
            cancel
        },
        visible = visible,
    )

    private fun tick() = timer?.let {
        timer = null
        it()
    }

    @Test
    fun bothPartsAreHeldAndRenewedWhileTheViewShows() {
        renewal().start()
        assertEquals(2, holds)
        tick()
        assertEquals(4, holds)
    }

    @Test
    fun aHiddenViewRenewsNothingUntilItShowsAgain() {
        val holding = renewal()
        holding.start()
        holding.pause()
        tick()
        assertEquals(2, holds)
        holding.resume()
        assertEquals(4, holds)
        tick()
        assertEquals(6, holds)
    }

    @Test
    fun aViewOpenedWhileHiddenWaitsToShow() {
        val holding = renewal(visible = false)
        holding.start()
        assertEquals(0, holds)
        holding.resume()
        assertEquals(2, holds)
    }

    @Test
    fun aFailedRenewalIsTriedAgainAndStillReleased() {
        held = null
        val holding = renewal()
        holding.start()
        tick()
        assertEquals(4, holds)
        holding.letGo()
        assertEquals(listOf(HoldScope.TITLE, HoldScope.NOTES), released)
    }

    @Test
    fun withSyncOffNothingIsRenewedButTheHoldsAreStillReleased() {
        held = false
        val holding = renewal()
        holding.start()
        tick()
        holding.pause()
        holding.resume()
        assertEquals(2, holds)
        holding.letGo()
        holding.letGo()
        assertEquals(listOf(HoldScope.TITLE, HoldScope.NOTES), released)
        assertEquals(null, timer)
    }
}
