package com.hemang.mnemora.widget

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class WidgetConfigTest {
    @Test
    fun theDefaultsAreTodaySameAsAppSolidNormalAndPlain() {
        val config = WidgetConfig()
        assertEquals("today", config.view)
        assertEquals(ThemeChoice.APP, config.theme)
        assertEquals(Appearance.AUTOMATIC, config.appearance)
        assertEquals(100, config.opacity)
        assertEquals(FontSize.NORMAL, config.fontSize)
        assertFalse(config.compact)
        assertFalse(config.showIcon)
    }

    @Test
    fun aConfigRoundTripsThroughJson() {
        val config = WidgetConfig(
            "list:0199-abc", ThemeChoice.MNEMORA, Appearance.TRUE_BLACK,
            opacity = 28, fontSize = FontSize.LARGE, compact = true, showIcon = true,
        )
        assertEquals(config, WidgetConfig.fromJson(config.toJson()))
        for (view in listOf("today", "upcoming", "inbox", "all")) {
            assertEquals(WidgetConfig(view), WidgetConfig.fromJson(WidgetConfig(view).toJson()))
        }
    }

    @Test
    fun theJsonUsesStableKeys() {
        val json = JSONObject(
            WidgetConfig("inbox", ThemeChoice.MNEMORA, Appearance.TRUE_BLACK, 70, FontSize.SMALL, true, true).toJson(),
        )
        assertEquals("inbox", json.getString("view"))
        assertEquals("mnemora", json.getString("theme"))
        assertEquals("oled", json.getString("appearance"))
        assertEquals(70, json.getInt("opacity"))
        assertEquals("small", json.getString("font_size"))
        assertTrue(json.getBoolean("compact"))
        assertTrue(json.getBoolean("show_icon"))
    }

    private fun old(theme: String, background: String) =
        WidgetConfig.fromJson("""{"view":"inbox","theme":"$theme","background":"$background"}""")

    @Test
    fun anOldWidgetThatFollowedTheAppStillDoes() {
        assertEquals(WidgetConfig("inbox"), old("app", "solid"))
    }

    @Test
    fun anOldLightDarkOrTrueBlackThemeBecomesMnemoraWithThatAppearance() {
        assertEquals(ThemeChoice.MNEMORA to Appearance.LIGHT, old("light", "solid").let { it.theme to it.appearance })
        assertEquals(ThemeChoice.MNEMORA to Appearance.DARK, old("dark", "solid").let { it.theme to it.appearance })
        assertEquals(ThemeChoice.MNEMORA to Appearance.TRUE_BLACK, old("oled", "solid").let { it.theme to it.appearance })
    }

    @Test
    fun anOldBackgroundBecomesAnOpacity() {
        assertEquals(100, old("app", "solid").opacity)
        assertEquals(72, old("app", "see_through").opacity)
        assertEquals(0, old("app", "none").opacity)
    }

    @Test
    fun aWidgetSavedWithARetiredMaterialYouThemeFollowsTheApp() {
        assertEquals(ThemeChoice.APP, old("you_dark", "solid").theme)
    }

    @Test
    fun missingOrBrokenJsonIsTheDefault() {
        for (bad in listOf(null, "", "not json", "[]", "{}")) {
            assertEquals("$bad", WidgetConfig(), WidgetConfig.fromJson(bad))
        }
    }

    @Test
    fun unknownValuesFallBackOneByOne() {
        val config = WidgetConfig.fromJson(
            """{"view":"narnia","theme":"mnemora","appearance":"neon","opacity":900,"font_size":"huge"}""",
        )
        assertEquals(WidgetConfig(theme = ThemeChoice.MNEMORA), config)
        assertEquals(0, WidgetConfig.fromJson("""{"opacity":-4}""").opacity)
        assertEquals("today", WidgetConfig.fromJson("""{"view":"list:"}""").view)
    }

    @Test
    fun onlyKnownViewsAreViews() {
        assertTrue(WidgetConfig.isView("upcoming"))
        assertTrue(WidgetConfig.isView("list:42"))
        assertFalse(WidgetConfig.isView("list:"))
        assertFalse(WidgetConfig.isView("list"))
        assertFalse(WidgetConfig.isView(null))
        assertFalse(WidgetConfig.isView(""))
    }
}
