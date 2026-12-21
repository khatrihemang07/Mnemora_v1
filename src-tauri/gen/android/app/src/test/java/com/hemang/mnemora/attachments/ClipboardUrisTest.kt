package com.hemang.mnemora.attachments

import org.junit.Assert.assertEquals
import org.junit.Test

class ClipboardUrisTest {
    @Test
    fun aContentImageInHtmlIsFound() {
        val html = """<html><body><img alt="x" src="content://com.google.android.apps.photos.contentprovider/1/2?a=1&amp;b=2"></body></html>"""
        assertEquals(
            listOf("content://com.google.android.apps.photos.contentprovider/1/2?a=1&b=2"),
            ClipboardUris.imageSources(html),
        )
    }

    @Test
    fun webAndEmptySourcesAreIgnored() {
        assertEquals(emptyList<String>(), ClipboardUris.imageSources("""<img src="https://x/y.png"><img src=''>"""))
        assertEquals(emptyList<String>(), ClipboardUris.imageSources(null))
    }

    @Test
    fun singleQuotesAndSeveralImagesWork() {
        assertEquals(
            listOf("content://a/1", "content://b/2"),
            ClipboardUris.imageSources("<IMG src='content://a/1'><p><img class=c src=\"content://b/2\">"),
        )
    }

    @Test
    fun collectJoinsUriTextAndHtmlWithoutRepeats() {
        assertEquals(
            listOf("content://a/1", "content://b/2"),
            ClipboardUris.collect("content://a/1", "content://a/1", """<img src="content://b/2">"""),
        )
        assertEquals(emptyList<String>(), ClipboardUris.collect("file:///x", "hello content://x", null))
    }
}
