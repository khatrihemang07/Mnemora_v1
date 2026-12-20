package com.hemang.mnemora.attachments

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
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

    @Volatile private var waiting: Shared? = null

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

    /**
     * Copies what [intent] carries (call off the UI thread) and holds it for the page. A share with
     * neither text nor a readable file is ignored.
     */
    fun accept(context: Context, intent: Intent): Boolean {
        val files = uris(intent).mapNotNull { AttachmentFiles.copyIn(context, it) }
        val shared = Shared(text(intent), files)
        if (shared.text.isEmpty() && files.isEmpty()) return false
        waiting = shared
        return true
    }

    /** What is waiting, as JSON, once; an empty string when nothing is. */
    fun take(): String {
        val shared = waiting ?: return ""
        waiting = null
        return shared.toJson()
    }
}
