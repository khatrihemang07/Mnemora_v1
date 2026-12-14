package com.hemang.mnemora.widget.quickadd

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class CardDockTest {
    @Test
    fun `laid out at the end, the card is shifted by how far the keyboard still has to go`() {
        val dock = CardDock(shown = 0)
        dock.target(0, sliding = false)
        // The keyboard will end 800 up: the card is laid out there and pushed back down to where it was.
        assertEquals(800f, dock.target(800, sliding = true), 0f)
        assertEquals(500f, dock.frame(300), 0f)
        assertEquals(100f, dock.frame(700), 0f)
        assertEquals(0f, dock.frame(800), 0f)
    }

    @Test
    fun `hiding the keyboard carries the card down by the same maths`() {
        val dock = CardDock(shown = 800)
        dock.target(800, sliding = false)
        assertEquals(-800f, dock.target(0, sliding = true), 0f)
        assertEquals(-500f, dock.frame(500), 0f)
        assertEquals(0f, dock.end(), 0f)
        assertEquals(0f, dock.frame(0), 0f)
    }

    @Test
    fun `an edge change with no animation does not move the card`() {
        val dock = CardDock(shown = 0)
        assertEquals(0f, dock.target(120, sliding = false), 0f)
        assertEquals(0f, dock.target(0, sliding = false), 0f)
    }

    @Test
    fun `the end of a slide lands the card on its layout with nothing left to shift`() {
        val dock = CardDock(shown = 0)
        dock.target(0, sliding = false)
        dock.target(800, sliding = true)
        dock.frame(790)
        assertEquals(0f, dock.end(), 0f)
        assertEquals(0f, dock.target(800, sliding = false), 0f)
    }

    @Test
    fun `a new target mid-slide keeps the card where it is drawn`() {
        val dock = CardDock(shown = 0)
        dock.target(0, sliding = false)
        dock.target(800, sliding = true)
        dock.frame(400)
        // The keyboard changes its mind (say a taller one): shown 400, now ending at 900.
        assertEquals(500f, dock.target(900, sliding = true), 0f)
    }

    @Test
    fun `an IME with no animation jumps the card once, with no shift`() {
        val dock = CardDock(shown = 0)
        val reveal = CardReveal()
        // Only the apply-insets jump arrives, never a frame.
        assertEquals(0f, dock.target(800, sliding = false), 0f)
        assertTrue(reveal.jumped(keyboardUp = true))
        assertEquals(0f, dock.target(800, sliding = false), 0f)
        assertFalse(reveal.jumped(keyboardUp = true))
    }

    @Test
    fun `the card shows once, on the first of the keyboard moving or the wait`() {
        val reveal = CardReveal()
        assertFalse(reveal.jumped(keyboardUp = false))
        assertTrue(reveal.reveal())
        assertFalse(reveal.reveal())
    }

    @Test
    fun `the first real insets seed the card, so a slide that arrives first shifts nothing`() {
        val dock = CardDock(shown = 0)
        // A recreate with the keyboard already coming: the first target is mid-slide, but unseeded.
        assertEquals(0f, dock.target(800, sliding = true), 0f)
        // Later targets in the slide keep the card where it is drawn.
        assertEquals(300f, dock.run { frame(500) }, 0f)
    }

    @Test
    fun `the end of a slide settles on the last target even with no insets to read`() {
        val dock = CardDock(shown = 0)
        dock.target(0, sliding = false)
        dock.target(800, sliding = true)
        dock.frame(300)
        assertEquals(0f, dock.end(), 0f)
        assertEquals(0f, dock.frame(800), 0f)
    }

    @Test
    fun `a card closed before it showed is never revealed afterwards`() {
        val reveal = CardReveal()
        reveal.cancel()
        assertFalse(reveal.reveal())
        assertFalse(reveal.jumped(keyboardUp = true))
    }
}
