package com.hemang.mnemora.widget

import android.content.Context
import androidx.annotation.ColorInt
import androidx.core.content.ContextCompat
import com.hemang.mnemora.R

/** The Todo widget's colours, hand-converted from the theme tokens (`values/widget_themes.xml`). */
data class Palette(
    @ColorInt val background: Int,
    @ColorInt val surface2: Int,
    @ColorInt val ink: Int,
    @ColorInt val muted: Int,
    @ColorInt val faint: Int,
    @ColorInt val danger: Int,
    @ColorInt val warning: Int,
    @ColorInt val accent: Int,
    @ColorInt val todo: Int,
    @ColorInt val onTodo: Int = 0xFFFFFFFF.toInt(),
    /** The card's own colour, before its opacity. */
    @ColorInt val card: Int = background,
    @ColorInt val success: Int = todo,
    @ColorInt val warningInk: Int = warning,
    @ColorInt val hueAi: Int = accent,
    /** A raised surface, as the app's `--pop`: the Quick add card, its menus and sheets. */
    @ColorInt val pop: Int = surface2,
    @ColorInt val line: Int = surface2,
    @ColorInt val lineStrong: Int = faint,
    /** The app's `--active` wash: a chip, a field, a pressed row. See-through. */
    @ColorInt val active: Int = 0,
    /** The dim behind the card and the sheets. */
    @ColorInt val scrim: Int = 0,
) {
    /**
     * The highlight on a word the title field read: one dark red in both themes, as the app's
     * `--capture-mark` (#6C2220).
     */
    @ColorInt
    val captureMark: Int = 0xFF6C2220.toInt()

    /** The letters on [captureMark]: white. */
    @ColorInt
    val onCaptureMark: Int = 0xFFFFFFFF.toInt()

    /** The colour of a row's date, as the app colours a When (`WHEN_TONE_TEXT` in `dates.ts`). */
    @ColorInt
    fun dateColor(tone: DateTone): Int = when (tone) {
        DateTone.NORMAL -> faint
        DateTone.OVERDUE -> danger
        DateTone.TODAY -> success
        DateTone.TOMORROW -> warningInk
        DateTone.WEEK -> hueAi
    }

    /** The diamond's edge colour for a Priority ring; an Overdue Task with none gets a reddish edge. */
    @ColorInt
    fun ringEdge(ring: String, overdue: Boolean): Int = when (ring) {
        "p1" -> danger
        "p2" -> warning
        "p3" -> accent
        else -> if (overdue) blend(danger, faint, 0.7f) else faint
    }

    /** The diamond's soft fill for a Priority ring, or 0 for none. */
    @ColorInt
    fun ringFill(ring: String): Int = when (ring) {
        "p1" -> withAlpha(danger, 0.12f)
        "p2" -> withAlpha(warning, 0.14f)
        "p3" -> withAlpha(accent, 0.14f)
        else -> 0
    }

    /**
     * A card that lets the wallpaper through (opacity under 100%) has less to contrast with, so the
     * secondary text steps up towards the ink.
     */
    fun seeThrough(): Palette = copy(
        muted = blend(ink, muted, 0.7f),
        faint = blend(ink, muted, 0.45f),
    )

    /** Row dividers on a card of [opacity] percent: a faint ink, fainter on bare wallpaper. */
    @ColorInt
    fun divider(opacity: Int): Int =
        withAlpha(ink, DIVIDER_BARE + (DIVIDER_SOLID - DIVIDER_BARE) * opacity / WidgetConfig.OPAQUE)

    companion object {
        private const val DIVIDER_SOLID = 0.1f
        private const val DIVIDER_BARE = 0.06f

        /** The palette for [look]. A widget that is [translucent] steps its secondary text up. */
        fun from(context: Context, look: Look, translucent: Boolean = false): Palette {
            fun c(id: Int) = ContextCompat.getColor(context, id)
            val palette = when (look) {
                Look.LIGHT -> Palette(
                    c(R.color.widget_light_bg),
                    c(R.color.widget_light_surface2),
                    c(R.color.widget_light_ink),
                    c(R.color.widget_light_muted),
                    c(R.color.widget_light_faint),
                    c(R.color.widget_light_danger),
                    c(R.color.widget_light_warning),
                    c(R.color.widget_light_accent),
                    c(R.color.widget_light_todo),
                    c(R.color.widget_light_on_todo),
                    success = c(R.color.widget_light_success), warningInk = c(R.color.widget_light_warning_ink), hueAi = c(R.color.widget_light_hue_ai),
                    pop = c(R.color.widget_light_pop), line = c(R.color.widget_light_line), lineStrong = c(R.color.widget_light_line_strong),
                    active = c(R.color.widget_light_active), scrim = c(R.color.widget_light_scrim),
                )
                Look.DARK -> Palette(
                    c(R.color.widget_dark_bg),
                    c(R.color.widget_dark_surface2),
                    c(R.color.widget_dark_ink),
                    c(R.color.widget_dark_muted),
                    c(R.color.widget_dark_faint),
                    c(R.color.widget_dark_danger),
                    c(R.color.widget_dark_warning),
                    c(R.color.widget_dark_accent),
                    c(R.color.widget_dark_todo),
                    c(R.color.widget_dark_on_todo),
                    success = c(R.color.widget_dark_success), warningInk = c(R.color.widget_dark_warning_ink), hueAi = c(R.color.widget_dark_hue_ai),
                    pop = c(R.color.widget_dark_pop), line = c(R.color.widget_dark_line), lineStrong = c(R.color.widget_dark_line_strong),
                    active = c(R.color.widget_dark_active), scrim = c(R.color.widget_dark_scrim),
                )
                Look.TRUE_BLACK -> Palette(
                    c(R.color.widget_oled_bg),
                    c(R.color.widget_oled_surface2),
                    c(R.color.widget_oled_ink),
                    c(R.color.widget_oled_muted),
                    c(R.color.widget_oled_faint),
                    c(R.color.widget_oled_danger),
                    c(R.color.widget_oled_warning),
                    c(R.color.widget_oled_accent),
                    c(R.color.widget_oled_todo),
                    c(R.color.widget_oled_on_todo),
                    success = c(R.color.widget_oled_success), warningInk = c(R.color.widget_oled_warning_ink), hueAi = c(R.color.widget_oled_hue_ai),
                    pop = c(R.color.widget_oled_pop), line = c(R.color.widget_oled_line), lineStrong = c(R.color.widget_oled_line_strong),
                    active = c(R.color.widget_oled_active), scrim = c(R.color.widget_oled_scrim),
                )
            }
            return if (translucent) palette.seeThrough() else palette
        }

        @ColorInt
        fun withAlpha(@ColorInt color: Int, alpha: Float): Int =
            (color and 0x00FFFFFF) or ((alpha * 255).toInt().coerceIn(0, 255) shl 24)

        /** [a] weighted [weightA] against [b], both opaque. */
        @ColorInt
        fun blend(@ColorInt a: Int, @ColorInt b: Int, weightA: Float): Int {
            fun mix(shift: Int): Int {
                val x = (a shr shift) and 0xFF
                val y = (b shr shift) and 0xFF
                return (x * weightA + y * (1 - weightA)).toInt().coerceIn(0, 255)
            }
            return (0xFF shl 24) or (mix(16) shl 16) or (mix(8) shl 8) or mix(0)
        }
    }
}
