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

/** Only a visible, user-started session can hold the phone's serving grant. */
class HostingService : Service() {
    companion object {
        @Volatile var enabled = false
            private set
    }

    private val handler = Handler(Looper.getMainLooper())
    private var active = false
    private var last = ""
    private val manager by lazy { getSystemService(NotificationManager::class.java)!! }

    private fun notification(text: String): Notification {
        val flags = PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
        val stop = PendingIntent.getService(this, 1,
            Intent(this, HostingService::class.java).setAction("stop"), flags)
        val open = PendingIntent.getActivity(this, 2,
            Intent(this, DevicesActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_CLEAR_TOP), flags)
        return Notification.Builder(this, "hosting")
            .setSmallIcon(android.R.drawable.stat_sys_upload)
            .setContentTitle("Latilume · LAN hosting")
            .setContentText(text).setContentIntent(open)
            .setOnlyAlertOnce(true).setOngoing(true)
            .setVisibility(Notification.VISIBILITY_PRIVATE)
            .addAction(Notification.Action.Builder(null, "Stop hosting", stop).build())
            .build()
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val id = intent?.getStringExtra("peer")
        if (id == null) {
            stopSelf()
            return START_NOT_STICKY
        }
        if (active) return START_NOT_STICKY
        manager.createNotificationChannel(NotificationChannel("hosting", "LAN hosting",
            NotificationManager.IMPORTANCE_LOW))
        try {
            startForeground(41, notification("Preparing session…"))
            enabled = true
            active = true
            poll("grant", id)
        } catch (_: RuntimeException) {
            stopSelf()
        }
        return START_NOT_STICKY
    }

    private fun poll(action: String, arg: String) {
        if (!active) return
        if (!manager.areNotificationsEnabled() ||
            manager.getNotificationChannel("hosting")?.importance == NotificationManager.IMPORTANCE_NONE ||
            (Build.VERSION.SDK_INT >= 37 && checkSelfPermission("android.permission.ACCESS_LOCAL_NETWORK") != PackageManager.PERMISSION_GRANTED)) {
            stopSelf()
            return
        }
        val path = noBackupFilesDir.path
        Pairing.worker.execute {
            val site = runCatching {
                refreshNetworkProfile()
                JSONObject(Pairing.execute(path, action, arg)).optJSONObject("hosting")
            }.getOrNull()
            handler.post {
                if (!active) return@post
                if (site == null) {
                    stopSelf()
                    return@post
                }
                val text = if (site.isNull("url")) "Ready for the approved controller"
                    else "${site.getString("health")} · ${site.getString("url")}"
                if (last != text) {
                    manager.notify(41, notification(text))
                    last = text
                }
                handler.postDelayed({ poll("tick", "") }, 350)
            }
        }
    }

    override fun onDestroy() {
        enabled = false
        active = false
        handler.removeCallbacksAndMessages(null)
        val path = noBackupFilesDir.path
        Pairing.worker.execute {
            Pairing.execute(path, "end_hosting", "")
            if (!DevicesActivity.visible) Pairing.execute(path, "leave", "")
        }
        stopForeground(STOP_FOREGROUND_REMOVE)
        super.onDestroy()
    }

    override fun onBind(intent: Intent?) = null
}
