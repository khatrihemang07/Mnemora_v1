package com.hemang.mnemora.widget.quickadd

import org.junit.Assert.assertEquals
import org.junit.Test

/** A fixed-width fake layout: 10 px a letter, lines break after the given offsets. */
private class Fake(private val text: String, private val breaks: List<Int>) : MarkLines {
    private val starts = listOf(0) + breaks
    private fun ends() = breaks + text.length
    override fun lineForOffset(offset: Int) = starts.indexOfLast { it <= offset }
    override fun lineStart(line: Int) = starts[line]
    override fun lineEnd(line: Int) = ends()[line]
    override fun horizontal(line: Int, offset: Int) = (offset - starts[line]) * 10f
    // The trailing space at a wrap is not part of the line's right edge.
    override fun lineRight(line: Int): Float {
        var e = ends()[line]
        while (e > starts[line] && text[e - 1] == ' ') e--
        return (e - starts[line]) * 10f
    }
    override fun lineTop(line: Int) = line * 20f
    override fun lineBottom(line: Int) = line * 20f + 20f
}

class MarkRectsTest {
    @Test
    fun oneLinePhraseIsOneBox() {
        val t = "buy milk tomorrow"
        assertEquals(listOf(MarkRect(90f, 0f, 170f, 20f)), markRects(t, 9, 17, Fake(t, emptyList())))
    }

    @Test
    fun wrappedPhraseGetsOneTightBoxPerLine() {
        // "call me next month": line 1 "call me next " (13), line 2 "month".
        val t = "call me next month"
        val r = markRects(t, 8, 18, Fake(t, listOf(13)))
        assertEquals(listOf(MarkRect(80f, 0f, 120f, 20f), MarkRect(0f, 20f, 50f, 40f)), r)
    }

    @Test
    fun rangeInsideOneLineEndsAtItsLastLetter() {
        val t = "a bc d"
        assertEquals(listOf(MarkRect(20f, 0f, 40f, 20f)), markRects(t, 2, 4, Fake(t, emptyList())))
    }
}
