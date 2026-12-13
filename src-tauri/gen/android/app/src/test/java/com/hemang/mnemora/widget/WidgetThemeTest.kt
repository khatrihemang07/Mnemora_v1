package com.hemang.mnemora.widget

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class WidgetThemeTest {
    private val sameAsApp = WidgetConfig()
    private fun mnemora(appearance: Appearance) = WidgetConfig(theme = ThemeChoice.MNEMORA, appearance = appearance)

    @Test
    fun sameAsAppFollowsTheAppsTheme() {
        assertEquals(Look.LIGHT, WidgetTheme.resolve(sameAsApp, "light", phoneNight = true))
        assertEquals(Look.DARK, WidgetTheme.resolve(sameAsApp, "dark", phoneNight = false))
        assertEquals(Look.TRUE_BLACK, WidgetTheme.resolve(sameAsApp, "oled", phoneNight = false))
    }

    @Test
    fun sameAsAppIgnoresTheStoredAppearance() {
        val config = sameAsApp.copy(appearance = Appearance.LIGHT)
        assertEquals(Look.DARK, WidgetTheme.resolve(config, "dark", phoneNight = false))
    }

    @Test
    fun sameAsAppOnSystemOrUnknownFollowsThePhonesNightMode() {
        for (appTheme in listOf("system", null, "neon")) {
            assertEquals(Look.LIGHT, WidgetTheme.resolve(sameAsApp, appTheme, phoneNight = false))
            assertEquals(Look.DARK, WidgetTheme.resolve(sameAsApp, appTheme, phoneNight = true))
        }
    }

    @Test
    fun mnemoraWearsItsOwnAppearance() {
        for (appTheme in listOf("light", "dark", "oled", "system", null)) {
            for (night in listOf(true, false)) {
                assertEquals(Look.LIGHT, WidgetTheme.resolve(mnemora(Appearance.LIGHT), appTheme, night))
                assertEquals(Look.DARK, WidgetTheme.resolve(mnemora(Appearance.DARK), appTheme, night))
                assertEquals(Look.TRUE_BLACK, WidgetTheme.resolve(mnemora(Appearance.TRUE_BLACK), appTheme, night))
            }
        }
        assertEquals(Look.DARK, WidgetTheme.resolve(mnemora(Appearance.AUTOMATIC), "light", phoneNight = true))
        assertEquals(Look.LIGHT, WidgetTheme.resolve(mnemora(Appearance.AUTOMATIC), "dark", phoneNight = false))
    }

    @Test
    fun onlyAWidgetThatDependsOnThePhoneFollowsItLive() {
        assertTrue(WidgetTheme.followsPhone(sameAsApp, "system"))
        assertTrue(WidgetTheme.followsPhone(sameAsApp, null))
        assertTrue(WidgetTheme.followsPhone(mnemora(Appearance.AUTOMATIC), "dark"))
        assertFalse(WidgetTheme.followsPhone(sameAsApp, "dark"))
        assertFalse(WidgetTheme.followsPhone(sameAsApp, "light"))
        assertFalse(WidgetTheme.followsPhone(sameAsApp, "oled"))
        assertFalse(WidgetTheme.followsPhone(mnemora(Appearance.DARK), "system"))
    }

    @Test
    fun underSameAsAppTheAppearanceRowShowsTheAppsValue() {
        val config = sameAsApp.copy(appearance = Appearance.LIGHT)
        assertEquals(Appearance.LIGHT, WidgetTheme.shownAppearance(config, "light"))
        assertEquals(Appearance.DARK, WidgetTheme.shownAppearance(config, "dark"))
        assertEquals(Appearance.TRUE_BLACK, WidgetTheme.shownAppearance(config, "oled"))
        assertEquals(Appearance.AUTOMATIC, WidgetTheme.shownAppearance(config, "system"))
        assertEquals(Appearance.AUTOMATIC, WidgetTheme.shownAppearance(config, null))
        assertEquals(Appearance.DARK, WidgetTheme.shownAppearance(mnemora(Appearance.DARK), "light"))
    }

    @Test
    fun darkLooksAreTheDarkOnes() {
        assertFalse(WidgetTheme.isDark(Look.LIGHT))
        assertTrue(WidgetTheme.isDark(Look.DARK))
        assertTrue(WidgetTheme.isDark(Look.TRUE_BLACK))
    }
}

class TextEdgeTest {
    @Test
    fun aCardNeedsNoEdgeOnTheText() {
        for (look in Look.values()) {
            assertEquals(TextEdge.NONE, TextEdge.of(100, look))
            assertEquals(TextEdge.NONE, TextEdge.of(1, look))
        }
    }

    @Test
    fun atZeroOpacityDarkLooksGetAShadowAndLightOnesAGlow() {
        assertEquals(TextEdge.GLOW, TextEdge.of(0, Look.LIGHT))
        assertEquals(TextEdge.SHADOW, TextEdge.of(0, Look.DARK))
        assertEquals(TextEdge.SHADOW, TextEdge.of(0, Look.TRUE_BLACK))
    }
}
