package com.hemang.mnemora.widget.tasksheet

import android.content.Context
import android.os.Handler
import android.os.Looper
import com.hemang.mnemora.attachments.AttachmentFiles
import com.hemang.mnemora.widget.TickReply
import com.hemang.mnemora.widget.TickedStore
import com.hemang.mnemora.widget.WidgetActions
import com.hemang.mnemora.widget.WidgetBridge
import com.hemang.mnemora.widget.WidgetUpdater
import com.hemang.mnemora.widget.quickadd.BridgeThread
import com.hemang.mnemora.widget.quickadd.QuickAddReplies
import com.hemang.mnemora.widget.quickadd.QuickAddRequests
import com.hemang.mnemora.widget.quickadd.QuickContext
import com.hemang.mnemora.widget.quickadd.QuickResult
import java.time.ZoneId
import java.util.UUID
import java.util.concurrent.Executors

/**
 * One opening of the Task sheet: its calls to the bridge, one thread, in order. A write redraws the
 * Todo widgets here, since the app may not be running, and a queued write finishes even if the
 * sheet is gone by then.
 */
class SheetSession(private val app: Context, val taskId: String) : BridgeThread {
    private val main = Handler(Looper.getMainLooper())
    private val io = Executors.newSingleThreadExecutor()

    /** The change log keeps one record for the edits of one opening. */
    val id: String = UUID.randomUUID().toString()

    override fun <T> ask(work: () -> T, then: (T) -> Unit) {
        if (io.isShutdown) return
        io.execute {
            val got = work()
            main.post { if (!io.isShutdown) then(got) }
        }
    }

    override fun bridge(request: String): String? = WidgetBridge.call(app, request)

    private fun call(action: SheetAction): String? =
        bridge(SheetRequests.request(taskId, action, System.currentTimeMillis(), ZoneId.systemDefault()))

    fun send(action: SheetAction, then: (SheetResult<SheetReply>) -> Unit = {}) {
        ask({ run(action) }, then)
    }

    private fun run(action: SheetAction): SheetResult<SheetReply> {
        if (action is SheetAction.Complete) return complete(action)
        val result = SheetReplies.sheet(call(action))
        // Editing a Comment's text changes nothing the Todo widget draws.
        if (action != SheetAction.Read && action !is SheetAction.CommentEdit && result is SheetResult.Ok && result.value.wrote) {
            // A row struck by an earlier completion must not outlive what was done since.
            TickedStore.remove(app, taskId)
            WidgetUpdater.redrawNow(app)
        }
        return result
    }

    /** Completes, striking the Todo widget's row as a tick there would, with the light haptic. */
    private fun complete(action: SheetAction.Complete): SheetResult<SheetReply> {
        var result: SheetResult<SheetReply> = SheetResult.Failed(null)
        WidgetActions.strikeAround(app, taskId, action.tickSteps) {
            result = SheetReplies.sheet(call(action))
            val reply = (result as? SheetResult.Ok)?.value
            when {
                reply == null -> TickReply.Failed
                reply.ask != null -> TickReply.OpenSteps(taskId, "", reply.ask.count)
                else -> TickReply.Completed
            }
        }
        return result
    }

    /** Brings a picked file (a copy in the cache) into the store; nothing is attached yet. */
    fun importFile(path: String, then: (SheetResult<Imported>) -> Unit) {
        ask({
            val result = SheetReplies.imported(bridge(SheetRequests.importFile(path)))
            // Stored (or refused): the copy in the cache has done its work.
            AttachmentFiles.discard(app, path)
            result
        }, then)
    }

    fun readEdit(fields: EditFields, then: (SheetResult<EditReading>) -> Unit) {
        ask({ SheetReplies.reading(call(SheetAction.ReadEdit(fields))) }, then)
    }

    fun lists(then: (SheetResult<List<ListRow>>) -> Unit) {
        ask({ SheetReplies.lists(call(SheetAction.Lists)) }, then)
    }

    /** [then] gets false with Sync off, null when the call failed. */
    fun hold(scope: HoldScope, then: (Boolean?) -> Unit) {
        ask({ SheetReplies.held(call(SheetAction.Hold(scope))) }) { then((it as? SheetResult.Ok)?.value) }
    }

    /** Lets what waited in, then redraws: with the app closed nothing else would. */
    fun release(scope: HoldScope) {
        ask({
            call(SheetAction.Release(scope))
            WidgetUpdater.redrawNow(app)
        }) {}
    }

    /** The Lists for `#` and whether words are recognised, as Quick add is told. */
    fun captureContext(then: (QuickContext?) -> Unit) {
        ask({
            val request = QuickAddRequests.context("inbox", System.currentTimeMillis(), ZoneId.systemDefault())
            QuickAddReplies.context(bridge(request))
        }) { then((it as? QuickResult.Ok)?.value) }
    }

    fun close() {
        io.shutdown()
    }
}
