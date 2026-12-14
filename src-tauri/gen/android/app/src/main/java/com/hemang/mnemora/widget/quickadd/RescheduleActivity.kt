package com.hemang.mnemora.widget.quickadd

import android.appwidget.AppWidgetManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.os.Bundle
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.widget.FrameLayout
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.annotation.RequiresApi
import com.hemang.mnemora.R
import com.hemang.mnemora.widget.DialogWindow
import com.hemang.mnemora.widget.Look
import com.hemang.mnemora.widget.Palette
import com.hemang.mnemora.widget.WidgetConfigStore
import com.hemang.mnemora.widget.WidgetRenderer
import com.hemang.mnemora.widget.WidgetRequests
import com.hemang.mnemora.widget.WidgetTheme
import com.hemang.mnemora.widget.WidgetUpdater
import com.hemang.mnemora.widget.quickadd.datesheet.DateSheet
import java.time.ZoneId

/**
 * Reschedule over the home screen: the red link on the widget's Overdue heading opens the app's
 * Date sheet with no Task behind it. Save moves every Overdue Task there through the bridge (Rust's
 * rules, as the app's Reschedule does), says where in a toast over home (no Undo) and redraws the
 * widgets; closing the sheet changes nothing.
 */
@RequiresApi(31)
class RescheduleActivity : ComponentActivity() {
    private lateinit var ui: Ui
    private lateinit var session: QuickAddSession
    private lateinit var dateSheet: DateSheet
    private lateinit var root: FrameLayout

    private var edges = ScreenEdges(0, 0, false)

    /** Save was pressed and the bridge has not answered yet. */
    private var saving = false

    /** The sheet has gone: the window waits only for a write that is still going. */
    private var sheetClosed = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val widgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
        val config = WidgetConfigStore.get(this, widgetId)
        val look = WidgetTheme.resolve(config, WidgetConfigStore.appTheme(this), WidgetRenderer.phoneNight(this))
        ui = Ui(this, Palette.from(this, look))
        setFinishOnTouchOutside(false)
        DialogWindow.edgeToEdge(window)
        session = QuickAddSession(applicationContext, config.view) { "" }

        root = FrameLayout(this)
        val sheetLayer = FrameLayout(this)
        val menuLayer = FrameLayout(this)
        val menu = PhoneMenu(ui, menuLayer) { edges }
        dateSheet = DateSheet(ui, sheetLayer, menu, session, dimmed = true, alwaysClear = true)
        root.addView(sheetLayer, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        root.addView(menuLayer, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        setContentView(root)
        WindowInsetsFollower.follow(root) {
            edges = it
            dateSheet.setEdges(it)
        }
        onBackPressedDispatcher.addCallback(
            this,
            object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() = if (menu.isOpen) menu.close() else dateSheet.back()
            },
        )
        DialogWindow.navigationBar(window, ui.palette.pop, look == Look.LIGHT)
        dateSheet.open(WhenPick(null, null, null), save = { save(it) }, closed = { closed() })
    }

    private fun save(pick: WhenPick) {
        saving = true
        val request = WidgetRequests.reschedule(pick.date, pick.time, pick.repeat, System.currentTimeMillis(), ZoneId.systemDefault())
        session.ask({
            val reply = RescheduleReplies.read(session.bridge(request))
            // The rows leave every Todo widget; a running app is told by the bridge.
            if (reply is QuickResult.Ok) WidgetUpdater.redrawAsync(applicationContext, null)
            reply
        }) { reply ->
            saving = false
            say(
                RescheduleRules.words(reply) ?: when (reply) {
                    is QuickResult.Failed -> reply.message ?: getString(R.string.widget_reschedule_failed)
                    QuickResult.NotSetUp -> getString(R.string.widget_not_set_up_title) + " " + getString(R.string.widget_not_set_up_line)
                    QuickResult.NeedsUpdate -> getString(R.string.widget_needs_update_title)
                    is QuickResult.Ok -> null
                },
            )
            leaveWhenDone()
        }
    }

    private fun closed() {
        sheetClosed = true
        DialogWindow.navigationBar(window, Color.TRANSPARENT, false)
        // The sheet falls before the window goes.
        root.postDelayed({ leaveWhenDone() }, FALL_MS)
    }

    private fun leaveWhenDone() {
        if (!sheetClosed || saving || isFinishing) return
        finish()
        @Suppress("DEPRECATION")
        overridePendingTransition(0, 0)
    }

    private fun say(words: String?) {
        // Nothing was Overdue any more: no success to announce.
        if (words == null) return
        Toast.makeText(applicationContext, words, Toast.LENGTH_SHORT).show()
    }

    override fun onDestroy() {
        session.close()
        super.onDestroy()
    }

    companion object {
        private const val FALL_MS = 240L

        /** The sheet over the widget [widgetId]'s home screen, in its theme. A fresh task each time. */
        fun intent(context: Context, widgetId: Int): Intent =
            Intent(context, RescheduleActivity::class.java)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, widgetId)
    }
}
