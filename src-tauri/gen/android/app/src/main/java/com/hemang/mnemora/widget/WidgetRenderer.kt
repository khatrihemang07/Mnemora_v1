package com.hemang.mnemora.widget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.util.TypedValue
import android.view.View
import android.widget.RemoteViews
import androidx.annotation.RequiresApi
import com.hemang.mnemora.BuildConfig
import com.hemang.mnemora.MainActivity
import com.hemang.mnemora.R

/** Turns a bridge [Reply] into the card the home screen shows. Android 12+ only (ADR 0015). */
@RequiresApi(31)
object WidgetRenderer {
    private const val TITLE_SP = 14f
    private const val COMPACT_TITLE_SP = 12f
    private const val MESSAGE_TITLE_SP = 16f
    private const val MESSAGE_LINE_SP = 13f
    private const val HEADER_DP = 45f
    private const val COMPACT_HEADER_DP = 26f
    private const val HEADER_START_DP = 6
    private const val COMPACT_HEADER_START_DP = 8
    private const val APP_ICON_DP = 20f
    private const val COMPACT_APP_ICON_DP = 15f
    private const val ADD_DP = 20f
    private const val COMPACT_ADD_DP = 14f
    private const val ADD_ICON_DP = 14f
    private const val COMPACT_ADD_ICON_DP = 10f

    /** How much of the ink lifts the header off the list. */
    private const val HEADER_WASH = 0.07f

    /** The card with skeleton rows, shown until the first real draw. */
    fun loading(context: Context): RemoteViews = RemoteViews(context.packageName, R.layout.widget_skeleton)

    /** Whether the phone is in night mode right now. */
    fun phoneNight(context: Context): Boolean =
        context.resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK ==
            Configuration.UI_MODE_NIGHT_YES

    /** The colours a widget wears: its own settings, with "Same as app" read from the last reply. */
    private fun colorsOf(context: Context, reply: Reply, config: WidgetConfig): WidgetColors {
        // The app's theme is known from a reply; failures use the last one seen.
        val appTheme = (reply as? Reply.Ok)?.snapshot?.appTheme ?: WidgetConfigStore.appTheme(context)
        return WidgetColors.of(context, appTheme, config, phoneNight(context))
    }

    /**
     * Draws [reply] for the widget [appWidgetId] as its [config] says. The same function draws the
     * settings screen's preview (no widget id, so nothing is tappable), so what you pick is what you
     * get. [scrollToTop] is for a view that was not the one drawn last; otherwise the list stays put.
     */
    fun render(
        context: Context,
        reply: Reply,
        config: WidgetConfig,
        appWidgetId: Int = AppWidgetManager.INVALID_APPWIDGET_ID,
        scrollToTop: Boolean = false,
    ): RemoteViews {
        val colors = colorsOf(context, reply, config)
        // The text edge is a layout choice, so it follows the look as drawn; a flip of night mode
        // changes it only at the next draw.
        val edge = TextEdge.of(config.opacity, colors.current.look)
        val views = RemoteViews(context.packageName, edge.card)
        val alpha = config.opacity / WidgetConfig.OPAQUE.toFloat()
        colors.tint(views, R.id.root, "setBackgroundTintList") { Palette.withAlpha(palette.card, alpha) }
        views.setViewVisibility(R.id.sandbox_tag, if (BuildConfig.SANDBOX) View.VISIBLE else View.GONE)
        when (reply) {
            is Reply.Ok -> ok(context, views, colors, edge, config, reply.snapshot, appWidgetId, scrollToTop)
            Reply.NotSetUp -> message(
                views, colors, config, openApp(context),
                context.getString(R.string.widget_not_set_up_title),
                context.getString(R.string.widget_not_set_up_line),
            )
            Reply.NeedsUpdate -> message(
                views, colors, config, openApp(context),
                context.getString(R.string.widget_needs_update_title),
                context.getString(R.string.widget_needs_update_line),
            )
            // Tapping it opens the settings, to point the widget somewhere else.
            Reply.ListMissing -> message(
                views, colors, config,
                if (appWidgetId != AppWidgetManager.INVALID_APPWIDGET_ID) setupIntent(context, appWidgetId) else openApp(context),
                context.getString(R.string.widget_list_deleted_title),
                context.getString(R.string.widget_list_deleted_line),
            )
            Reply.Failed -> message(
                views, colors, config, openApp(context),
                context.getString(R.string.widget_failed_title),
                context.getString(R.string.widget_failed_line),
            )
        }
        return views
    }

    /** Opens the settings screen for one widget (a deleted List's card). */
    private fun setupIntent(context: Context, appWidgetId: Int): PendingIntent {
        val intent = WidgetSetupActivity.intent(context, appWidgetId)
        // The widget id is the request code: each widget gets its own PendingIntent.
        return PendingIntent.getActivity(
            context, appWidgetId, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    /** A status or error: the card without its header, one centred message with its own tap. */
    private fun message(
        views: RemoteViews,
        colors: WidgetColors,
        config: WidgetConfig,
        tap: PendingIntent,
        title: String,
        line: String,
    ) {
        views.setViewVisibility(R.id.header, View.GONE)
        views.setViewVisibility(R.id.list, View.GONE)
        showMessage(views, colors, config, tap, title, line)
    }

    private fun showMessage(
        views: RemoteViews,
        colors: WidgetColors,
        config: WidgetConfig,
        tap: PendingIntent,
        title: String,
        line: String,
        icon: Boolean = false,
    ) {
        views.setViewVisibility(R.id.message, View.VISIBLE)
        views.setViewVisibility(R.id.message_icon, if (icon) View.VISIBLE else View.GONE)
        if (icon) {
            colors.tint(views, R.id.message_icon, "setImageTintList") { palette.muted }
            colors.tint(views, R.id.message_icon, "setBackgroundTintList") { Palette.withAlpha(palette.ink, 0.1f) }
        }
        views.setOnClickPendingIntent(R.id.message, tap)
        views.setTextViewText(R.id.message_title, title)
        views.setTextViewTextSize(R.id.message_title, TypedValue.COMPLEX_UNIT_SP, MESSAGE_TITLE_SP * config.fontSize.scale)
        colors.text(views, R.id.message_title) { palette.ink }
        views.setTextViewText(R.id.message_line, line)
        views.setTextViewTextSize(R.id.message_line, TypedValue.COMPLEX_UNIT_SP, MESSAGE_LINE_SP * config.fontSize.scale)
        colors.text(views, R.id.message_line) { palette.muted }
    }

    private fun ok(
        context: Context,
        views: RemoteViews,
        colors: WidgetColors,
        edge: TextEdge,
        config: WidgetConfig,
        snapshot: Snapshot,
        appWidgetId: Int,
        scrollToTop: Boolean,
    ) {
        header(context, views, colors, config, snapshot, appWidgetId)
        val empty = snapshot.empty
        if (empty != null) {
            views.setViewVisibility(R.id.list, View.GONE)
            showMessage(views, colors, config, openApp(context), empty.title, empty.line, icon = true)
            return
        }
        views.setViewVisibility(R.id.message, View.GONE)
        views.setViewVisibility(R.id.list, View.VISIBLE)
        // Row taps are broadcasts to the receiver; each row's fill-in says which part was tapped.
        views.setPendingIntentTemplate(R.id.list, rowTemplate(context))
        val lines = RowItems.flatten(snapshot.view, snapshot.groups)
        views.setRemoteAdapter(R.id.list, WidgetRows(context, colors, edge, config, snapshot.view, appWidgetId).items(lines))
        // Only when the view changed: a redraw after a tick must leave the list where it is.
        if (scrollToTop) views.setScrollPosition(R.id.list, 0)
    }

    private fun header(
        context: Context,
        views: RemoteViews,
        colors: WidgetColors,
        config: WidgetConfig,
        snapshot: Snapshot,
        appWidgetId: Int,
    ) {
        val compact = config.compact
        views.setViewVisibility(R.id.header, View.VISIBLE)
        views.setViewLayoutHeight(R.id.header, if (compact) COMPACT_HEADER_DP else HEADER_DP, TypedValue.COMPLEX_UNIT_DIP)
        // A short header sits higher in the card's rounded corner: step in far enough to clear it.
        val start = if (compact) COMPACT_HEADER_START_DP else HEADER_START_DP
        views.setViewPadding(R.id.header, (start * context.resources.displayMetrics.density).toInt(), 0, 0, 0)
        val wash = HEADER_WASH * config.opacity / WidgetConfig.OPAQUE
        colors.tint(views, R.id.header, "setBackgroundTintList") { Palette.withAlpha(palette.ink, wash) }

        views.setViewVisibility(R.id.app_icon, if (config.showIcon) View.VISIBLE else View.GONE)
        val appIcon = if (compact) COMPACT_APP_ICON_DP else APP_ICON_DP
        views.setViewLayoutWidth(R.id.app_icon, appIcon, TypedValue.COMPLEX_UNIT_DIP)
        views.setViewLayoutHeight(R.id.app_icon, appIcon, TypedValue.COMPLEX_UNIT_DIP)
        views.setImageViewResource(
            R.id.app_icon,
            if (BuildConfig.SANDBOX) R.mipmap.ic_launcher_sandbox else R.mipmap.ic_launcher,
        )

        views.setTextViewText(R.id.title, snapshot.title)
        val titleSp = (if (compact) COMPACT_TITLE_SP else TITLE_SP) * config.fontSize.scale
        views.setTextViewTextSize(R.id.title, TypedValue.COMPLEX_UNIT_SP, titleSp)
        colors.text(views, R.id.title) { palette.todo }
        colors.tint(views, R.id.chevron, "setImageTintList") { palette.todo }
        views.setContentDescription(R.id.view_button, context.getString(R.string.widget_change_view, snapshot.title))

        val add = if (compact) COMPACT_ADD_DP else ADD_DP
        val icon = if (compact) COMPACT_ADD_ICON_DP else ADD_ICON_DP
        for ((id, size) in listOf(R.id.add_circle to add, R.id.add_icon to icon)) {
            views.setViewLayoutWidth(id, size, TypedValue.COMPLEX_UNIT_DIP)
            views.setViewLayoutHeight(id, size, TypedValue.COMPLEX_UNIT_DIP)
        }
        colors.tint(views, R.id.add_circle, "setImageTintList") { palette.todo }
        // A dark glyph on the accent circle, as in the reference; the light look keeps its white.
        colors.tint(views, R.id.add_icon, "setImageTintList") { if (look == Look.LIGHT) palette.onTodo else palette.background }

        // The settings preview is not a real widget: nothing in it opens anything.
        if (appWidgetId == AppWidgetManager.INVALID_APPWIDGET_ID) return
        views.setOnClickPendingIntent(R.id.app_icon, openApp(context))
        views.setOnClickPendingIntent(R.id.view_button, WidgetActionReceiver.pickView(context, appWidgetId))
        views.setOnClickPendingIntent(R.id.add, WidgetActionReceiver.quickAdd(context, snapshot.view, appWidgetId))
    }

    /** The rows' broadcast to the receiver. Explicit, so it is safe even though it is mutable. */
    private fun rowTemplate(context: Context): PendingIntent =
        PendingIntent.getBroadcast(
            context,
            3,
            Intent(context, WidgetActionReceiver::class.java).setAction(WidgetActionReceiver.ACTION_ROW),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE,
        )

    /** Opens the app. The explicit component keeps Production and Sandbox apart. */
    private fun openApp(context: Context): PendingIntent {
        val intent = Intent(context, MainActivity::class.java)
            .setAction(Intent.ACTION_MAIN)
            .addCategory(Intent.CATEGORY_LAUNCHER)
        // Immutable: rows use their own mutable template (ACTION_ROW), not this one.
        return PendingIntent.getActivity(
            context, 0, intent, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }
}
