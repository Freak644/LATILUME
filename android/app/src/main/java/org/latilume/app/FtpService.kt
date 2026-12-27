package org.latilume.app

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import org.json.JSONObject

internal fun ftpMemoryAvailable(low: Boolean, free: Long, limit: Int) =
    !low && limit in 1..16 && free >= 8_000_000L + limit * 1_000_000L

/** A foreground session is local, revocable and never restored on boot. */
class FtpService : Service() {
    companion object {
        @Volatile var enabled = false
            private set
        // Do not put credentials in service intents or saved instance state.
        var pending: String? = null
    }

    private val handler = Handler(Looper.getMainLooper())
    private val manager by lazy { getSystemService(NotificationManager::class.java)!! }
    private var selectedVolume: String? = null
    private var last = ""

    private fun notification(message: String): Notification {
        val flags = PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
        val stop = PendingIntent.getService(this, 42, Intent(this, FtpService::class.java).setAction("stop"), flags)
        val open = PendingIntent.getActivity(this, 42,
            Intent(this, DevicesActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP), flags)
        return Notification.Builder(this, "ftp")
            .setContentTitle("Latilume · Unencrypted FTP")
            .setContentText(message)
            .setSmallIcon(android.R.drawable.stat_sys_upload)
            .setContentIntent(open).setOngoing(true).setOnlyAlertOnce(true)
            .setVisibility(Notification.VISIBILITY_PRIVATE)
            .addAction(Notification.Action.Builder(null, "Stop FTP", stop).build())
            .build()
    }

    private fun permitted() = manager.areNotificationsEnabled() &&
        manager.getNotificationChannel("ftp")?.importance != NotificationManager.IMPORTANCE_NONE &&
        (Build.VERSION.SDK_INT < 37 || checkSelfPermission("android.permission.ACCESS_LOCAL_NETWORK") == PackageManager.PERMISSION_GRANTED)

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val options = pending
        pending = null
        if (intent?.action != "start" || options == null) {
            stopSelf()
        } else if (!enabled) {
            try {
                manager.createNotificationChannel(NotificationChannel("ftp", "FTP server", NotificationManager.IMPORTANCE_LOW))
                if (!permitted()) {
                    stopSelf()
                    return START_NOT_STICKY
                }
                startForeground(42, notification("Preparing local file access"))
                enabled = true
                selectedVolume = JSONObject(options).optString("volume").takeIf { it.isNotEmpty() }
                poll("ftp_start", options)
            } catch (_: RuntimeException) {
                stopSelf()
            }
        }
        return START_NOT_STICKY
    }

    private fun poll(action: String, arg: String) {
        if (!enabled) return
        if (!permitted()) {
            stopSelf()
            return
        }
        val directory = noBackupFilesDir.path
        Pairing.worker.execute {
            val ftp = runCatching {
                refreshNetworkProfile()
                if (selectedVolume != null) {
                    refreshVolumes()
                    val choices = JSONObject(Pairing.execute(directory, "access_choices", "")).getJSONArray("volumes")
                    check((0 until choices.length()).any { choices.getJSONObject(it).getString("id") == selectedVolume })
                }
                JSONObject(Pairing.execute(directory, action, arg)).optJSONObject("ftp")
            }.getOrNull()
            handler.post {
                if (!enabled) return@post
                if (ftp == null) {
                    stopSelf()
                    return@post
                }
                val message = ftp.getString("address") + " · Clients " + ftp.getJSONArray("clients").length()
                if (message != last) {
                    manager.notify(42, notification(message))
                    last = message
                }
                handler.postDelayed({ poll("tick", "") }, 600)
            }
        }
    }

    override fun onDestroy() {
        enabled = false
        pending = null
        handler.removeCallbacksAndMessages(null)
        val directory = noBackupFilesDir.path
        Pairing.worker.execute {
            Pairing.execute(directory, "ftp_stop", "")
            if (!DevicesActivity.visible) Pairing.execute(directory, "leave", "")
        }
        stopForeground(STOP_FOREGROUND_REMOVE)
        super.onDestroy()
    }

    override fun onBind(intent: Intent?) = null
}
