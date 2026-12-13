package com.hemang.mnemora.widget.tasksheet

/** How a stretch of the flattened Markdown is drawn. */
sealed interface Style {
    data object Bold : Style

    data object Italic : Style

    data object Strike : Style

    data object Mark : Style

    data object Code : Style

    data object CodeBlock : Style

    data object Quote : Style

    /** The first line of a block that follows another: air above it. */
    data object Gap : Style

    /** A divider: its stretch is one space, drawn as a line across. */
    data object Divider : Style

    /** A word capture understood in a title: a dotted underline. */
    data object Understood : Style

    data class Link(val href: String) : Style

    data class Heading(val level: Int) : Style

    /** A Checklist line: its source [line], whether it is ticked and how deep it nests. */
    data class Check(val line: Int, val checked: Boolean, val depth: Int) : Style

    /** A bulleted or numbered line, with what stands in its margin. */
    data class Marker(val label: String, val depth: Int) : Style

    /** More of a list item, under its first line. */
    data class Indent(val depth: Int) : Style
}

data class Span(val start: Int, val end: Int, val style: Style)

/** Markdown as one text with styled stretches, so one view can draw it and cut it to four lines. */
data class RichText(val text: String, val spans: List<Span>)

object MarkdownRuns {
    fun inline(nodes: List<Inline>): RichText = Builder().apply { inlines(nodes) }.build()

    fun blocks(blocks: List<Block>): RichText = Builder().apply { blocks(blocks, 0) }.build()

    private class Builder {
        private val text = StringBuilder()
        private val spans = ArrayList<Span>()

        fun build() = RichText(text.toString(), spans)

        private fun styled(style: Style?, write: () -> Unit) {
            val start = text.length
            write()
            if (style != null && text.length > start) spans.add(Span(start, text.length, style))
        }

        private fun newLine() {
            if (text.isNotEmpty()) text.append('\n')
        }

        fun inlines(nodes: List<Inline>) {
            for (n in nodes) {
                when (n) {
                    is Inline.Text -> styled(n.note?.let { Style.Understood }) { text.append(n.s) }
                    is Inline.Code -> styled(Style.Code) { text.append(n.s) }
                    is Inline.Strong -> styled(Style.Bold) { inlines(n.c) }
                    is Inline.Em -> styled(Style.Italic) { inlines(n.c) }
                    is Inline.Del -> styled(Style.Strike) { inlines(n.c) }
                    is Inline.Highlight -> styled(Style.Mark) { inlines(n.c) }
                    is Inline.Link -> styled(Style.Link(n.href)) { inlines(n.c) }
                }
            }
        }

        fun blocks(list: List<Block>, depth: Int) {
            list.forEachIndexed { i, block ->
                // Where the block's words start, after the break it writes.
                val start = if (text.isEmpty()) 0 else text.length + 1
                block(block, depth)
                if (i > 0 && text.length > start) spans.add(Span(start, start + 1, Style.Gap))
            }
        }

        private fun block(block: Block, depth: Int) {
            if (block is Block.ListBlock) return list(block, depth)
            if (block is Block.Quote) {
                // The quote starts on its own line, after the break its first block writes.
                val start = if (text.isEmpty()) 0 else text.length + 1
                blocks(block.c, depth)
                if (text.length > start) spans.add(Span(start, text.length, Style.Quote))
                return
            }
            newLine()
            when (block) {
                is Block.Paragraph -> inlines(block.c)
                is Block.Heading -> styled(Style.Heading(block.level)) { inlines(block.c) }
                is Block.Code -> styled(Style.CodeBlock) { text.append(block.s.trimEnd('\n')) }
                Block.Rule -> styled(Style.Divider) { text.append(' ') }
                else -> Unit
            }
        }

        private fun list(list: Block.ListBlock, depth: Int) {
            list.items.forEachIndexed { i, item ->
                val style = item.task?.let { Style.Check(it.line, it.checked, depth) }
                    ?: Style.Marker(if (list.ordered) "${list.start + i}." else "•", depth)
                val first = item.c.firstOrNull() as? Block.Paragraph
                newLine()
                styled(style) { first?.let { inlines(it.c) } ?: text.append(' ') }
                for (more in if (first == null) item.c else item.c.drop(1)) {
                    if (more is Block.ListBlock) {
                        list(more, depth + 1)
                    } else {
                        val start = text.length + 1
                        block(more, depth + 1)
                        if (text.length > start) spans.add(Span(start, text.length, Style.Indent(depth)))
                    }
                }
            }
        }
    }
}
