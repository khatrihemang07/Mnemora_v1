package com.hemang.mnemora.attachments

/**
 * What reading the clipboard as files came to: the copies made, and why there are none when the
 * clipboard did point at files. The page decides what to tell the person; this only says why.
 */
data class ClipboardRead(val files: List<AttachmentFiles.Picked>, val reason: String? = null) {
    companion object {
        /** [UNREADABLE]: the clipboard held URIs, and none could be copied. */
        const val UNREADABLE = "unreadable"

        /** The result of copying [found] clipboard URIs into [copies]. Nothing found is not a failure. */
        fun of(found: Int, copies: List<AttachmentFiles.Picked>): ClipboardRead =
            ClipboardRead(copies, if (found > 0 && copies.isEmpty()) UNREADABLE else null)
    }
}
