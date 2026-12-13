package com.hemang.mnemora.widget.tasksheet

import android.annotation.SuppressLint
import android.text.TextUtils
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.LinearLayout
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.quickadd.Ui
import kotlin.math.abs

/**
 * The app's toast: two lines at most, with Undo when there is something to take back. It stays 5 s with
 * Undo and 2 s without, and swipes away sideways.
 */
@SuppressLint("ViewConstructor")
class ToastBar(private val ui: Ui, private val gone: () -> Unit = {}) : LinearLayout(ui.context) {
    private val message = ui.text("", 14f, ui.palette.ink).apply {
        maxLines = 2
        ellipsize = TextUtils.TruncateAt.END
    }

    /** An Undo is on offer: not pressed, swiped away or timed out. */
    var offersUndo = false
        private set
    private val undo = ui.text(ui.context.getString(R.string.widget_sheet_undo), 14f, ui.palette.todo, bold = true).apply {
        gravity = Gravity.CENTER
        minHeight = ui.dp(48)
        setPadding(ui.dp(14), 0, ui.dp(14), 0)
        background = ui.pressable(ui.round(0, 8), 8)
    }
    private val later = Runnable { hide() }

    init {
        gravity = Gravity.CENTER_VERTICAL
        minimumHeight = ui.dp(52)
        setPadding(ui.dp(16), ui.dp(2), ui.dp(4), ui.dp(2))
        background = ui.round(ui.palette.pop, 12, ui.palette.lineStrong)
        elevation = ui.dp(6).toFloat()
        isClickable = true
        visibility = View.GONE
        accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        addView(message, LayoutParams(0, WRAP_CONTENT, 1f).apply { marginEnd = ui.dp(8) })
        addView(undo, LayoutParams(WRAP_CONTENT, WRAP_CONTENT))
    }

    fun show(words: String, onUndo: (() -> Unit)?) {
        removeCallbacks(later)
        message.text = words
        offersUndo = onUndo != null
        undo.visibility = if (onUndo == null) View.GONE else View.VISIBLE
        undo.setOnClickListener {
            hide()
            onUndo?.invoke()
        }
        animate().cancel()
        translationX = 0f
        if (visibility != View.VISIBLE) {
            alpha = 0f
            translationY = -ui.dp(12).toFloat()
        }
        visibility = View.VISIBLE
        animate().alpha(1f).translationY(0f).setDuration(MOVE_MS)
        postDelayed(later, if (onUndo == null) PLAIN_MS else ACTION_MS)
    }

    fun hide() {
        removeCallbacks(later)
        offersUndo = false
        animate().alpha(0f).setDuration(MOVE_MS).withEndAction {
            visibility = View.GONE
            gone()
        }
    }

    private var downX = 0f

    @SuppressLint("ClickableViewAccessibility")
    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> downX = event.rawX
            MotionEvent.ACTION_MOVE -> translationX = event.rawX - downX
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                if (abs(translationX) > width / 3f) hide() else animate().translationX(0f).setDuration(MOVE_MS)
            }
        }
        return true
    }

    companion object {
        private const val ACTION_MS = 5000L
        private const val PLAIN_MS = 2000L
        private const val MOVE_MS = 180L

        /** A toast's place across the screen. */
        fun params() = android.widget.FrameLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT)
    }
}
