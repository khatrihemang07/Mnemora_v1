package com.hemang.mnemora.widget.tasksheet

import org.junit.Assert.assertEquals
import org.junit.Test

class BackStackTest {
    private val stack = BackStack<String>()
    private val done = mutableListOf<String>()

    private fun layer(kind: LayerKind, name: String) = stack.push(kind, name) { done.add(name) }

    @Test
    fun withNothingOverTheSheetBackClosesTheSheet() {
        assertEquals(false, stack.back())
    }

    @Test
    fun menusCloseFirstThenTheEditViewThenCommentsWhateverOrderTheyOpenedIn() {
        layer(LayerKind.COMMENTS, "comments")
        layer(LayerKind.EDIT, "edit")
        layer(LayerKind.MENU, "menu")
        while (stack.back()) Unit
        assertEquals(listOf("menu", "edit", "comments"), done)
    }

    @Test
    fun amongMenusTheNewestClosesFirst() {
        layer(LayerKind.MENU, "menu")
        layer(LayerKind.MENU, "history")
        stack.back()
        assertEquals(listOf("history"), done)
    }

    @Test
    fun aDialogIsAboveEverything() {
        layer(LayerKind.EDIT, "edit")
        layer(LayerKind.DIALOG, "leave?")
        stack.back()
        assertEquals(listOf("leave?"), done)
    }

    @Test
    fun aLayerThatRefusesStaysAndTheBackIsStillTaken() {
        stack.push(LayerKind.EDIT, "edit", keep = true) { done.add("asked") }
        assertEquals(true, stack.back())
        assertEquals(true, stack.has("edit"))
        stack.remove("edit")
        assertEquals(false, stack.back())
        assertEquals(listOf("asked"), done)
    }
}
