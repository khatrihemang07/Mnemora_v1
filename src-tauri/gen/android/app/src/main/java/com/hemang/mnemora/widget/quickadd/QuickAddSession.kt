package com.hemang.mnemora.widget.quickadd

import android.content.Context
import android.os.Handler
import android.os.Looper
import com.hemang.mnemora.widget.WidgetBridge
import com.hemang.mnemora.widget.WidgetUpdater
import java.time.ZoneId
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicInteger

/**
 * What the card has been told and what Rust made of it: the decisions about typed words, the picks
 * made by hand, the last reading, and the calls to the bridge (one thread, in order).
 */
class QuickAddSession(private val app: Context, val view: String, private val text: () -> String) :
    BridgeThread,
    TitleSource {
    private val main = Handler(Looper.getMainLooper())
    val io = Executors.newSingleThreadExecutor()
    private val sequence = AtomicInteger()

    override var words = CaptureWords()
    var hand = QuickHand()

    /** A run of ⌫ is on (see [CaptureRules.pressBackspace]); null while the last edit was typing. */
    override var streak: DeleteStreak? = null

    override var context: QuickContext? = null
        private set
    override var reading: Reading? = null

    /** The text [reading] was made from. */
    override var readingFor = ""
        private set

    /** The bridge's reading arrived; the card draws it. */
    var onReading: () -> Unit = {}

    private var waiting: (() -> Unit)? = null

    override fun bridge(request: String): String? = WidgetBridge.call(app, request)

    /** Runs [work] off the main thread, then [then] on it. */
    override fun <T> ask(work: () -> T, then: (T) -> Unit) {
        if (io.isShutdown) return
        io.execute {
            val got = work()
            main.post { if (!io.isShutdown) then(got) }
        }
    }

    fun loadContext(then: (QuickResult<QuickContext>) -> Unit) {
        val request = QuickAddRequests.context(view, System.currentTimeMillis(), ZoneId.systemDefault())
        ask({ QuickAddReplies.context(bridge(request)) }) {
            context = (it as? QuickResult.Ok)?.value
            then(it)
        }
    }

    /** Asks Rust what the text means; a newer ask makes the answer to an older one irrelevant. */
    override fun read() {
        val asked = text()
        val draft = QuickDraft(view, asked, words = words, hand = hand)
        val mine = sequence.incrementAndGet()
        ask({
            if (mine != sequence.get()) {
                null
            } else {
                QuickAddReplies.reading(bridge(QuickAddRequests.parse(draft, System.currentTimeMillis(), ZoneId.systemDefault())))
            }
        }) { if (it != null && mine == sequence.get()) take((it as? QuickResult.Ok)?.value, asked) }
    }

    private fun take(got: Reading?, asked: String) {
        if (got != null) {
            val all = got.spans + got.alternatives + got.ignored
            // A word kept as text by ⌫ shrinks into a new key: keep it as text and read again,
            // before anything is drawn, so the shrunk word never flashes as recognised.
            val carried = CaptureRules.carryStreak(words, streak, all.map { StreakSpan(it.kind, it.key, it.start, it.end) })
            if (carried != words) {
                words = carried
                read()
                return
            }
        }
        reading = got
        readingFor = asked
        if (got != null) {
            // Decisions about words that are gone from the text are forgotten.
            val pruned = CaptureRules.pruneWords(words, (got.spans + got.alternatives + got.ignored).map { it.key })
            if (pruned != words) {
                words = pruned
                read()
            }
        }
        onReading()
        if (asked == text()) waiting?.also { waiting = null }?.invoke()
    }

    /** Runs [then] once there is a reading of the text as it is now, or reading it has failed. */
    fun whenRead(then: () -> Unit) {
        if (reading != null && readingFor == text()) return then()
        waiting = then
        read()
    }

    /** A chip or the Date sheet used by hand: the typed words of its kinds become text, so the two agree. */
    fun decided(vararg kinds: String) {
        val found = (reading?.spans.orEmpty() + reading?.alternatives.orEmpty()).map { WordRef(it.kind, it.key) }
        words = CaptureRules.ignoreKinds(words, found, kinds.toList())
    }

    /** Adds the Task. The Todo widgets redraw even if the card is gone by then. */
    fun add(title: String, notes: String, then: (QuickResult<Added>) -> Unit) {
        val draft = QuickDraft(view, title, notes, words, hand)
        ask({
            val reply = QuickAddReplies.added(bridge(QuickAddRequests.add(draft, System.currentTimeMillis(), ZoneId.systemDefault())))
            // The row appears in every Todo widget; a running app is told by the bridge.
            if (reply is QuickResult.Ok) WidgetUpdater.redrawAsync(app, null)
            reply
        }, then)
    }

    /** The next Task starts clean, at the view's defaults. */
    fun reset() {
        words = CaptureWords()
        hand = QuickHand()
        streak = null
        reading = null
    }

    fun close() {
        io.shutdown()
    }
}
