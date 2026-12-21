package com.hemang.mnemora.attachments

import android.content.ActivityNotFoundException
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.concurrent.Executors
import java.util.concurrent.RejectedExecutionException

/**
 * What the Attachment screens ask of Android, for the app's page (`MnemoraAttachments`) and the
 * native Task sheet alike: Photos, Camera and File pickers, the clipboard, and opening, copying,
 * sharing and saving a stored file. Create it while the activity is being made (the result
 * launchers must be registered before it starts). Every call is for the UI thread; copies run on a
 * background thread and call back on the UI thread.
 */
class AttachmentActions(private val activity: ComponentActivity) {
    // Daemon, and shut down by [close]: a finished screen must not keep a thread (or itself) alive.
    private val io = Executors.newSingleThreadExecutor { task -> Thread(task, "attachment-io").apply { isDaemon = true } }
    private var closed = false

    /** The limit of the pick in flight: Rust's, as the page or the sheet passed it. */
    private var limit = 0L
    private var onPicked: ((List<AttachmentFiles.Picked>) -> Unit)? = null
    private var camera: File? = null
    private var saving: AttachmentFiles.Stored? = null
    private var onSaved: ((String?) -> Unit)? = null
    private var saveMime = "*/*"

    private val photos = activity.registerForActivityResult(ActivityResultContracts.PickMultipleVisualMedia()) {
        copyAll(it)
    }
    private val documents = activity.registerForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) {
        copyAll(it)
    }
    private val takePicture = activity.registerForActivityResult(ActivityResultContracts.TakePicture()) { took ->
        val file = camera
        camera = null
        val pick = if (took && file != null) AttachmentFiles.cameraPick(file, limit) else null
        deliver(listOfNotNull(pick))
    }
    private val createDocument = activity.registerForActivityResult(
        object : ActivityResultContracts.CreateDocument("*/*") {
            override fun createIntent(context: Context, input: String): Intent =
                super.createIntent(context, input).setType(saveMime)
        },
    ) { uri -> finishSave(uri) }

    /**
     * Clears picked copies left from earlier runs. Call it from `onCreate`, after `super.onCreate`:
     * this object is made while the activity is still being built, before it has a context.
     */
    fun sweepLeftovers() {
        val context = activity.applicationContext
        background { AttachmentFiles.sweep(context) }
    }

    /**
     * Call it from the activity's `onDestroy`: stops the worker thread and drops what was waiting
     * for an answer, so nothing keeps the finished activity alive.
     */
    fun close() {
        closed = true
        io.shutdown()
        onPicked = null
        onSaved = null
        saving = null
        camera = null
    }

    private fun background(task: () -> Unit) {
        if (closed) return
        try {
            io.execute(task)
        } catch (e: RejectedExecutionException) {
            Log.w(TAG, "attachment work dropped: the screen is closing", e)
        }
    }

    /**
     * Opens the Photos, Camera or File picker; [done] gets what was chosen (empty when cancelled).
     * A file over [maxBytes] (Rust's limit) is reported but never copied.
     */
    fun pick(kind: AttachmentFiles.PickKind, maxBytes: Long, done: (List<AttachmentFiles.Picked>) -> Unit) {
        onPicked = done
        limit = maxBytes
        try {
            when (kind) {
                AttachmentFiles.PickKind.PHOTOS ->
                    photos.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageAndVideo))
                AttachmentFiles.PickKind.CAMERA -> {
                    val stamp = SimpleDateFormat("yyyy-MM-dd HH.mm.ss", Locale.US).format(Date())
                    val file = AttachmentFiles.cameraTarget(activity, stamp).also { camera = it }
                    takePicture.launch(AttachmentFiles.uriFor(activity, file))
                }
                AttachmentFiles.PickKind.ANY -> documents.launch(arrayOf("*/*"))
            }
        } catch (e: ActivityNotFoundException) {
            Log.w(TAG, "no app for the $kind picker", e)
            deliver(emptyList())
        }
    }

    /**
     * What the clipboard holds as files (a copied picture, a file from Gallery or Files, a Photos
     * copy), as picks. Looks at each item's URI, then its text and HTML for a `content://` URL.
     * Says "unreadable" when it found URIs and none could be copied. Logs the MIME types only.
     */
    fun readClipboard(maxBytes: Long, done: (ClipboardRead) -> Unit) {
        val clip = (activity.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager)?.primaryClip
        val mimes = clip?.description?.let { d -> (0 until d.mimeTypeCount).map { d.getMimeType(it) } }.orEmpty()
        val uris = (0 until (clip?.itemCount ?: 0)).flatMap { i ->
            val item = clip?.getItemAt(i) ?: return@flatMap emptyList()
            ClipboardUris.collect(item.uri?.toString(), item.text?.toString(), item.htmlText)
        }.map { Uri.parse(it) }
        Log.d(TAG, "clipboard: mime=$mimes items=${clip?.itemCount ?: 0} uris=${uris.size}")
        if (uris.isEmpty()) {
            done(ClipboardRead(emptyList()))
            return
        }
        onPicked = { done(ClipboardRead.of(uris.size, it)) }
        limit = maxBytes
        copyAll(uris)
    }

    private fun copyAll(uris: List<Uri>) {
        val context = activity.applicationContext
        val max = limit
        background {
            val picked = uris.mapNotNull { AttachmentFiles.copyIn(context, it, max) }
            activity.runOnUiThread { deliver(picked) }
        }
    }

    private fun deliver(files: List<AttachmentFiles.Picked>) {
        val done = onPicked
        onPicked = null
        done?.invoke(files)
    }

    /** The stored file as a FileProvider URI under its own name, or null when it cannot be read. */
    private fun uriOf(file: AttachmentFiles.Stored): Uri? {
        val source = blobOf(file) ?: return null
        return try {
            AttachmentFiles.uriFor(activity, AttachmentFiles.namedCopy(activity, source, file.sha, file.name))
        } catch (e: Exception) {
            Log.w(TAG, "could not make a named copy of a stored file", e)
            null
        }
    }

    /** The stored file for [file]'s hash, in the attachments store and nowhere else; null while it is not here. */
    private fun blobOf(file: AttachmentFiles.Stored): File? =
        AttachmentFiles.blobFile(AttachmentFiles.storeRoot(activity), file.sha)?.takeIf { it.isFile }

    /** Opens the file in the system's app for it. Returns what went wrong, or null. */
    fun open(file: AttachmentFiles.Stored): String? {
        val uri = uriOf(file) ?: return "The file is not on this phone yet"
        val intent = Intent(Intent.ACTION_VIEW)
            .setDataAndType(uri, file.mime.ifEmpty { "*/*" })
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        return start(intent, "No app can open this file")
    }

    /** Puts the file on the clipboard as a `content://` URI, so a paste elsewhere takes it as a file or image. */
    fun copy(file: AttachmentFiles.Stored): String? {
        val uri = uriOf(file) ?: return "The file is not on this phone yet"
        val manager = activity.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
            ?: return "Could not copy the file"
        manager.setPrimaryClip(ClipData.newUri(activity.contentResolver, file.name, uri))
        return null
    }

    /** The system's share chooser for the file. */
    fun share(file: AttachmentFiles.Stored): String? {
        val uri = uriOf(file) ?: return "The file is not on this phone yet"
        val send = Intent(Intent.ACTION_SEND)
            .setType(file.mime.ifEmpty { "*/*" })
            .putExtra(Intent.EXTRA_STREAM, uri)
            .putExtra(Intent.EXTRA_TITLE, file.name)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        send.clipData = ClipData.newUri(activity.contentResolver, file.name, uri)
        return start(Intent.createChooser(send, null), "Could not share the file")
    }

    /** "Save to…": the system asks where, then the file is copied there. [done] gets an error or null. */
    fun save(file: AttachmentFiles.Stored, done: (String?) -> Unit) {
        if (blobOf(file) == null) {
            done("The file is not on this phone yet")
            return
        }
        saving = file
        onSaved = done
        saveMime = file.mime.ifEmpty { "*/*" }
        try {
            createDocument.launch(file.name)
        } catch (e: ActivityNotFoundException) {
            Log.w(TAG, "no app to choose where to save", e)
            saving = null
            onSaved = null
            done("Could not save the file")
        }
    }

    private fun finishSave(uri: Uri?) {
        val file = saving
        val done = onSaved
        saving = null
        onSaved = null
        if (uri == null || file == null) {
            done?.invoke(CANCELLED)
            return
        }
        val source = blobOf(file)
        background {
            val failed = try {
                source == null || activity.contentResolver.openOutputStream(uri)?.use { out ->
                    source.inputStream().use { it.copyTo(out) }
                } == null
            } catch (e: Exception) {
                Log.w(TAG, "could not save a stored file", e)
                true
            }
            activity.runOnUiThread { done?.invoke(if (failed) "Could not save the file" else null) }
        }
    }

    private fun start(intent: Intent, failure: String): String? = try {
        activity.startActivity(intent)
        null
    } catch (e: ActivityNotFoundException) {
        Log.w(TAG, "no app for the file: $failure", e)
        failure
    } catch (e: SecurityException) {
        Log.w(TAG, "an app refused the file: $failure", e)
        failure
    }

    companion object {
        private const val TAG = "Attachments"

        /** What [save] reports when the person closed the "Save to…" screen: not a failure. */
        const val CANCELLED = "cancelled"
    }
}
