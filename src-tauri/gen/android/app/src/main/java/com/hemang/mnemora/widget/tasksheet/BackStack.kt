package com.hemang.mnemora.widget.tasksheet

/** What is over the Task sheet, lowest first: Back takes the highest. */
enum class LayerKind { COMMENTS, EDIT, MENU, DIALOG }

/** The layers over the sheet, and which one Back goes to. */
class BackStack<K> {
    private class Layer<K>(val kind: LayerKind, val key: K, val keep: Boolean, val onBack: () -> Unit)

    private val layers = ArrayList<Layer<K>>()

    /** Adds a layer. With [keep] it stays after a Back and removes itself when it is really gone. */
    fun push(kind: LayerKind, key: K, keep: Boolean = false, onBack: () -> Unit) {
        remove(key)
        layers.add(Layer(kind, key, keep, onBack))
    }

    fun remove(key: K) {
        layers.removeAll { it.key == key }
    }

    fun has(key: K): Boolean = layers.any { it.key == key }

    /** Gives Back to the top layer. False when nothing is over the sheet. */
    fun back(): Boolean {
        val top = layers.sortedBy { it.kind }.lastOrNull() ?: return false
        if (!top.keep) layers.remove(top)
        top.onBack()
        return true
    }
}
