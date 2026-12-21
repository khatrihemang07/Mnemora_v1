package com.hemang.mnemora.widget.tasksheet

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.util.LruCache
import android.widget.ImageView
import java.io.File
import java.util.concurrent.Executors

/**
 * Thumbnails for the sheet's file strips and chips. Rust keeps a small JPEG beside every picture
 * (`<sha>.thumb.jpg`) and the snapshot says where; they are decoded here, off the main thread, at
 * the size they are drawn, and cached for a few MB. The sheet runs over home without the webview,
 * so this reads the file itself.
 */
object Thumbs {
    private const val CACHE_BYTES = 6 * 1024 * 1024

    private val main = Handler(Looper.getMainLooper())
    private val pool = Executors.newFixedThreadPool(2) { task -> Thread(task, "thumbs").apply { isDaemon = true } }
    private val cache = object : LruCache<String, Bitmap>(CACHE_BYTES) {
        override fun sizeOf(key: String, value: Bitmap) = value.byteCount
    }

    /** Shows the thumbnail at [path] in [view] when it is ready; [view] keeps showing nothing until then. */
    fun show(view: ImageView, path: String?, px: Int) {
        view.setImageDrawable(null)
        view.tag = path
        if (path == null) return
        val key = "$path@$px"
        cache.get(key)?.let {
            view.setImageBitmap(it)
            return
        }
        pool.execute {
            val bitmap = decode(path, px)
            if (bitmap != null) cache.put(key, bitmap)
            // The view may have been given another file while this one decoded.
            main.post { if (view.tag == path && bitmap != null) view.setImageBitmap(bitmap) }
        }
    }

    private fun decode(path: String, px: Int): Bitmap? = try {
        val file = File(path)
        if (!file.isFile) {
            null
        } else {
            val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
            BitmapFactory.decodeFile(path, bounds)
            val options = BitmapFactory.Options().apply { inSampleSize = ThumbSize.sample(bounds.outWidth, bounds.outHeight, px) }
            BitmapFactory.decodeFile(path, options)
        }
    } catch (e: Exception) {
        Log.w("Thumbs", "could not decode a thumbnail", e)
        null
    }

}

/** The arithmetic of decoding a thumbnail small (pure, so it is tested without Android). */
object ThumbSize {
    /** The power of two to subsample by: as far as the picture still covers [px] on both sides. */
    fun sample(width: Int, height: Int, px: Int): Int {
        var sample = 1
        while (width / (sample * 2) >= px && height / (sample * 2) >= px) sample *= 2
        return sample
    }
}
