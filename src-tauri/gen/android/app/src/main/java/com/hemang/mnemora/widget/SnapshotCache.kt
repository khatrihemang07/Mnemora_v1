package com.hemang.mnemora.widget

import java.util.concurrent.ConcurrentHashMap

/**
 * Each view as this process last read it, so a tick can strike its row at once without touching the
 * database. In memory only: a new process reads again.
 */
object SnapshotCache {
    private val byView = ConcurrentHashMap<String, Snapshot>()

    fun put(snapshot: Snapshot) {
        byView[snapshot.view] = snapshot
    }

    fun get(view: String): Snapshot? = byView[view]
}
