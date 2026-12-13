package com.hemang.mnemora.widget

import android.graphics.Color
import android.view.Window
import android.view.WindowManager
import androidx.annotation.RequiresApi
import androidx.core.view.WindowCompat

/** The window of a dialog over home that draws its own dim: the whole screen, system bars included. */
object DialogWindow {
    @RequiresApi(31)
    fun edgeToEdge(window: Window) {
        WindowCompat.setDecorFitsSystemWindows(window, false)
        // vivo's 3-button bar kept its own background over the dim with contrast off alone, so the
        // window also reaches past the bars and draws no background of theirs.
        window.addFlags(WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS)
        window.isNavigationBarContrastEnforced = false
        @Suppress("DEPRECATION")
        window.navigationBarColor = Color.TRANSPARENT
    }

    /** The same for a window that types: without "no limits", which would keep the keyboard's size from it. */
    @RequiresApi(31)
    fun edgeToEdgeForTyping(window: Window) {
        WindowCompat.setDecorFitsSystemWindows(window, false)
        window.isNavigationBarContrastEnforced = false
        @Suppress("DEPRECATION")
        window.navigationBarColor = Color.TRANSPARENT
        window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE)
    }

    /**
     * The navigation bar under a bottom sheet: the sheet's [fill], with dark buttons on a [light]
     * one. Transparent alone leaves a grey slab of vivo's 3-button bar under a white sheet.
     */
    fun navigationBar(window: Window, fill: Int, light: Boolean) {
        @Suppress("DEPRECATION")
        window.navigationBarColor = fill
        WindowCompat.getInsetsController(window, window.decorView).isAppearanceLightNavigationBars = light
    }

    /** Dark status bar icons, for a light surface under them. */
    fun darkStatusIcons(window: Window, dark: Boolean) {
        WindowCompat.getInsetsController(window, window.decorView).isAppearanceLightStatusBars = dark
    }
}
