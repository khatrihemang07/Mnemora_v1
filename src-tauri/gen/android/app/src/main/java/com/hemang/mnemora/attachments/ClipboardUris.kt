package com.hemang.mnemora.attachments

/** Finds the `content://` URIs a clipboard item points at. Pure, so a unit test can run it. */
object ClipboardUris {
    private val IMG_SRC = Regex("""<img\b[^>]*?\bsrc\s*=\s*(?:"([^"]*)"|'([^']*)')""", RegexOption.IGNORE_CASE)

    /** The `content://` URLs in the `src` of every `<img>` in [html], in order. */
    fun imageSources(html: String?): List<String> =
        IMG_SRC.findAll(html.orEmpty())
            .map { (it.groupValues[1].ifEmpty { it.groupValues[2] }).replace("&amp;", "&").trim() }
            .filter { it.startsWith("content://") }
            .toList()

    /** Every `content://` URI of an item: its own, a bare one typed as text, and those in its HTML. No repeats. */
    fun collect(uri: String?, text: String?, html: String?): List<String> {
        val bare = text?.trim()?.takeIf { it.startsWith("content://") && hasNoWhitespace(it) }
        return listOfNotNull(uri?.takeIf { it.startsWith("content://") }, bare)
            .plus(imageSources(html))
            .distinct()
    }

    private fun hasNoWhitespace(s: String) = s.none { it.isWhitespace() }
}
