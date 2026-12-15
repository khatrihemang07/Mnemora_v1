package com.hemang.mnemora.widget.quickadd

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class OpeningTest {
    @Test
    fun `the window starts as the widget's rectangle`() {
        val from = OpeningGeometry.from(left = 249, top = 699, right = 1021, bottom = 1494, width = 1080, height = 2340)!!
        assertEquals(772f / 1080f, from.scaleX, 0.0001f)
        assertEquals(795f / 2340f, from.scaleY, 0.0001f)
        assertEquals(249f, from.x, 0f)
        assertEquals(699f, from.y, 0f)
    }

    @Test
    fun `no bounds, or an empty rectangle, means no grow`() {
        assertNull(OpeningGeometry.from(0, 0, 0, 0, 1080, 2340))
        assertNull(OpeningGeometry.from(10, 10, 10, 50, 1080, 2340))
    }

    @Test
    fun `a rectangle as big as the screen is no grow either`() {
        assertNull(OpeningGeometry.from(0, 0, 1080, 2340, 1080, 2340))
    }

    @Test
    fun `the timings are the reference's`() {
        assertEquals(225L, OpeningGeometry.GROW_MS)
        assertEquals(90L, OpeningGeometry.CARD_AFTER_MS)
    }
}
