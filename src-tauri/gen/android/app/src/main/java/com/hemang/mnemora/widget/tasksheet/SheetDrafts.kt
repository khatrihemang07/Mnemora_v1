package com.hemang.mnemora.widget.tasksheet

import org.json.JSONArray
import org.json.JSONObject

/** A Comment typed and not yet stored; [editingId] is the Comment it rewrites. */
data class CommentDraft(val body: String, val editingId: String?, val sending: Boolean)

/** What one Task's sheet held, unsaved, when it was last left. */
data class SheetDraft(val edit: EditFields? = null, val comment: CommentDraft? = null) {
    val isEmpty: Boolean get() = edit == null && comment == null
}

object SheetDrafts {
    fun toJson(draft: SheetDraft): String {
        val out = JSONObject()
        draft.edit?.let {
            out.put(
                "edit",
                JSONObject()
                    .put("title", it.title)
                    .put("notes", it.notes)
                    .put("base_title", it.baseTitle)
                    .put("base_notes", it.baseNotes)
                    .put("ignored", JSONArray(it.ignored))
                    .put("prefer", JSONObject(it.prefer)),
            )
        }
        draft.comment?.let {
            out.put("comment", JSONObject().put("body", it.body).put("editing_id", it.editingId).put("sending", it.sending))
        }
        return out.toString()
    }

    /** Never throws: anything unreadable is no draft. */
    fun fromJson(json: String?): SheetDraft {
        if (json == null) return SheetDraft()
        return try {
            val root = JSONObject(json)
            SheetDraft(
                root.optJSONObject("edit")?.let { e ->
                    val ignored = e.getJSONArray("ignored")
                    val prefer = e.getJSONObject("prefer")
                    EditFields(
                        e.getString("title"),
                        e.getString("notes"),
                        e.getString("base_title"),
                        e.getString("base_notes"),
                        (0 until ignored.length()).map { ignored.getString(it) },
                        prefer.keys().asSequence().associateWith { prefer.getString(it) },
                    )
                },
                root.optJSONObject("comment")?.let { c ->
                    val editingId = if (c.isNull("editing_id")) null else c.getString("editing_id")
                    CommentDraft(c.getString("body"), editingId, c.getBoolean("sending"))
                },
            )
        } catch (e: Exception) {
            SheetDraft()
        }
    }

    /**
     * What of [draft] is still unsaved, against the Task as it is now: its [title], [notes] and
     * [comments] (id to body).
     */
    fun restore(draft: SheetDraft, title: String, notes: String, comments: Map<String, String>): SheetDraft {
        val edit = draft.edit?.takeIf {
            SheetRules.dirty(it.title, it.notes, it.baseTitle, it.baseNotes) && SheetRules.dirty(it.title, it.notes, title, notes)
        }
        val comment = draft.comment?.takeIf {
            val body = it.body.trim()
            when {
                body.isEmpty() -> false
                it.editingId != null -> comments[it.editingId] != null && comments[it.editingId] != body
                else -> !(it.sending && body in comments.values)
            }
        }
        return SheetDraft(edit, comment)
    }
}
