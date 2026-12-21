package com.hemang.mnemora.attachments

import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.ComponentActivity
import org.json.JSONObject

/**
 * `window.MnemoraAttachments`: the page's way to Android's file pickers, clipboard and apps
 * (`src/lib/attachments/android.ts`). A call that needs a screen answers later: the page gives an
 * id, and the answer is `window.__mnemoraAttachResult(id, '{"ok":…,"data":…}')`. The page decides
 * what a result means; this only moves files and opens screens.
 */
class AttachmentWebBridge(
    private val activity: ComponentActivity,
    private val page: () -> WebView?,
    private val actions: AttachmentActions,
) {
    private fun answer(id: Int, ok: Boolean, data: String, reason: String? = null) {
        val text = JSONObject().put("ok", ok).put("data", data).apply { reason?.let { put("reason", it) } }.toString()
        val script = "window.__mnemoraAttachResult&&window.__mnemoraAttachResult($id,${JSONObject.quote(text)})"
        activity.runOnUiThread { page()?.evaluateJavascript(script, null) }
    }

    private fun answerWith(id: Int, error: String?) {
        if (error == null) answer(id, true, "") else answer(id, false, error)
    }

    private fun withStored(id: Int, file: AttachmentFiles.Stored, act: (AttachmentFiles.Stored) -> String?) {
        activity.runOnUiThread { answerWith(id, act(file)) }
    }

    /**
     * `kind` is `photos`, `camera` or `any`; `limit` is Rust's file limit in bytes (a bigger file is
     * reported, never copied). Answers a JSON list of `{path,name,size}`.
     */
    @JavascriptInterface
    fun pick(id: Int, kind: String, limit: Long) {
        val which = AttachmentFiles.PickKind.parse(kind)
        activity.runOnUiThread { actions.pick(which, limit) { answer(id, true, AttachmentFiles.toJson(it)) } }
    }

    /** The files on the clipboard, as [pick] answers them, plus `reason: "unreadable"` when URIs were found and none could be read. */
    @JavascriptInterface
    fun readClipboard(id: Int, limit: Long) {
        activity.runOnUiThread { actions.readClipboard(limit) { answer(id, true, AttachmentFiles.toJson(it.files), it.reason) } }
    }

    // A stored file is named by its hash only; Kotlin finds it in the attachments store and refuses
    // anything else, so the page cannot ask for the database or the app's settings.
    @JavascriptInterface
    fun open(id: Int, sha: String, name: String, mime: String) {
        withStored(id, AttachmentFiles.Stored(sha, name, mime), actions::open)
    }

    @JavascriptInterface
    fun copy(id: Int, sha: String, name: String, mime: String) {
        withStored(id, AttachmentFiles.Stored(sha, name, mime), actions::copy)
    }

    @JavascriptInterface
    fun share(id: Int, sha: String, name: String, mime: String) {
        withStored(id, AttachmentFiles.Stored(sha, name, mime), actions::share)
    }

    /** Answers `ok` when saved, and `error: cancelled` when the person closed the screen. */
    @JavascriptInterface
    fun save(id: Int, sha: String, name: String, mime: String) {
        val file = AttachmentFiles.Stored(sha, name, mime)
        activity.runOnUiThread { actions.save(file) { answerWith(id, it) } }
    }

    /**
     * The next share left waiting (JSON), once; empty when nothing is. A file over [limit] (Rust's) is
     * reported without its copy. While a share is still being copied, the page is told when it is ready.
     */
    @JavascriptInterface
    fun takeShare(limit: Long): String = ShareInbox.take(activity.applicationContext, limit)

    /** Deletes the copy of a picked file once Rust has imported it. Only the app's own copies. */
    @JavascriptInterface
    fun discard(path: String) {
        AttachmentFiles.discard(activity.applicationContext, path)
    }
}
