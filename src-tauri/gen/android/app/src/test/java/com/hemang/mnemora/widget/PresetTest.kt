package com.hemang.mnemora.widget

import org.junit.Assert.assertEquals
import org.junit.Test

class PresetTest {
    private val mine = WidgetConfig("inbox", fontSize = FontSize.LARGE, showIcon = true)

    private fun look(c: WidgetConfig) = listOf(c.theme, c.appearance, c.opacity, c.compact)

    @Test
    fun eachPresetSetsItsLook() {
        val m = ThemeChoice.MNEMORA
        assertEquals(listOf(m, Appearance.AUTOMATIC, 100, false), look(Preset.STANDARD.applyTo(mine)))
        assertEquals(listOf(m, Appearance.AUTOMATIC, 100, true), look(Preset.COMPACT.applyTo(mine)))
        assertEquals(listOf(m, Appearance.DARK, 70, false), look(Preset.TRANSPARENT_DARK.applyTo(mine)))
        assertEquals(listOf(m, Appearance.LIGHT, 0, false), look(Preset.TRANSPARENT_WHITE.applyTo(mine)))
    }

    @Test
    fun aPresetLeavesTheViewFontSizeAndIconAlone() {
        for (preset in Preset.values()) {
            val applied = preset.applyTo(mine)
            assertEquals("inbox", applied.view)
            assertEquals(FontSize.LARGE, applied.fontSize)
            assertEquals(true, applied.showIcon)
        }
    }

    @Test
    fun customChangesNothing() {
        assertEquals(mine, Preset.CUSTOM.applyTo(mine))
    }

    @Test
    fun theShownPresetIsTheOneTheValuesMatch() {
        for (preset in Preset.values().filter { it != Preset.CUSTOM }) {
            assertEquals(preset, Preset.of(preset.applyTo(mine)))
        }
    }

    @Test
    fun anythingElseIsCustom() {
        // Same as app is not the Mnemora theme, so a fresh widget reads Custom.
        assertEquals(Preset.CUSTOM, Preset.of(WidgetConfig()))
        assertEquals(Preset.CUSTOM, Preset.of(Preset.STANDARD.applyTo(mine).copy(opacity = 99)))
    }
}
