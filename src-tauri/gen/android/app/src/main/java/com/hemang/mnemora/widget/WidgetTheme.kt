package com.hemang.mnemora.widget

/** What a Todo widget's Theme setting can be. */
enum class ThemeChoice(val key: String) {
    /** Follows Settings ▸ Theme in the app. */
    APP("app"),

    /** Mnemora's colours, light or dark as [Appearance] says. */
    MNEMORA("mnemora"),
    ;

    companion object {
        /** Reads a stored key; anything unknown is [APP]. */
        fun fromKey(key: String?): ThemeChoice = values().firstOrNull { it.key == key } ?: APP
    }
}

/** Light or dark under the Mnemora theme. */
enum class Appearance(val key: String) {
    /** Follows the phone's night mode. */
    AUTOMATIC("automatic"),
    LIGHT("light"),
    DARK("dark"),
    TRUE_BLACK("oled"),
    ;

    companion object {
        /** Reads a stored key (also the app's theme keys); anything unknown is [AUTOMATIC]. */
        fun fromKey(key: String?): Appearance = values().firstOrNull { it.key == key } ?: AUTOMATIC
    }
}

/** The look a widget is actually drawn in. */
enum class Look { LIGHT, DARK, TRUE_BLACK }

/** How large a Todo widget's text is, on top of the phone's own font size. */
enum class FontSize(val key: String, val scale: Float) {
    SMALL("small", 0.87f),
    NORMAL("normal", 1f),
    LARGE("large", 1.15f),
    ;

    companion object {
        /** Reads a stored key; anything unknown is [NORMAL]. */
        fun fromKey(key: String?): FontSize = values().firstOrNull { it.key == key } ?: NORMAL
    }
}

object WidgetTheme {
    /**
     * The appearance a widget shows, and what the settings row says: under "Same as app" it is the
     * app's Settings ▸ Theme ([appTheme]: `light`, `dark`, `oled` or `system`), where `system`, or a
     * theme not yet known (the app has not run), is Automatic.
     */
    fun shownAppearance(config: WidgetConfig, appTheme: String?): Appearance =
        if (config.theme == ThemeChoice.APP) Appearance.fromKey(appTheme) else config.appearance

    /** The look for a widget's settings; Automatic is decided by the phone's night mode. */
    fun resolve(config: WidgetConfig, appTheme: String?, phoneNight: Boolean): Look =
        when (shownAppearance(config, appTheme)) {
            Appearance.LIGHT -> Look.LIGHT
            Appearance.DARK -> Look.DARK
            Appearance.TRUE_BLACK -> Look.TRUE_BLACK
            Appearance.AUTOMATIC -> if (phoneNight) Look.DARK else Look.LIGHT
        }

    /**
     * Whether the look follows the phone's night mode. Such a widget is drawn in both looks, and
     * the launcher picks one itself when night mode flips, with no redraw.
     */
    fun followsPhone(config: WidgetConfig, appTheme: String?): Boolean =
        shownAppearance(config, appTheme) == Appearance.AUTOMATIC

    /** Whether a look is a dark one (its Priority colours are the lighter set). */
    fun isDark(look: Look): Boolean = look != Look.LIGHT
}
