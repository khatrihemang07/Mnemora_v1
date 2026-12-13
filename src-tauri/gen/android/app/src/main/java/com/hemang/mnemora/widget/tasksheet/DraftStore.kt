package com.hemang.mnemora.widget.tasksheet

import android.content.Context

/** Keeps each Task's [SheetDraft] apart, past the sheet and the process that typed it. */
object DraftStore {
    private const val FILE = "todo_widget_sheet_drafts"

    private fun prefs(context: Context) = context.applicationContext.getSharedPreferences(FILE, Context.MODE_PRIVATE)

    fun get(context: Context, taskId: String): SheetDraft = SheetDrafts.fromJson(prefs(context).getString(taskId, null))

    /** An empty [draft] forgets the Task's. */
    fun put(context: Context, taskId: String, draft: SheetDraft) {
        val edit = prefs(context).edit()
        if (draft.isEmpty) edit.remove(taskId) else edit.putString(taskId, SheetDrafts.toJson(draft))
        edit.apply()
    }
}
