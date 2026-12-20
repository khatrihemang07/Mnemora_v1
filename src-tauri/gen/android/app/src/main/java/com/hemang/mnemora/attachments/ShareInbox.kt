package com.hemang.mnemora.attachments

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.util.Log
import org.json.JSONArray
import org.json.JSONObject

/**
 * "Share → Mnemora": what another app sent with `ACTION_SEND` or `ACTION_SEND_MULTIPLE`. The files
 * are copied into the cache for Rust to import, and the page takes them once (a cold start asks as
 * soon as it is up; a running app is told with an event). Always lands in a Journal Entry that is
 * not saved yet (ADR 0030).
 */
object ShareInbox {
    /** Shared text and files, ready for the page. */
    data class Shared(val text: String, val files: List<AttachmentFiles.Picked>) {
        fun toJson(): String = JSONObject()
            .put("text", text)
            .put("files", JSONArray(AttachmentFiles.toJson(files)))
            .toString()
    }

    /** Most files one share may bring in; the rest are skipped, and the person is told. */
    const val MAX_FILES = 20

    /** Most bytes one share may copy into the cache. */
    const val MAX_TOTAL_BYTES = 200L * 1024 * 1024

    private const val TAG = "Attachments"

    private val queue = ShareQueue<Shared>()

    /** What [accept] did: whether something now waits for the page, and how many files were left out. */
    data class Accepted(val delivered: Boolean, val skipped: Int)

    /** Whether [intent] is a share we take. */
    fun isShare(intent: Intent?): Boolean =
        intent != null && (intent.action == Intent.ACTION_SEND || intent.action == Intent.ACTION_SEND_MULTIPLE)

    /** The content URIs a share carries: the stream extras and the clip, each once, in order. */
    @Suppress("DEPRECATION")
    fun uris(intent: Intent): List<Uri> {
        val found = LinkedHashSet<Uri>()
        if (intent.action == Intent.ACTION_SEND_MULTIPLE) {
            val list = if (Build.VERSION.SDK_INT >= 33) {
                intent.getParcelableArrayListExtra(Intent.EXTRA_STREAM, Uri::class.java)
            } else {
                intent.getParcelableArrayListExtra<Uri>(Intent.EXTRA_STREAM)
            }
            list?.let(found::addAll)
        } else {
            val one = if (Build.VERSION.SDK_INT >= 33) {
                intent.getParcelableExtra(Intent.EXTRA_STREAM, Uri::class.java)
            } else {
                intent.getParcelableExtra<Uri>(Intent.EXTRA_STREAM)
            }
            one?.let(found::add)
        }
        val clip = intent.clipData
        for (i in 0 until (clip?.itemCount ?: 0)) clip?.getItemAt(i)?.uri?.let(found::add)
        return found.filter { it.scheme == "content" }
    }

    /** The text a share carries: a link or note, with a subject on its own line first when there is one. */
    fun text(intent: Intent): String {
        val body = intent.getCharSequenceExtra(Intent.EXTRA_TEXT)?.toString().orEmpty().trim()
        val subject = intent.getStringExtra(Intent.EXTRA_SUBJECT).orEmpty().trim()
        return when {
            body.isEmpty() -> ""
            subject.isEmpty() || body.contains(subject) -> body
            else -> "$subject\n$body"
        }
    }

    /** Call before [accept] starts on its thread, so a page that asks meanwhile is told when it is ready. */
    fun expect() = queue.begin()

    /**
     * Copies what [intent] carries (call off the UI thread) and queues it for the page: at most
     * [MAX_FILES] files and [MAX_TOTAL_BYTES] bytes, the rest counted as skipped. A share with neither
     * text nor a readable file is ignored. Always pair it with [expect].
     */
    fun accept(context: Context, intent: Intent): Accepted {
        var shared: Shared? = null
        var skipped = 0
        try {
            val all = uris(intent)
            skipped = (all.size - MAX_FILES).coerceAtLeast(0)
            var budget = MAX_TOTAL_BYTES
            val files = ArrayList<AttachmentFiles.Picked>()
            for (uri in all.take(MAX_FILES)) {
                val picked = AttachmentFiles.copyIn(context, uri, budget)
                if (picked == null || picked.tooBig) {
                    skipped++
                    continue
                }
                budget -= picked.size
                files.add(picked)
            }
            val text = text(intent)
            if (text.isNotEmpty() || files.isNotEmpty()) shared = Shared(text, files)
        } catch (e: Exception) {
            Log.w(TAG, "could not read a share", e)
        }
        return Accepted(queue.finish(shared), skipped)
    }

    /**
     * The next share, as JSON, once; an empty string when none is ready. A file over [limit] (Rust's)
     * loses its copy and is reported as too big. When a share is still being copied the page is marked
     * as waiting, and it is told when that share is ready.
     */
    fun take(context: Context, limit: Long): String {
        val shared = queue.take() ?: return ""
        val files = shared.files.map {
            if (it.path.isNotEmpty() && it.size > limit) {
                AttachmentFiles.discard(context, it.path)
                AttachmentFiles.Picked("", it.name, it.size, tooBig = true)
            } else {
                it
            }
        }
        return shared.copy(files = files).toJson()
    }
}

/** Shares waiting for the page, in order, and whether the page asked while one was still being copied. */
class ShareQueue<T> {
    private val items = ArrayDeque<T>()
    private var pending = 0

    /** The page asked and found nothing yet, with a copy in flight: it is owed an answer. */
    var waiting = false
        private set

    @Synchronized fun begin() {
        pending++
    }

    /** A copy ended with [item] (null: nothing to share). True when the page should be told now. */
    @Synchronized fun finish(item: T?): Boolean {
        pending = (pending - 1).coerceAtLeast(0)
        if (item != null) items.addLast(item)
        waiting = false
        return item != null
    }

    /** The next share, or null; with a copy in flight the page is marked as waiting. */
    @Synchronized fun take(): T? {
        val next = items.removeFirstOrNull()
        if (next == null && pending > 0) waiting = true
        return next
    }
}
