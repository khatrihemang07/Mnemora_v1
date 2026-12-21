package com.hemang.mnemora.widget

import android.appwidget.AppWidgetManager
import android.content.Context
import android.content.Intent
import android.text.SpannableString
import android.text.Spanned
import android.text.style.StrikethroughSpan
import android.util.TypedValue
import android.view.View
import android.widget.RemoteViews
import androidx.annotation.RequiresApi
import com.hemang.mnemora.R

/**
 * The lines of one widget's list as RemoteViews. A launcher recycles them, so every line sets every
 * property and its own tap, the ones that do nothing included.
 */
@RequiresApi(31)
class WidgetRows(
    private val context: Context,
    private val colors: WidgetColors,
    private val edge: TextEdge,
    private val config: WidgetConfig,
    private val view: String,
    private val appWidgetId: Int,
) {
    fun items(lines: List<Item>): RemoteViews.RemoteCollectionItems {
        val builder = RemoteViews.RemoteCollectionItems.Builder()
            .setHasStableIds(true)
            // A constant: a count that grew would make the list start over at the top.
            .setViewTypeCount(VIEW_TYPES)
        for (line in lines) {
            when (line) {
                // Ids follow what a line is, not where it sits, so the list keeps its place.
                is Item.Heading -> builder.addItem(id("heading:${line.text}"), heading(line))
                is Item.Task -> builder.addItem(id("task:${line.row.id}"), task(line.row))
                is Item.More -> builder.addItem(id("more"), more(line))
            }
        }
        return builder.build()
    }

    private fun id(key: String): Long = key.hashCode().toLong()

    private fun size(views: RemoteViews, id: Int, sp: Float) =
        views.setTextViewTextSize(id, TypedValue.COMPLEX_UNIT_SP, sp * config.fontSize.scale)

    private fun show(views: RemoteViews, id: Int, shown: Boolean) =
        views.setViewVisibility(id, if (shown) View.VISIBLE else View.GONE)

    private fun fill(kind: String) = Intent().putExtra(WidgetActionReceiver.EXTRA_KIND, kind)

    private fun openFill() =
        fill(WidgetActionReceiver.KIND_OPEN).putExtra(WidgetActionReceiver.EXTRA_LINK, WidgetLinks.build(view))

    private fun sheetFill(task: String) = fill(WidgetActionReceiver.KIND_SHEET)
        .putExtra(WidgetActionReceiver.EXTRA_TASK_ID, task)
        .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, appWidgetId)

    private fun group(text: String, color: Shade.() -> Int, tap: Intent, action: Intent? = null): RemoteViews {
        val views = RemoteViews(context.packageName, edge.group)
        views.setTextViewText(R.id.group_title, text)
        size(views, R.id.group_title, HEADING_SP)
        views.setViewLayoutHeight(
            R.id.group_title,
            (if (config.compact) COMPACT_HEADING_DP else HEADING_DP) * config.fontSize.scale,
            TypedValue.COMPLEX_UNIT_DIP,
        )
        colors.text(views, R.id.group_title, color)
        show(views, R.id.divider, !config.compact)
        colors.tint(views, R.id.divider, "setBackgroundTintList") { palette.divider(config.opacity) }
        views.setOnClickFillInIntent(R.id.group_title, tap)
        // Every line sets the link too: a recycled view may still show another heading's.
        show(views, R.id.group_action, action != null)
        if (action != null) {
            views.setTextViewText(R.id.group_action, context.getString(R.string.widget_reschedule))
            size(views, R.id.group_action, HEADING_SP)
            colors.text(views, R.id.group_action) { palette.danger }
            views.setOnClickFillInIntent(R.id.group_action, action)
        }
        return views
    }

    private fun heading(line: Item.Heading): RemoteViews = group(
        line.text,
        {
            when {
                // "Overdue" is ink as in the reference: only Reschedule is red.
                line.dimmed -> palette.faint
                else -> palette.ink
            }
        },
        fill(WidgetActionReceiver.KIND_NONE),
        if (line.reschedule) rescheduleFill() else null,
    )

    private fun rescheduleFill() = fill(WidgetActionReceiver.KIND_RESCHEDULE)
        .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, appWidgetId)

    /** "+N more · Open Mnemora": the end of a list that was cut; a tap opens the view in the app. */
    private fun more(line: Item.More): RemoteViews =
        group(context.getString(R.string.widget_more_open, line.hidden), { palette.todo }, openFill())

    private fun title(views: RemoteViews, row: TaskRow) {
        val text: CharSequence = if (row.ticked) {
            SpannableString(row.title).apply { setSpan(StrikethroughSpan(), 0, length, Spanned.SPAN_EXCLUSIVE_EXCLUSIVE) }
        } else {
            row.title
        }
        views.setTextViewText(R.id.row_title, text)
        size(views, R.id.row_title, ROW_SP)
        colors.text(views, R.id.row_title) { if (row.ticked) palette.muted else palette.ink }
    }

    private fun task(row: TaskRow): RemoteViews {
        val views = RemoteViews(context.packageName, if (config.compact) edge.compactRow else edge.row)
        title(views, row)
        // A struck row does nothing when tapped.
        views.setOnClickFillInIntent(
            R.id.row_root,
            if (row.ticked) fill(WidgetActionReceiver.KIND_NONE) else sheetFill(row.id),
        )
        if (config.compact) bar(views, row) else full(views, row)
        return views
    }

    private fun bar(views: RemoteViews, row: TaskRow) {
        val ring = RowFacts.bar(row)
        views.setViewVisibility(R.id.row_bar, if (ring == null) View.INVISIBLE else View.VISIBLE)
        if (ring != null) colors.tint(views, R.id.row_bar, "setBackgroundTintList") { palette.ringEdge(ring, false) }
    }

    private fun full(views: RemoteViews, row: TaskRow) {
        diamond(views, row)
        secondLine(views, row)
        colors.tint(views, R.id.divider, "setBackgroundTintList") { palette.divider(config.opacity) }
    }

    private fun diamond(views: RemoteViews, row: TaskRow) {
        // A tint (not setColorFilter) keeps a translucent fill translucent over the drawable's white.
        colors.tint(views, R.id.diamond_edge, "setImageTintList") {
            if (row.ticked) palette.faint else palette.ringEdge(row.ring, row.overdue)
        }
        // Whether a ring has a fill is the same in every look; a ticked diamond is filled grey.
        val filled = row.ticked || colors.current.palette.ringFill(row.ring) != 0
        views.setViewVisibility(R.id.diamond_fill, if (filled) View.VISIBLE else View.INVISIBLE)
        if (filled) {
            colors.tint(views, R.id.diamond_fill, "setImageTintList") {
                if (row.ticked) palette.faint else palette.ringFill(row.ring)
            }
        }
        show(views, R.id.diamond_check, row.ticked)
        colors.tint(views, R.id.diamond_check, "setImageTintList") { palette.card }
        // The diamond ticks; TalkBack says what it ticks.
        views.setContentDescription(R.id.diamond, context.getString(R.string.widget_complete_task, row.title))
        val tick = if (row.ticked) {
            fill(WidgetActionReceiver.KIND_NONE)
        } else {
            fill(WidgetActionReceiver.KIND_TICK)
                .putExtra(WidgetActionReceiver.EXTRA_TASK_ID, row.id)
                .putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, appWidgetId)
        }
        views.setOnClickFillInIntent(R.id.diamond, tick)
    }

    /** The date, Repeat, notes and Comments on the left, the List on the right. */
    private fun secondLine(views: RemoteViews, row: TaskRow) {
        show(views, R.id.row_meta, RowFacts.hasSecondLine(row))
        val date = row.date
        val tone = date?.tone ?: DateTone.NORMAL
        show(views, R.id.row_date_icon, date != null)
        show(views, R.id.row_date, date != null)
        val timeOnly = date?.timeOnly == true
        views.setImageViewResource(R.id.row_date_icon, if (timeOnly) R.drawable.widget_clock else R.drawable.qa_calendar)
        views.setTextViewText(R.id.row_date, date?.text.orEmpty())
        size(views, R.id.row_date, META_SP)
        colors.text(views, R.id.row_date) { palette.dateColor(tone) }
        colors.tint(views, R.id.row_date_icon, "setImageTintList") { palette.dateColor(tone) }

        show(views, R.id.row_repeat, row.repeats)
        colors.tint(views, R.id.row_repeat, "setImageTintList") { palette.dateColor(tone) }
        show(views, R.id.row_notes, row.hasNotes)
        colors.tint(views, R.id.row_notes, "setImageTintList") { palette.faint }
        show(views, R.id.row_comment_icon, row.comments > 0)
        show(views, R.id.row_comments, row.comments > 0)
        colors.tint(views, R.id.row_comment_icon, "setImageTintList") { palette.faint }
        views.setTextViewText(R.id.row_comments, row.comments.toString())
        size(views, R.id.row_comments, META_SP)
        colors.text(views, R.id.row_comments) { palette.faint }

        // A parent's `⤷ done/total`, and a flat Sub-task's "↳ Parent" if there is room after the facts.
        val count = RowFacts.childCount(row)
        show(views, R.id.row_children_icon, count != null)
        show(views, R.id.row_children, count != null)
        colors.tint(views, R.id.row_children_icon, "setImageTintList") { palette.faint }
        views.setTextViewText(R.id.row_children, count.orEmpty())
        size(views, R.id.row_children, META_SP)
        colors.text(views, R.id.row_children) { palette.faint }
        if (count != null) {
            views.setContentDescription(R.id.row_children, context.getString(R.string.widget_subtasks_done, row.childDone, row.childTotal))
        }
        show(views, R.id.row_parent_icon, row.parentTitle != null)
        show(views, R.id.row_parent, row.parentTitle != null)
        colors.tint(views, R.id.row_parent_icon, "setImageTintList") { palette.faint }
        views.setTextViewText(R.id.row_parent, row.parentTitle.orEmpty())
        size(views, R.id.row_parent, META_SP)
        colors.text(views, R.id.row_parent) { palette.faint }

        val list = row.list
        val glyph = list?.let { RowFacts.glyph(it) }
        show(views, R.id.row_list, list != null)
        show(views, R.id.row_list_emoji, glyph is ListGlyph.Emoji)
        show(views, R.id.row_list_icon, glyph == ListGlyph.Inbox || glyph == ListGlyph.PlainList)
        views.setTextViewText(R.id.row_list, list?.name.orEmpty())
        size(views, R.id.row_list, META_SP)
        colors.text(views, R.id.row_list) { palette.faint }
        views.setTextViewText(R.id.row_list_emoji, (glyph as? ListGlyph.Emoji)?.text.orEmpty())
        size(views, R.id.row_list_emoji, META_SP)
        colors.text(views, R.id.row_list_emoji) { palette.faint }
        val inbox = glyph == ListGlyph.Inbox
        views.setImageViewResource(R.id.row_list_icon, if (inbox) R.drawable.qa_inbox else R.drawable.qa_list)
        colors.tint(views, R.id.row_list_icon, "setImageTintList") { if (inbox) palette.todo else palette.faint }
    }

    private companion object {
        /** More than the layouts one list can mix, and never changing. */
        const val VIEW_TYPES = 8
        const val ROW_SP = 13.5f
        const val META_SP = 11f
        const val HEADING_SP = 12.5f
        const val HEADING_DP = 40f
        const val COMPACT_HEADING_DP = 22f
    }
}
