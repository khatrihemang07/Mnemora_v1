package com.hemang.mnemora.widget

import android.app.ActivityOptions
import android.content.Context
import android.content.Intent

/**
 * Opens one of the Todo widget's dialogs with no window transition of its own: the dialog fades
 * itself in ([DialogMotion]). Called from [WidgetActionReceiver], because a launcher that sends an
 * activity PendingIntent itself grows the window out of the tapped view.
 */
fun Context.startQuietly(intent: Intent) {
    startActivity(
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_NO_ANIMATION),
        ActivityOptions.makeCustomAnimation(this, 0, 0).toBundle(),
    )
}
