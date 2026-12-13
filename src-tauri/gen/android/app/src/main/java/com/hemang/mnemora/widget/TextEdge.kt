package com.hemang.mnemora.widget

import com.hemang.mnemora.R

/**
 * How the widget's text is edged. On a card there is no edge; at 0% opacity the text sits on the
 * wallpaper, so dark looks get a soft dark shadow and light looks a soft light glow (RemoteViews
 * cannot set either at draw time, hence a layout set each).
 */
enum class TextEdge(val card: Int, val row: Int, val compactRow: Int, val group: Int) {
    NONE(R.layout.widget_card, R.layout.widget_row, R.layout.widget_row_compact, R.layout.widget_group),
    SHADOW(R.layout.widget_card_shadow, R.layout.widget_row_shadow, R.layout.widget_row_compact_shadow, R.layout.widget_group_shadow),
    GLOW(R.layout.widget_card_glow, R.layout.widget_row_glow, R.layout.widget_row_compact_glow, R.layout.widget_group_glow),
    ;

    companion object {
        fun of(opacity: Int, look: Look): TextEdge = when {
            opacity > 0 -> NONE
            WidgetTheme.isDark(look) -> SHADOW
            else -> GLOW
        }
    }
}
