package com.hemang.mnemora.widget.quickadd

import android.app.Activity
import android.content.pm.ShortcutInfo
import android.content.pm.ShortcutManager
import android.graphics.drawable.Icon
import android.os.Bundle
import androidx.annotation.RequiresApi
import com.hemang.mnemora.R

/**
 * The "Add task" item of the launcher's widget picker: answers `CREATE_SHORTCUT` with a pinned
 * shortcut that opens Quick add on the Inbox, and closes at once. Exported, so it reads nothing
 * from whoever started it.
 */
@RequiresApi(31)
class AddTaskShortcutActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val shortcuts = getSystemService(ShortcutManager::class.java)
        val shortcut = ShortcutInfo.Builder(this, SHORTCUT_ID)
            .setShortLabel(getString(R.string.add_task_shortcut_label))
            .setIcon(Icon.createWithResource(this, R.mipmap.add_task_tile))
            .setIntent(QuickAddActivity.shortcutIntent(this))
            .build()
        shortcuts.createShortcutResultIntent(shortcut)?.let { setResult(RESULT_OK, it) }
        finish()
    }

    private companion object {
        /** Stored by the launcher: never change it. */
        const val SHORTCUT_ID = "add_task"
    }
}
