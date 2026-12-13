package com.hemang.mnemora.widget

/**
 * The ready-made looks of "Use a preset style". Each sets Theme, Appearance, Opacity and Compact
 * mode; the view, Font size and the Mnemora icon are left alone. Nothing is stored: the preset shown
 * is whichever one the current values match.
 */
enum class Preset {
    CUSTOM,
    STANDARD,
    COMPACT,
    TRANSPARENT_DARK,
    TRANSPARENT_WHITE,
    ;

    fun applyTo(config: WidgetConfig): WidgetConfig {
        fun mnemora(appearance: Appearance, opacity: Int, compact: Boolean = false) = config.copy(
            theme = ThemeChoice.MNEMORA, appearance = appearance, opacity = opacity, compact = compact,
        )
        return when (this) {
            CUSTOM -> config
            STANDARD -> mnemora(Appearance.AUTOMATIC, WidgetConfig.OPAQUE)
            COMPACT -> mnemora(Appearance.AUTOMATIC, WidgetConfig.OPAQUE, compact = true)
            TRANSPARENT_DARK -> mnemora(Appearance.DARK, 70)
            TRANSPARENT_WHITE -> mnemora(Appearance.LIGHT, 0)
        }
    }

    companion object {
        fun of(config: WidgetConfig): Preset =
            values().firstOrNull { it != CUSTOM && it.applyTo(config) == config } ?: CUSTOM
    }
}
