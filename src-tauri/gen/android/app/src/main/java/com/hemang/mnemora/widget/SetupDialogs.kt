package com.hemang.mnemora.widget

import android.app.Activity
import android.app.Dialog
import android.content.res.ColorStateList
import android.graphics.drawable.ColorDrawable
import android.graphics.drawable.GradientDrawable
import android.view.Gravity
import android.view.View
import android.view.ViewGroup.LayoutParams.WRAP_CONTENT
import android.view.Window
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import androidx.annotation.RequiresApi
import com.hemang.mnemora.R

/** The settings screen's dialogs: Theme, Appearance, Font size and the preset styles. */
enum class SetupDialog { THEME, APPEARANCE, FONT_SIZE, PRESET }

/** Builds one [SetupDialog] for [config]; a pick hands the new settings to [onPick] and closes it. */
@RequiresApi(31)
class SetupDialogs(
    private val activity: Activity,
    private val views: DialogViews,
    private val config: WidgetConfig,
    private val onPick: (WidgetConfig) -> Unit,
) {
    fun create(which: SetupDialog): Dialog {
        val dialog = Dialog(activity)
        dialog.requestWindowFeature(Window.FEATURE_NO_TITLE)
        fun choose(next: WidgetConfig) {
            dialog.dismiss()
            onPick(next)
        }
        val content = when (which) {
            SetupDialog.THEME -> theme(::choose) { dialog.cancel() }
            SetupDialog.APPEARANCE -> radios(
                R.string.widget_row_appearance,
                Appearance.values().map { Option(activity.getString(label(it)), null, config.appearance == it) { choose(config.copy(appearance = it)) } },
            )
            SetupDialog.FONT_SIZE -> radios(
                R.string.widget_row_font,
                FontSize.values().map { Option(activity.getString(label(it)), null, config.fontSize == it) { choose(config.copy(fontSize = it)) } },
            )
            SetupDialog.PRESET -> radios(
                R.string.widget_row_preset,
                Preset.values().map { Option(activity.getString(label(it)), activity.getString(hint(it)), Preset.of(config) == it) { choose(it.applyTo(config)) } },
            )
        }
        dialog.setContentView(ScrollView(activity).apply { addView(content) })
        dialog.window?.apply {
            setBackgroundDrawable(ColorDrawable(0))
            val widest = activity.resources.displayMetrics.widthPixels - views.dp(48)
            setLayout(views.dp(WIDTH_DP).coerceAtMost(widest), WRAP_CONTENT)
        }
        return dialog
    }

    private class Option(val label: String, val hint: String?, val checked: Boolean, val pick: () -> Unit)

    /** A plain square-cornered list of radios, with no buttons. */
    private fun radios(title: Int, options: List<Option>): View = views.card(SQUARE_DP).apply {
        addView(views.title(activity.getString(title)))
        options.forEach { addView(views.leadingRadioRow(it.label, it.hint, it.checked, it.pick), DialogViews.fullWidth) }
        setPadding(0, 0, 0, views.dp(8))
    }

    /** The two themes, each with a small picture of a list and its name, the current one checked. */
    private fun theme(choose: (WidgetConfig) -> Unit, cancel: () -> Unit): View = views.card(ROUND_DP).apply {
        addView(views.title(activity.getString(R.string.widget_row_theme)))
        for (choice in ThemeChoice.values()) {
            val selected = config.theme == choice
            val item = LinearLayout(activity).apply {
                orientation = LinearLayout.VERTICAL
                isClickable = true
                isFocusable = true
                isSelected = selected
                setOnClickListener { choose(config.copy(theme = choice)) }
                setPadding(views.dp(16), views.dp(6), views.dp(16), views.dp(10))
            }
            item.addView(swatch(), DialogViews.fullWidth)
            val name = LinearLayout(activity).apply {
                gravity = Gravity.CENTER_VERTICAL
                setPadding(views.dp(14), views.dp(10), views.dp(14), 0)
            }
            name.addView(
                views.text(activity.getString(label(choice)), 15f, views.palette.todo, bold = true),
                LinearLayout.LayoutParams(0, WRAP_CONTENT, 1f),
            )
            if (selected) {
                name.addView(
                    ImageView(activity).apply {
                        setImageResource(R.drawable.widget_check)
                        imageTintList = ColorStateList.valueOf(views.palette.todo)
                    },
                    LinearLayout.LayoutParams(views.dp(20), views.dp(20)),
                )
            }
            item.addView(name)
            if (choice == ThemeChoice.APP) {
                item.addView(
                    views.text(activity.getString(R.string.widget_theme_same_hint), 13f, views.palette.muted).apply {
                        setPadding(views.dp(14), views.dp(2), views.dp(14), 0)
                    },
                )
            }
            addView(item, DialogViews.fullWidth)
        }
        addView(views.cancel(activity.getString(R.string.widget_cancel), cancel), DialogViews.fullWidth)
    }

    private fun block(color: Int, radiusDp: Int) = GradientDrawable().apply {
        setColor(color)
        cornerRadius = views.dp(radiusDp).toFloat()
    }

    /** A circle and two bars: a row in miniature. */
    private fun swatch() = LinearLayout(activity).apply {
        gravity = Gravity.CENTER_VERTICAL
        background = block(Palette.blend(views.palette.ink, views.surface, 0.04f), 12)
        setPadding(views.dp(14), views.dp(12), views.dp(14), views.dp(12))
        val line = Palette.withAlpha(views.palette.ink, 0.2f)
        addView(
            View(activity).apply {
                background = GradientDrawable().apply {
                    shape = GradientDrawable.OVAL
                    setStroke(views.dp(2), line)
                }
            },
            LinearLayout.LayoutParams(views.dp(18), views.dp(18)),
        )
        val bars = LinearLayout(activity).apply { orientation = LinearLayout.VERTICAL }
        bars.addView(View(activity).apply { background = block(line, 2) }, LinearLayout.LayoutParams(views.dp(110), views.dp(4)))
        bars.addView(
            View(activity).apply { background = block(line, 2) },
            LinearLayout.LayoutParams(views.dp(76), views.dp(4)).apply { topMargin = views.dp(6) },
        )
        addView(bars, LinearLayout.LayoutParams(WRAP_CONTENT, WRAP_CONTENT).apply { marginStart = views.dp(14) })
    }

    companion object {
        private const val WIDTH_DP = 312
        private const val SQUARE_DP = 4
        private const val ROUND_DP = 28

        fun label(theme: ThemeChoice) = when (theme) {
            ThemeChoice.APP -> R.string.widget_theme_same
            ThemeChoice.MNEMORA -> R.string.widget_theme_mnemora
        }

        fun label(appearance: Appearance) = when (appearance) {
            Appearance.AUTOMATIC -> R.string.widget_appearance_automatic
            Appearance.LIGHT -> R.string.widget_appearance_light
            Appearance.DARK -> R.string.widget_appearance_dark
            Appearance.TRUE_BLACK -> R.string.widget_appearance_true_black
        }

        fun label(size: FontSize) = when (size) {
            FontSize.SMALL -> R.string.widget_font_small
            FontSize.NORMAL -> R.string.widget_font_normal
            FontSize.LARGE -> R.string.widget_font_large
        }

        fun label(preset: Preset) = when (preset) {
            Preset.CUSTOM -> R.string.widget_preset_custom
            Preset.STANDARD -> R.string.widget_preset_standard
            Preset.COMPACT -> R.string.widget_preset_compact
            Preset.TRANSPARENT_DARK -> R.string.widget_preset_transparent_dark
            Preset.TRANSPARENT_WHITE -> R.string.widget_preset_transparent_white
        }

        private fun hint(preset: Preset) = when (preset) {
            Preset.CUSTOM -> R.string.widget_preset_custom_hint
            Preset.STANDARD -> R.string.widget_preset_standard_hint
            Preset.COMPACT -> R.string.widget_preset_compact_hint
            Preset.TRANSPARENT_DARK -> R.string.widget_preset_transparent_dark_hint
            Preset.TRANSPARENT_WHITE -> R.string.widget_preset_transparent_white_hint
        }
    }
}
