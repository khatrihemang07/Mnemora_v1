package com.hemang.mnemora.attachments

import android.content.Context
import android.net.Uri
import android.util.Log
import android.provider.OpenableColumns
import androidx.core.content.FileProvider
import java.io.File
import java.io.InputStream
import java.io.OutputStream
import java.util.UUID

/**
 * Where Attachment files meet Android (ADR 0030): content URIs from the pickers, the share sheet
 * and the clipboard are copied into the app cache for Rust to import, and a stored file is shown to
 * other apps as a FileProvider URI of a copy that carries its own name. Both folders live in the
 * cache, are the only ones the FileProvider serves (`res/xml/file_paths.xml`), and are swept.
 */
object AttachmentFiles {
    private const val TAG = "Attachments"

    /** Copies of what the person picked, waiting for Rust to import them. */
    const val IN_DIR = "attach-in"

    /** Named copies of stored files, for the system's apps to open, copy and share. */
    const val OUT_DIR = "attach-out"

    /** Where the Camera writes its photo (inside [IN_DIR], so the sweep and discard cover it). */
    const val CAMERA_DIR = "camera"

    /**
     * A chosen file as Rust imports it. An empty [path] is a file over the limit ([tooBig]): it is
     * never copied. The limit is Rust's (the page and the sheet snapshot carry it).
     */
    data class Picked(val path: String, val name: String, val size: Long, val tooBig: Boolean = false)

    /** A stored file as the system's apps are given it: named by its hash, never by a path. */
    data class Stored(val sha: String, val name: String, val mime: String)

    /** What the person asked a picker for; [wire] is how the page spells it. */
    enum class PickKind(val wire: String) {
        PHOTOS("photos"),
        CAMERA("camera"),
        ANY("any"),
        ;

        companion object {
            /** The kind the page named; anything unknown is a plain file pick. */
            fun parse(wire: String): PickKind = entries.firstOrNull { it.wire == wire } ?: ANY
        }
    }

    private val SHA = Regex("[0-9a-f]{64}")

    /**
     * Where the attachments store is: Rust lays the app's data out as `<dataDir>/<package>/data`, and
     * keeps the files in `attachments` beside the database (`AppPaths`).
     */
    fun storeRoot(dataDir: File, packageName: String): File = File(File(File(dataDir, packageName), "data"), "attachments")

    fun storeRoot(context: Context): File = storeRoot(context.dataDir, context.packageName)

    /**
     * The stored file with hash [sha] under [root] (`<sha[0..2]>/<sha>`), or null when [sha] is not a
     * 64-character lowercase hex digest or the path leaves [root] (after resolving links). The page
     * and the sheet name a file by its hash only, so no other file of the app can be handed out.
     */
    fun blobFile(root: File, sha: String): File? {
        if (!SHA.matches(sha)) return null
        val file = File(File(root, sha.substring(0, 2)), sha)
        return try {
            file.takeIf { isUnder(root, it) }
        } catch (e: java.io.IOException) {
            Log.w(TAG, "could not resolve a stored file", e)
            null
        }
    }

    /** [raw] as one safe file name: no folders, no control characters, never empty. */
    fun safeName(raw: String?): String {
        val last = raw.orEmpty().substringAfterLast('/').substringAfterLast('\\')
        val clean = last.filter { it >= ' ' && it != '\u007f' }.trim().trim('.')
        return clean.take(150).ifEmpty { "file" }
    }

    /**
     * Copies [input] to [out] but stops once more than [cap] bytes came. Returns the byte count, or
     * -1 when it went over (the caller deletes the partial file).
     */
    fun copyCapped(input: InputStream, out: OutputStream, cap: Long): Long {
        val buffer = ByteArray(64 * 1024)
        var total = 0L
        while (true) {
            val n = input.read(buffer)
            if (n < 0) return total
            total += n
            if (total > cap) return -1
            out.write(buffer, 0, n)
        }
    }

    fun inRoot(context: Context) = File(context.cacheDir, IN_DIR)

    fun outRoot(context: Context) = File(context.cacheDir, OUT_DIR)

    /** A fresh folder to put one picked file in, so equal names never meet. */
    private fun fresh(context: Context): File = File(inRoot(context), UUID.randomUUID().toString()).also { it.mkdirs() }

    /** The file Camera writes into, and the URI it is given. */
    fun cameraTarget(context: Context, stamp: String): File =
        File(File(inRoot(context), CAMERA_DIR).also { it.mkdirs() }, "Photo $stamp.jpg")

    /** A picked file after the system's picker, as Rust can import it (null when it cannot be read). */
    fun copyIn(context: Context, uri: Uri, limit: Long): Picked? {
        if (uri.scheme != "content") return null
        val resolver = context.contentResolver
        var name: String? = null
        var size = -1L
        try {
            resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE), null, null, null)
                ?.use { c ->
                    if (c.moveToFirst()) {
                        name = c.getString(0)
                        if (!c.isNull(1)) size = c.getLong(1)
                    }
                }
        } catch (e: Exception) {
            // A provider that lists nothing still gives its bytes.
            Log.w(TAG, "could not read the name and size of a picked file", e)
        }
        val clean = safeName(name ?: uri.lastPathSegment)
        if (size > limit) return Picked("", clean, size, tooBig = true)
        val target = File(fresh(context), clean)
        return try {
            val copied = resolver.openInputStream(uri)?.use { input ->
                target.outputStream().use { copyCapped(input, it, limit) }
            } ?: return null
            if (copied < 0) {
                target.parentFile?.deleteRecursively()
                Picked("", clean, limit + 1, tooBig = true)
            } else {
                Picked(target.absolutePath, clean, copied)
            }
        } catch (e: Exception) {
            Log.w(TAG, "could not copy a picked file", e)
            target.parentFile?.deleteRecursively()
            null
        }
    }

    /** What Camera made, as a pick: null when the person left without a photo. A photo over [limit] is never sent. */
    fun cameraPick(file: File, limit: Long): Picked? =
        file.takeIf { it.isFile && it.length() > 0 }?.let {
            if (it.length() > limit) Picked("", it.name, it.length(), tooBig = true) else Picked(it.absolutePath, it.name, it.length())
        }

    /** A copy of the stored file [source] (hash [sha]) under its own name, in [OUT_DIR]; reused when it is there. */
    fun namedCopy(context: Context, source: File, sha: String, name: String): File {
        val dir = File(outRoot(context), sha).also { it.mkdirs() }
        val target = File(dir, safeName(name))
        if (!target.isFile || target.length() != source.length()) source.copyTo(target, overwrite = true)
        return target
    }

    /** The URI other apps read [file] through. */
    fun uriFor(context: Context, file: File): Uri =
        FileProvider.getUriForFile(context, context.packageName + ".fileprovider", file)

    /** Whether [file] is somewhere under [root] (after resolving `..`). */
    fun isUnder(root: File, file: File): Boolean =
        file.canonicalFile.toPath().startsWith(root.canonicalFile.toPath())

    /** Deletes a copy made by [copyIn] and the folder made for it. A path elsewhere is left alone. */
    fun discard(context: Context, path: String) {
        val file = File(path)
        val root = inRoot(context)
        if (path.isEmpty() || !isUnder(root, file)) return
        val folder = file.parentFile
        file.delete()
        if (folder != null && folder != root && folder.name != CAMERA_DIR) folder.delete()
    }

    /** Removes what is more than a day old in both folders (a share nobody finished, an unopened copy). */
    fun sweep(context: Context, now: Long = System.currentTimeMillis()) {
        for (root in listOf(inRoot(context), outRoot(context))) {
            root.walkBottomUp().filter { it != root && now - it.lastModified() > DAY_MS }.forEach {
                if (it.isFile || it.list().isNullOrEmpty()) it.delete()
            }
        }
    }

    private const val DAY_MS = 24L * 60 * 60 * 1000

    /** The files as the page reads them: `[{path,name,size}]`. */
    fun toJson(files: List<Picked>): String {
        val out = org.json.JSONArray()
        for (f in files) {
            out.put(org.json.JSONObject().put("path", f.path).put("name", f.name).put("size", f.size))
        }
        return out.toString()
    }
}
