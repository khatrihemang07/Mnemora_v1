package com.hemang.mnemora.widget.quickadd

/** The one thread a screen over home calls the bridge on, in order. */
interface BridgeThread {
    /** Runs [work] off the main thread, then [then] on it. */
    fun <T> ask(work: () -> T, then: (T) -> Unit)

    fun bridge(request: String): String?
}

/** What a [TitleInput] reads from and writes to: the words dismissed by a tap and the last reading. */
interface TitleSource {
    var words: CaptureWords

    var reading: Reading?

    /** The text [reading] was made from. */
    val readingFor: String

    /** The Lists for `#`, and whether words are recognised at all. */
    val context: QuickContext?

    /** Asks Rust what the text means now. */
    fun read()
}
