package com.hemang.mnemora.widget.tasksheet

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class MarkdownRunsTest {
    private fun text(s: String) = Inline.Text(s, null)
    private fun p(vararg c: Inline) = Block.Paragraph(c.toList())
    private fun RichText.of(span: Span) = text.substring(span.start, span.end)

    @Test
    fun inlineMarksBecomeSpansOverPlainText() {
        val rich = MarkdownRuns.inline(
            listOf(text("see "), Inline.Strong(listOf(text("this "), Inline.Em(listOf(text("now"))))), Inline.Link("https://a.example", listOf(text("here")))),
        )
        assertEquals("see this nowhere", rich.text)
        assertEquals("this now", rich.of(rich.spans.first { it.style == Style.Bold }))
        assertEquals("now", rich.of(rich.spans.first { it.style == Style.Italic }))
        assertEquals("here", rich.of(rich.spans.first { it.style == Style.Link("https://a.example") }))
    }

    @Test
    fun anUnderstoodWordInATitleIsMarked() {
        val rich = MarkdownRuns.inline(listOf(text("Call "), Inline.Text("friday", "Understood as Fri 23 Oct")))
        assertEquals("friday", rich.of(rich.spans.single()))
        assertEquals(Style.Understood, rich.spans.single().style)
    }

    @Test
    fun blocksAreLinesApartAndHeadingsCarryTheirLevel() {
        val rich = MarkdownRuns.blocks(listOf(Block.Heading(2, listOf(text("Plan"))), p(text("one")), Block.Rule, Block.Code("x = 1")))
        assertEquals("Plan\none\n \nx = 1", rich.text)
        assertEquals("Plan", rich.of(rich.spans.first { it.style == Style.Heading(2) }))
        assertTrue(rich.spans.any { it.style == Style.Divider })
        assertEquals("x = 1", rich.of(rich.spans.first { it.style == Style.CodeBlock }))
    }

    @Test
    fun aBlockThatFollowsAnotherHasAirAboveIt() {
        val item = ListItem(null, listOf(p(text("a"))))
        val rich = MarkdownRuns.blocks(listOf(p(text("one")), Block.ListBlock(false, 1, listOf(item, item)), p(text("two"))))
        assertEquals("one\na\na\ntwo", rich.text)
        assertEquals(listOf(4, 8), rich.spans.filter { it.style == Style.Gap }.map { it.start })
    }

    @Test
    fun aChecklistLineCarriesItsSourceLineAndItsMarker() {
        val list = Block.ListBlock(
            ordered = false,
            start = 1,
            items = listOf(
                ListItem(TaskMark(false, 0), listOf(p(text("shoes")))),
                ListItem(TaskMark(true, 1), listOf(p(text("hat")))),
            ),
        )
        val rich = MarkdownRuns.blocks(listOf(list))
        assertEquals("shoes\nhat", rich.text)
        val marks = rich.spans.filter { it.style is Style.Check }
        assertEquals(listOf(Style.Check(0, false, 0), Style.Check(1, true, 0)), marks.map { it.style })
        assertEquals("hat", rich.of(marks[1]))
    }

    @Test
    fun numberedAndNestedListsKeepTheirNumbersAndDepth() {
        val inner = Block.ListBlock(false, 1, listOf(ListItem(null, listOf(p(text("deep"))))))
        val outer = Block.ListBlock(true, 3, listOf(ListItem(null, listOf(p(text("a")), inner)), ListItem(null, listOf(p(text("b"))))))
        val rich = MarkdownRuns.blocks(listOf(outer))
        assertEquals("a\ndeep\nb", rich.text)
        val markers = rich.spans.filter { it.style is Style.Marker }.map { it.style as Style.Marker }
        assertEquals(listOf(Style.Marker("3.", 0), Style.Marker("•", 1), Style.Marker("4.", 0)), markers)
    }

    @Test
    fun aQuoteIsMarkedOverAllItsLines() {
        val rich = MarkdownRuns.blocks(listOf(Block.Quote(listOf(p(text("a")), p(text("b"))))))
        assertEquals("a\nb", rich.of(rich.spans.first { it.style == Style.Quote }))
    }
}
