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
    /** The card's own colour, kept when [forWallpaper] drops the background. */
    @ColorInt val card: Int = background,
    /** Row dividers. */
    @ColorInt val line: Int = surface2,
    @ColorInt val success: Int = todo,
    @ColorInt val warningInk: Int = warning,
    @ColorInt val hueAi: Int = accent,
) {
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

    /** With no card the secondary text has no surface to contrast with, so it steps up one level. */
    fun forWallpaper(): Palette = copy(
        background = 0,
        muted = blend(ink, muted, 0.5f),
        faint = muted,
    )

    companion object {
        /**
         * The palette for [look]. [bare] is a widget at 0% opacity: the same text colours straight on
         * the wallpaper (a soft shadow or glow in the layout keeps them readable), so the look still
         * means light or dark text.
         */
        fun from(context: Context, look: Look, bare: Boolean = false): Palette {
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
                    line = c(R.color.widget_light_line), success = c(R.color.widget_light_success), warningInk = c(R.color.widget_light_warning_ink), hueAi = c(R.color.widget_light_hue_ai),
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
                    line = c(R.color.widget_dark_line), success = c(R.color.widget_dark_success), warningInk = c(R.color.widget_dark_warning_ink), hueAi = c(R.color.widget_dark_hue_ai),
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
                    line = c(R.color.widget_oled_line), success = c(R.color.widget_oled_success), warningInk = c(R.color.widget_oled_warning_ink), hueAi = c(R.color.widget_oled_hue_ai),
                )
            }
            return if (bare) palette.forWallpaper() else palette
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
