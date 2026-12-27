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

class FileAccessService : Service() {
    companion object {
        @Volatile var enabled = false
            private set
    }

    private val handler = Handler(Looper.getMainLooper())
    private val manager by lazy { getSystemService(NotificationManager::class.java)!! }
    private var generation = 0

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent == null || intent.action !in listOf("enable","automatic")) {
            stopSelf()
            return START_NOT_STICKY
        }
        manager.createNotificationChannel(NotificationChannel("files", "Native file access", NotificationManager.IMPORTANCE_LOW))
        val pause = PendingIntent.getService(this, 43, Intent(this, FileAccessService::class.java).setAction("pause"),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)
        val notification = Notification.Builder(this, "files").setSmallIcon(android.R.drawable.stat_sys_upload)
            .setContentTitle("Latilume · File access").setContentText("Approved local network access is active")
            .setOnlyAlertOnce(true).setOngoing(true).setVisibility(Notification.VISIBILITY_PRIVATE)
            .addAction(Notification.Action.Builder(null, "Pause sharing", pause).build()).build()
        try {
            startForeground(43, notification)
            enabled = true
            handler.removeCallbacksAndMessages(null)
            val grant = intent.getStringExtra("grant")
            poll(++generation, if(intent.action=="automatic") "auto_access" else if (grant == null) "resume_access" else "approve_access", grant.orEmpty())
        } catch (_: RuntimeException) {
            stopSelf()
        }
        return START_NOT_STICKY
    }

    private fun poll(version: Int, action: String, arg: String) {
        if (version != generation) return
        val permitted = manager.areNotificationsEnabled() &&
            manager.getNotificationChannel("files")?.importance != NotificationManager.IMPORTANCE_NONE &&
            android.os.Environment.isExternalStorageManager() &&
            (Build.VERSION.SDK_INT < 37 || checkSelfPermission("android.permission.ACCESS_LOCAL_NETWORK") == PackageManager.PERMISSION_GRANTED)
        if (!permitted) {
            stopSelf()
            return
        }
        Pairing.worker.execute {
            val live = runCatching {
                refreshNetworkProfile()
                refreshVolumes()
                JSONObject(Pairing.execute(noBackupFilesDir.path, action, arg)).optInt("fileGrants") > 0
            }.getOrDefault(false)
            handler.post {
                if (version == generation) {
                    if (!live) stopSelf()
                    else handler.postDelayed({ poll(version, "tick", "") }, 650)
                }
            }
        }
    }

    override fun onDestroy() {
        generation++
        enabled = false
        handler.removeCallbacksAndMessages(null)
        val path = noBackupFilesDir.path
        Pairing.worker.execute {
            Pairing.execute(path, "pause_access", "")
            if (!DevicesActivity.visible) Pairing.execute(path, "leave", "")
        }
        stopForeground(STOP_FOREGROUND_REMOVE)
        super.onDestroy()
    }

    override fun onBind(intent: Intent?) = null
}
