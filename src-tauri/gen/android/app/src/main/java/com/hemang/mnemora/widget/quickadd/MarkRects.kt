package com.hemang.mnemora.widget.quickadd

/** What [markRects] needs to know about a laid-out text, so the maths runs without a `Layout`. */
interface MarkLines {
    fun lineForOffset(offset: Int): Int
    fun lineStart(line: Int): Int
    fun lineEnd(line: Int): Int

    /** Left edge of the glyph at [offset] on [line] (left-to-right text). */
    fun horizontal(line: Int, offset: Int): Float

    /** Right edge of the line's glyphs (a wrapped line's trailing space is not counted). */
    fun lineRight(line: Int): Float
    fun lineTop(line: Int): Float
    fun lineBottom(line: Int): Float
}

/** One filled box of a marked phrase: the part of it on a single line. */
data class MarkRect(val left: Float, val top: Float, val right: Float, val bottom: Float)

/**
 * The boxes behind the marked range [start, end) of [text]: one per line the range touches, each
 * covering only that line's letters (trailing white space at a wrap is left out).
 */
fun markRects(text: CharSequence, start: Int, end: Int, lines: MarkLines): List<MarkRect> {
    if (start >= end) return emptyList()
    val out = ArrayList<MarkRect>()
    val last = lines.lineForOffset(end - 1)
    for (line in lines.lineForOffset(start)..last) {
        val from = maxOf(start, lines.lineStart(line))
        val lineEnd = minOf(end, lines.lineEnd(line))
        var to = lineEnd
        while (to > from && text[to - 1].isWhitespace()) to--
        if (to <= from) continue
        val left = lines.horizontal(line, from)
        val right = if (to == lines.lineEnd(line)) lines.lineRight(line) else lines.horizontal(line, to)
        out += MarkRect(left, lines.lineTop(line), right, lines.lineBottom(line))
    }
    return out
}
