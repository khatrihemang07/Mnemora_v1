package com.hemang.mnemora.widget.quickadd

/** What Reschedule did: how many Tasks changed, and the toast's words (Rust's, as the app says them). */
data class Rescheduled(val moved: Int, val message: String)

object RescheduleReplies {
    fun read(json: String?): QuickResult<Rescheduled> = QuickAddReplies.read(json) {
        Rescheduled(it.getInt("moved"), it.getString("message"))
    }
}

object RescheduleRules {
    /** The toast's words for a successful reply, or null when no Task moved (nothing to announce). */
    fun words(reply: QuickResult<Rescheduled>): String? =
        (reply as? QuickResult.Ok)?.value?.takeIf { it.moved > 0 }?.message
}
