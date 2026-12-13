package com.hemang.mnemora.widget

import android.appwidget.AppWidgetManager
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.annotation.RequiresApi
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import com.hemang.mnemora.R
import java.util.concurrent.Executors

/**
 * "Pick one": the view picker, a translucent dialog that fades in over what opened it. From a
 * widget's header it saves that widget's view and has it redrawn; from the settings screen it hands
 * the pick back and saves nothing. A tap outside, Back or Cancel changes nothing.
 */
@RequiresApi(31)
class ViewPickerActivity : ComponentActivity() {
    private var appWidgetId = AppWidgetManager.INVALID_APPWIDGET_ID
    private var defaultsOpen = true
    private var listsOpen = false
    private var closing = false
    private var current = WidgetConfig.DEFAULT_VIEW
    private var lists: List<ListChoice> = emptyList()
    private lateinit var views: DialogViews
    private lateinit var scrim: FrameLayout
    private lateinit var card: LinearLayout
    private lateinit var sections: LinearLayout
    private val io = Executors.newSingleThreadExecutor()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        appWidgetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
        val config = if (forWidget) WidgetConfigStore.get(this, appWidgetId) else WidgetConfig()
        current = intent.getStringExtra(EXTRA_VIEW)?.takeIf { WidgetConfig.isView(it) } ?: config.view
        defaultsOpen = savedInstanceState?.getBoolean(STATE_DEFAULTS, true) ?: true
        listsOpen = savedInstanceState?.getBoolean(STATE_LISTS) ?: ViewChoices.listsStartOpen(current)
        WindowCompat.setDecorFitsSystemWindows(window, false)
        // No grey band behind the navigation bar: the dim reaches the screen's edge.
        window.isNavigationBarContrastEnforced = false
        onBackPressedDispatcher.addCallback(
            this,
            object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() = close()
            },
        )
        val restored = savedInstanceState != null
        io.execute {
            val loaded = ReplyParser.parseLists(WidgetBridge.call(this, WidgetRequests.lists()))
            runOnUiThread { if (!isDestroyed) show(config, loaded, animate = !restored) }
        }
    }

    private val forWidget get() = appWidgetId != AppWidgetManager.INVALID_APPWIDGET_ID

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putBoolean(STATE_DEFAULTS, defaultsOpen)
        outState.putBoolean(STATE_LISTS, listsOpen)
    }

    override fun onDestroy() {
        io.shutdown()
        super.onDestroy()
    }

    private fun show(config: WidgetConfig, loaded: ListChoices?, animate: Boolean) {
        lists = loaded?.lists.orEmpty()
        // Over home it wears the widget's look; over the settings screen (no widget id) the app's.
        val appTheme = loaded?.appTheme ?: WidgetConfigStore.appTheme(this)
        val look = WidgetTheme.resolve(config, appTheme, WidgetRenderer.phoneNight(this))
        views = DialogViews(this, Palette.from(this, look))

        card = views.card(CORNER_DP)
        card.addView(views.title(getString(R.string.widget_picker_title)))
        sections = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        fill()
        // The sections scroll when they are taller than the screen; the title and Cancel stay.
        card.addView(ScrollView(this).apply { addView(sections) }, LinearLayout.LayoutParams(MATCH_PARENT, WRAP_CONTENT, 1f))
        // The launcher may offer no way to a placed widget's settings, so the picker over home does.
        if (forWidget) card.addView(views.link(R.drawable.widget_gear, getString(R.string.widget_setup_title)) { openSettings() }, DialogViews.fullWidth)
        card.addView(views.cancel(getString(R.string.widget_cancel)) { close() }, DialogViews.fullWidth)

        scrim = FrameLayout(this).apply {
            setBackgroundColor(Palette.withAlpha(Color.BLACK, DialogMotion.DIM))
            setOnClickListener { close() }
        }
        val frame = FrameLayout(this).apply {
            setOnClickListener { close() }
            addView(card, FrameLayout.LayoutParams(views.dp(WIDTH_DP).coerceAtMost(resources.displayMetrics.widthPixels - views.dp(48)), WRAP_CONTENT, Gravity.CENTER))
        }
        ViewCompat.setOnApplyWindowInsetsListener(frame) { v, insets ->
            val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
            v.setPadding(bars.left, bars.top + views.dp(24), bars.right, bars.bottom + views.dp(24))
            WindowInsetsCompat.CONSUMED
        }
        val root = FrameLayout(this)
        root.addView(scrim, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        root.addView(frame, FrameLayout.LayoutParams(MATCH_PARENT, MATCH_PARENT))
        setContentView(root)
        if (animate) DialogMotion.enter(scrim, card)
    }

    private fun openSettings() {
        if (closing) return
        closing = true
        startActivity(WidgetSetupActivity.intent(this, appWidgetId))
        leave()
    }

    private fun fill() {
        sections.removeAllViews()
        fun add(view: View) = sections.addView(view, DialogViews.fullWidth)
        fun radios(choices: List<ViewChoice>) =
            choices.forEach { add(views.trailingRadioRow(it.label, it.view == current) { pick(it.view) }) }

        add(
            views.section(getString(R.string.widget_picker_defaults), null, defaultsOpen) {
                defaultsOpen = !defaultsOpen
                fill()
            },
        )
        if (defaultsOpen) radios(ViewChoices.defaults)
        if (lists.isEmpty()) return
        add(
            views.section(getString(R.string.widget_picker_lists), ViewChoices.listNames(lists), listsOpen) {
                listsOpen = !listsOpen
                fill()
            },
        )
        if (listsOpen) radios(lists.map { ViewChoices.of(it) })
    }

    private fun pick(view: String) {
        if (closing) return
        if (forWidget) {
            val app = applicationContext
            WidgetConfigStore.put(app, appWidgetId, WidgetConfigStore.get(app, appWidgetId).copy(view = view))
            // The new view, or the same one picked again, starts at the top.
            WidgetConfigStore.forgetDrawnView(app, appWidgetId)
            // A broadcast, not a thread here: a closed activity's process is held back for seconds.
            WidgetUpdater.signalChanged(app)
        } else {
            setResult(RESULT_OK, Intent().putExtra(EXTRA_VIEW, view))
        }
        close()
    }

    private fun close() {
        if (closing) return
        closing = true
        if (!::card.isInitialized) {
            leave()
            return
        }
        DialogMotion.leave(scrim, card) { leave() }
    }

    private fun leave() {
        finish()
        @Suppress("DEPRECATION")
        overridePendingTransition(0, 0)
    }

    companion object {
        const val EXTRA_VIEW = "view"
        private const val STATE_DEFAULTS = "defaults_open"
        private const val STATE_LISTS = "lists_open"
        private const val WIDTH_DP = 300
        private const val CORNER_DP = 28

        /** For the settings screen: pick a view and get it back, starting from [view]. */
        fun choose(context: Context, view: String): Intent =
            Intent(context, ViewPickerActivity::class.java).putExtra(EXTRA_VIEW, view)

        /** Over home, for the widget [appWidgetId]; [WidgetActionReceiver] starts it. */
        fun intent(context: Context, appWidgetId: Int): Intent =
            Intent(context, ViewPickerActivity::class.java)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, appWidgetId)
                .addFlags(Intent.FLAG_ACTIVITY_CLEAR_TASK)
    }
}
