package com.hemang.mnemora.widget

import android.content.Context
import org.json.JSONObject

/** One Todo widget's own settings: what it shows and how it looks. */
data class WidgetConfig(
    /** `today`, `upcoming`, `inbox`, `all` or `list:<id>`. */
    val view: String = DEFAULT_VIEW,
    val theme: ThemeChoice = ThemeChoice.APP,
    /** Used under [ThemeChoice.MNEMORA] only. */
    val appearance: Appearance = Appearance.AUTOMATIC,
    /** How opaque the card is, 0 to 100 percent. */
    val opacity: Int = OPAQUE,
    val fontSize: FontSize = FontSize.NORMAL,
    /** One-line rows with a Priority bar and no tick. */
    val compact: Boolean = false,
    /** The Mnemora icon in the header, which opens the app. */
    val showIcon: Boolean = false,
) {
    fun toJson(): String = JSONObject()
        .put("view", view)
        .put("theme", theme.key)
        .put("appearance", appearance.key)
        .put("opacity", opacity)
        .put("font_size", fontSize.key)
        .put("compact", compact)
        .put("show_icon", showIcon)
        .toString()

    companion object {
        const val DEFAULT_VIEW = "today"
        const val OPAQUE = 100

        /** What the old See-through background was. */
        private const val SEE_THROUGH_OPACITY = 72

        private val FIXED_VIEWS = setOf("today", "upcoming", "inbox", "all")

        fun isView(view: String?): Boolean =
            view != null && (view in FIXED_VIEWS || (view.startsWith("list:") && view.length > 5))

        /**
         * Reads stored settings, those saved before v0.2.16 included. Never throws: anything
         * missing or unreadable is the default.
         */
        fun fromJson(json: String?): WidgetConfig {
            if (json == null) return WidgetConfig()
            return try {
                val o = JSONObject(json)
                val view = o.optString("view")
                val theme = o.optString("theme")
                // Old settings named the look in "theme" ("light", "dark", "oled").
                val oldLook = Appearance.fromKey(theme).takeIf { it != Appearance.AUTOMATIC }
                WidgetConfig(
                    view = if (isView(view)) view else DEFAULT_VIEW,
                    theme = if (oldLook != null) ThemeChoice.MNEMORA else ThemeChoice.fromKey(theme),
                    appearance = oldLook ?: Appearance.fromKey(o.optString("appearance")),
                    opacity = if (o.has("opacity")) {
                        o.optInt("opacity", OPAQUE).coerceIn(0, OPAQUE)
                    } else {
                        oldOpacity(o.optString("background"))
                    },
                    fontSize = FontSize.fromKey(o.optString("font_size")),
                    compact = o.optBoolean("compact"),
                    showIcon = o.optBoolean("show_icon"),
                )
            } catch (e: Exception) {
                WidgetConfig()
            }
        }

        /** The old Background setting (Solid, See-through, None) as an opacity. */
        private fun oldOpacity(background: String): Int = when (background) {
            "see_through" -> SEE_THROUGH_OPACITY
            "none" -> 0
            else -> OPAQUE
        }
    }
}

/**
 * Per-widget settings, kept on the Android side keyed by appWidgetId. They stay out of the app's
 * shared settings file on purpose: no write races with the app.
 */
object WidgetConfigStore {
    private const val FILE = "todo_widget_config"

    private fun key(id: Int) = "config_$id"

    private fun prefs(context: Context) =
        context.applicationContext.getSharedPreferences(FILE, Context.MODE_PRIVATE)

    /** The widget's settings, or the defaults when it has none yet. */
    fun get(context: Context, id: Int): WidgetConfig =
        WidgetConfig.fromJson(prefs(context).getString(key(id), null))

    fun put(context: Context, id: Int, config: WidgetConfig) {
        prefs(context).edit().putString(key(id), config.toJson()).apply()
    }

    private fun drawnKey(id: Int) = "drawn_$id"

    /** The view the widget's list was last drawn with, or null: the list goes to the top only when it changes. */
    fun drawnView(context: Context, id: Int): String? = prefs(context).getString(drawnKey(id), null)

    fun rememberDrawnView(context: Context, id: Int, view: String) {
        if (view != drawnView(context, id)) prefs(context).edit().putString(drawnKey(id), view).apply()
    }

    /** Makes the next draw start the list at the top, after a view was picked. */
    fun forgetDrawnView(context: Context, id: Int) {
        prefs(context).edit().remove(drawnKey(id)).apply()
    }

    /** Forgets the settings of removed widgets. */
    fun remove(context: Context, ids: IntArray) {
        val edit = prefs(context).edit()
        ids.forEach { edit.remove(key(it)).remove(drawnKey(it)) }
        edit.apply()
    }

    /** Drops the settings of every widget not in [liveIds]: a safety net if a removal broadcast was missed. */
    fun retainOnly(context: Context, liveIds: IntArray) {
        val prefs = prefs(context)
        val live = liveIds.flatMap { listOf(key(it), drawnKey(it)) }.toSet()
        val stale = prefs.all.keys.filter { (it.startsWith("config_") || it.startsWith("drawn_")) && it !in live }
        if (stale.isEmpty()) return
        val edit = prefs.edit()
        stale.forEach { edit.remove(it) }
        edit.apply()
    }

    /** The app's Settings ▸ Theme as last seen in a reply, so error states can still wear it. */
    fun appTheme(context: Context): String? = prefs(context).getString("app_theme", null)

    fun rememberAppTheme(context: Context, theme: String?) {
        if (theme != null && theme != appTheme(context)) {
            prefs(context).edit().putString("app_theme", theme).apply()
        }
    }

    /** Moves settings when the system restores widgets under new ids. */
    fun move(context: Context, oldIds: IntArray, newIds: IntArray) {
        val prefs = prefs(context)
        val edit = prefs.edit()
        oldIds.zip(newIds).forEach { (old, new) ->
            prefs.getString(key(old), null)?.let { edit.putString(key(new), it) }
            edit.remove(key(old))
        }
        edit.apply()
    }
}
