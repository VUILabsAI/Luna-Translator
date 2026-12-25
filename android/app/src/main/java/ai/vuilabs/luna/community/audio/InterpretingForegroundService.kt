package ai.vuilabs.luna.community.audio

import ai.vuilabs.luna.community.R
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper

/**
 * Foreground microphone service keeping live interpreting capture active when
 * the screen turns off or the user switches apps on Android 14+.
 */
class InterpretingForegroundService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        ensureChannel()
        val notification = Notification.Builder(this, CHANNEL_ID)
            .setContentTitle(getString(R.string.fgs_notification_title))
            .setContentText(getString(R.string.fgs_notification_body))
            .setSmallIcon(R.drawable.ic_luna_community)
            .setOngoing(true)
            .build()

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
            startForeground(
                NOTIFICATION_ID,
                notification,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_MICROPHONE,
            )
        } else {
            startForeground(NOTIFICATION_ID, notification)
        }
        lifecycle.promoted { stopSelf() }
        return START_NOT_STICKY
    }

    override fun onDestroy() {
        stopForeground(STOP_FOREGROUND_REMOVE)
        lifecycle.destroyed()
        super.onDestroy()
    }

    private fun ensureChannel() {
        val manager = getSystemService(NotificationManager::class.java) ?: return
        val channel = NotificationChannel(
            CHANNEL_ID,
            getString(R.string.fgs_channel_name),
            NotificationManager.IMPORTANCE_LOW,
        )
        manager.createNotificationChannel(channel)
    }

    companion object {
        private const val CHANNEL_ID = "luna_live_interpreting"
        private const val NOTIFICATION_ID = 2041

        private val lifecycle = MicrophoneServiceLifecycle()

        fun start(context: Context) {
            val intent = Intent(context, InterpretingForegroundService::class.java)
            lifecycle.start { context.startForegroundService(intent) }
        }

        /** Stops the service now, or as soon as it is in the foreground when it is still starting. */
        fun stop(context: Context) {
            val intent = Intent(context, InterpretingForegroundService::class.java)
            lifecycle.stop {
                // The service starts and ends on the main thread, so there it is known whether a
                // new session has asked for it in the meantime.
                Handler(Looper.getMainLooper()).post {
                    lifecycle.stopIfUnrequested { context.stopService(intent) }
                }
            }
        }
    }
}
