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
    private fun answer(id: Int, ok: Boolean, data: String) {
        val text = JSONObject().put("ok", ok).put("data", data).toString()
        val script = "window.__mnemoraAttachResult&&window.__mnemoraAttachResult($id,${JSONObject.quote(text)})"
        activity.runOnUiThread { page()?.evaluateJavascript(script, null) }
    }

    private fun answerWith(id: Int, error: String?) {
        if (error == null) answer(id, true, "") else answer(id, false, error)
    }

    private fun stored(path: String, name: String, mime: String) = AttachmentFiles.Stored(path, name, mime)

    /** Only a file inside the app's own data is handed to other apps: the page names stored files by path. */
    private fun ours(path: String) = AttachmentFiles.isUnder(activity.dataDir, java.io.File(path))

    private fun withStored(id: Int, path: String, name: String, mime: String, act: (AttachmentFiles.Stored) -> String?) {
        activity.runOnUiThread {
            answerWith(id, if (ours(path)) act(stored(path, name, mime)) else "The file is not on this phone yet")
        }
    }

    /** `kind` is `photos`, `camera` or `any`. Answers a JSON list of `{path,name,size}`. */
    @JavascriptInterface
    fun pick(id: Int, kind: String) {
        activity.runOnUiThread { actions.pick(kind) { answer(id, true, AttachmentFiles.toJson(it)) } }
    }

    /** The files on the clipboard, as [pick] answers them. */
    @JavascriptInterface
    fun readClipboard(id: Int) {
        activity.runOnUiThread { actions.readClipboard { answer(id, true, AttachmentFiles.toJson(it)) } }
    }

    @JavascriptInterface
    fun open(id: Int, path: String, name: String, mime: String) {
        withStored(id, path, name, mime, actions::open)
    }

    @JavascriptInterface
    fun copy(id: Int, path: String, name: String, mime: String) {
        withStored(id, path, name, mime, actions::copy)
    }

    @JavascriptInterface
    fun share(id: Int, path: String, name: String, mime: String) {
        withStored(id, path, name, mime, actions::share)
    }

    /** Answers `ok` when saved, and `error: cancelled` when the person closed the screen. */
    @JavascriptInterface
    fun save(id: Int, path: String, name: String, mime: String) {
        activity.runOnUiThread {
            if (ours(path)) actions.save(stored(path, name, mime)) { answerWith(id, it) }
            else answerWith(id, "The file is not on this phone yet")
        }
    }

    /** What a share sent to the app left waiting (JSON), once; empty when nothing did. */
    @JavascriptInterface
    fun takeShare(): String = ShareInbox.take()

    /** Deletes the copy of a picked file once Rust has imported it. Only the app's own copies. */
    @JavascriptInterface
    fun discard(path: String) {
        AttachmentFiles.discard(activity.applicationContext, path)
    }
}
