package com.hemang.mnemora.widget

import android.app.Dialog
import android.appwidget.AppWidgetManager
import android.content.Context
import android.content.Intent
import android.content.res.ColorStateList
import android.content.res.Configuration
import android.os.Bundle
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.MATCH_PARENT
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.widget.CheckBox
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.SeekBar
import android.widget.TextView
import androidx.activity.ComponentActivity
import androidx.activity.result.contract.ActivityResultContracts
import androidx.annotation.RequiresApi
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import com.hemang.mnemora.R
import java.time.ZoneId
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors

/**
 * "Widget settings": opens when a widget is dropped and again from the launcher's reconfigure. A
 * live preview drawn by the widget's own renderer over the settings rows; the tick in the top bar
 * saves. Dressed in the app's theme. Backing out on first placement removes the widget.
 */
@RequiresApi(31)
class WidgetSetupActivity : ComponentActivity() {
    private var appWidgetId = AppWidgetManager.INVALID_APPWIDGET_ID
    private var config = WidgetConfig()
    private var choices: ListChoices? = null
    private var openDialog: SetupDialog? = null
    private var dialog: Dialog? = null
    private var preview: SetupPreview? = null
    private lateinit var views: DialogViews
    /** Brings every row's value in step with [config]. */
    private val bindings = ArrayList<() -> Unit>()
    private val replies = HashMap<String, Reply>()
    private val io: ExecutorService = Executors.newSingleThreadExecutor()

    private val pickView = registerForActivityResult(ActivityResultContracts.StartActivityForResult()) { result ->
        val view = result.data?.getStringExtra(ViewPickerActivity.EXTRA_VIEW)
        if (result.resultCode == RESULT_OK && WidgetConfig.isView(view)) change(config.copy(view = view!!))
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        appWidgetId = intent?.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
            ?: AppWidgetManager.INVALID_APPWIDGET_ID
        // Backing out is a cancel: on first placement the launcher then removes the widget.
        setResult(RESULT_CANCELED, resultIntent())
        if (!isOurWidget()) {
            finish()
            return
        }
        // Rotating recreates the screen: keep what was picked meanwhile.
        config = savedInstanceState?.getString(STATE_CONFIG)?.let { WidgetConfig.fromJson(it) }
            ?: WidgetConfigStore.get(this, appWidgetId)
        openDialog = savedInstanceState?.getString(STATE_DIALOG)?.let { name -> SetupDialog.values().firstOrNull { it.name == name } }
        window.decorView.setBackgroundColor(screenPalette(WidgetConfigStore.appTheme(this)).card)
        io.execute {
            val loaded = ReplyParser.parseLists(WidgetBridge.call(this, WidgetRequests.lists()))
            runOnUiThread { if (!isDestroyed) show(loaded) }
        }
    }

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putString(STATE_CONFIG, config.toJson())
        outState.putString(STATE_DIALOG, openDialog?.name)
    }

    override fun onDestroy() {
        dialog?.setOnDismissListener(null)
        dialog?.dismiss()
        io.shutdown()
        super.onDestroy()
    }

    /** Only widgets of this provider may be configured here (the activity must be exported for the launcher). */
    private fun isOurWidget(): Boolean {
        if (appWidgetId == AppWidgetManager.INVALID_APPWIDGET_ID) return false
        val info = AppWidgetManager.getInstance(this).getAppWidgetInfo(appWidgetId) ?: return false
        return info.provider.className == TodoWidgetProvider::class.java.name
    }

    private fun resultIntent() = Intent().putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, appWidgetId)

    /** The screen wears the app's theme, whatever the widget's own settings. */
    private fun screenPalette(appTheme: String?): Palette =
        Palette.from(this, WidgetTheme.resolve(WidgetConfig(), appTheme, WidgetRenderer.phoneNight(this)))

    // ------------------------------------------------------------------ screen

    private fun show(loaded: ListChoices?) {
        choices = loaded
        // A widget whose List was deleted starts on Today instead of nothing, so the tick always means something.
        if (loaded != null && ViewChoices.label(config.view, loaded.lists) == null) {
            config = config.copy(view = WidgetConfig.DEFAULT_VIEW)
        }
        WidgetConfigStore.rememberAppTheme(this, loaded?.appTheme)
        val appTheme = loaded?.appTheme ?: WidgetConfigStore.appTheme(this)
        views = DialogViews(this, screenPalette(appTheme))
        dressWindow(appTheme)

        val root = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        ViewCompat.setOnApplyWindowInsetsListener(root) { v, insets ->
            val bars = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
            v.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            WindowInsetsCompat.CONSUMED
        }
        root.addView(topBar(), LinearLayout.LayoutParams(MATCH_PARENT, views.dp(56)))

        val card = SetupPreview(this, appWidgetId, views.palette).also { preview = it }
        val options = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, views.dp(6), 0, views.dp(12))
        }
        rows(options)
        val landscape = resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE
        val previewParams = LinearLayout.LayoutParams(MATCH_PARENT, views.dp(if (landscape) 220 else 276))
        val scroll = ScrollView(this)
        if (landscape) {
            // A sticky preview would take most of a short screen: the whole page scrolls instead.
            val page = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
            page.addView(card, previewParams)
            page.addView(options)
            scroll.addView(page)
        } else {
            root.addView(card, previewParams)
            scroll.addView(options)
        }
        root.addView(scroll, LinearLayout.LayoutParams(MATCH_PARENT, 0, 1f))
        setContentView(root)
        change(config)
        openDialog?.let { open(it) }
    }

    private fun dressWindow(appTheme: String?) {
        val background = views.palette.card
        val dark = WidgetTheme.isDark(WidgetTheme.resolve(WidgetConfig(), appTheme, WidgetRenderer.phoneNight(this)))
        window.decorView.setBackgroundColor(background)
        // Let the app's own colour show behind the navigation bar instead of a grey scrim.
        window.isNavigationBarContrastEnforced = false
        WindowInsetsControllerCompat(window, window.decorView).apply {
            isAppearanceLightStatusBars = !dark
            isAppearanceLightNavigationBars = !dark
        }
        // Some launchers/ROMs pick the bar icon colour from the bar's own colour, so set it as well.
        @Suppress("DEPRECATION")
        window.navigationBarColor = background
        @Suppress("DEPRECATION")
        window.statusBarColor = background
    }

    private fun topBar() = LinearLayout(this).apply {
        gravity = Gravity.CENTER_VERTICAL
        setPadding(views.dp(16), 0, views.dp(4), 0)
        addView(
            views.text(getString(R.string.widget_setup_title), 20f, views.palette.ink, bold = true),
            LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f),
        )
        addView(
            ImageView(context).apply {
                setImageResource(R.drawable.widget_check)
                scaleType = ImageView.ScaleType.FIT_CENTER
                imageTintList = ColorStateList.valueOf(views.palette.ink)
                setPadding(views.dp(12), views.dp(12), views.dp(12), views.dp(12))
                contentDescription = getString(R.string.widget_done)
                val press = TypedValue()
                theme.resolveAttribute(android.R.attr.selectableItemBackgroundBorderless, press, true)
                setBackgroundResource(press.resourceId)
                setOnClickListener { done() }
            },
            LinearLayout.LayoutParams(views.dp(48), views.dp(48)),
        )
    }

    // ------------------------------------------------------------------ rows

    private fun rows(into: LinearLayout) {
        bindings.clear()
        fun add(view: View) = into.addView(view, DialogViews.fullWidth)
        add(
            valueRow(R.string.widget_row_view, { ViewChoices.label(config.view, choices?.lists.orEmpty()).orEmpty() }) {
                pickView.launch(ViewPickerActivity.choose(this, config.view))
            },
        )
        add(valueRow(R.string.widget_row_theme, { getString(SetupDialogs.label(config.theme)) }) { open(SetupDialog.THEME) })
        add(appearanceRow())
        add(valueRow(R.string.widget_row_font, { getString(SetupDialogs.label(config.fontSize)) }) { open(SetupDialog.FONT_SIZE) })
        add(opacityRow())
        add(checkRow(R.string.widget_row_compact, null, 48, { config.compact }) { change(config.copy(compact = it)) })
        add(checkRow(R.string.widget_row_icon, R.string.widget_row_icon_hint, 68, { config.showIcon }) { change(config.copy(showIcon = it)) })
        add(valueRow(R.string.widget_row_preset, { getString(SetupDialogs.label(Preset.of(config))) }) { open(SetupDialog.PRESET) })
    }

    private fun rowTitle(label: Int) = views.text(getString(label), 16f, views.palette.ink, bold = true)

    /** A setting: its name over its current value. */
    private fun valueRow(label: Int, value: () -> String, onClick: () -> Unit): LinearLayout {
        val shown = views.text("", 14f, views.palette.muted)
        bindings.add { shown.text = value() }
        return views.row(68, onClick).apply {
            setPadding(views.dp(16), views.dp(8), views.dp(16), views.dp(8))
            addView(
                LinearLayout(context).apply {
                    orientation = LinearLayout.VERTICAL
                    addView(rowTitle(label))
                    addView(shown)
                },
            )
        }
    }

    /** Under "Same as app" the app decides: the row shows its value, greyed, and does nothing. */
    private fun appearanceRow(): View {
        val row = valueRow(
            R.string.widget_row_appearance,
            { getString(SetupDialogs.label(WidgetTheme.shownAppearance(config, choices?.appTheme ?: WidgetConfigStore.appTheme(this)))) },
        ) { open(SetupDialog.APPEARANCE) }
        bindings.add {
            val own = config.theme == ThemeChoice.MNEMORA
            row.isEnabled = own
            row.alpha = if (own) 1f else DISABLED_ALPHA
        }
        return row
    }

    private fun opacityRow(): View {
        val percent: TextView = views.text("", 14f, views.palette.muted).apply { gravity = Gravity.END }
        val slider = SeekBar(this).apply {
            max = WidgetConfig.OPAQUE
            progressTintList = ColorStateList.valueOf(views.palette.todo)
            thumbTintList = ColorStateList.valueOf(views.palette.todo)
            progressBackgroundTintList = ColorStateList.valueOf(views.palette.faint)
            contentDescription = getString(R.string.widget_row_opacity)
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(bar: SeekBar, progress: Int, fromUser: Boolean) {
                    if (fromUser) change(config.copy(opacity = progress))
                }

                override fun onStartTrackingTouch(bar: SeekBar) = Unit

                override fun onStopTrackingTouch(bar: SeekBar) = Unit
            })
        }
        bindings.add {
            if (slider.progress != config.opacity) slider.progress = config.opacity
            percent.text = getString(R.string.widget_opacity_value, config.opacity)
        }
        return LinearLayout(this).apply {
            gravity = Gravity.CENTER_VERTICAL
            minimumHeight = views.dp(48)
            setPadding(views.dp(16), 0, views.dp(20), 0)
            addView(rowTitle(R.string.widget_row_opacity))
            addView(slider, LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f))
            addView(percent, LinearLayout.LayoutParams(views.dp(46), WRAP_CONTENT))
        }
    }

    private fun checkRow(label: Int, hint: Int?, heightDp: Int, checked: () -> Boolean, onChange: (Boolean) -> Unit): View {
        val box = CheckBox(this).apply {
            isClickable = false
            isFocusable = false
            buttonTintList = views.tint()
        }
        val row = views.row(heightDp) { onChange(!checked()) }
        bindings.add {
            box.isChecked = checked()
            row.isSelected = checked()
        }
        return row.apply {
            setPadding(views.dp(16), views.dp(6), views.dp(16), views.dp(6))
            addView(
                LinearLayout(context).apply {
                    orientation = LinearLayout.VERTICAL
                    addView(rowTitle(label))
                    if (hint != null) addView(views.text(getString(hint), 14f, views.palette.muted))
                },
                LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f),
            )
            addView(box)
        }
    }

    private fun open(which: SetupDialog) {
        openDialog = which
        dialog = SetupDialogs(this, views, config) { change(it) }.create(which).apply {
            setOnDismissListener { openDialog = null }
            show()
        }
    }

    // ------------------------------------------------------------------ changes

    private fun change(next: WidgetConfig) {
        config = next
        bindings.forEach { it() }
        refreshPreview()
    }

    /** Draws the preview with the widget's own renderer; real Tasks when it can read them, samples when not. */
    private fun refreshPreview() {
        val view = config.view
        val cached = replies[view]
        if (cached != null) {
            draw(cached)
            return
        }
        io.execute {
            val reply = ReplyParser.parse(
                WidgetBridge.call(this, WidgetRequests.snapshot(view, System.currentTimeMillis(), ZoneId.systemDefault())),
            )
            runOnUiThread {
                if (isDestroyed) return@runOnUiThread
                replies[view] = reply
                // A later pick may have moved on meanwhile.
                if (view == config.view) draw(reply)
            }
        }
    }

    private fun draw(reply: Reply) {
        val shown = when (reply) {
            is Reply.Ok, Reply.ListMissing -> reply
            // Nothing real to show (not set up yet, an error): built-in sample Tasks.
            else -> Reply.Ok(SampleSnapshot.today(choices?.appTheme))
        }
        // The hills are light behind a light widget and dark behind a dark one.
        val appTheme = choices?.appTheme ?: WidgetConfigStore.appTheme(this)
        val look = WidgetTheme.resolve(config, appTheme, WidgetRenderer.phoneNight(this))
        preview?.wear(Palette.from(this, look))
        preview?.show(WidgetRenderer.render(this, shown, config))
    }

    private fun done() {
        WidgetConfigStore.put(this, appWidgetId, config)
        setResult(RESULT_OK, resultIntent())
        WidgetUpdater.signalChanged(applicationContext)
        finish()
    }

    companion object {
        /** The settings of the widget [appWidgetId], as the view picker and a widget's card open them. */
        fun intent(context: Context, appWidgetId: Int): Intent =
            Intent(context, WidgetSetupActivity::class.java)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, appWidgetId)
                // Intents that differ only in extras share a task: clear it, or another widget's
                // leftover screen comes forward.
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TASK)

        private const val STATE_CONFIG = "config"
        private const val STATE_DIALOG = "dialog"
        private const val DISABLED_ALPHA = 0.4f
    }
}
