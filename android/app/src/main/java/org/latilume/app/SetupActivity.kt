package org.latilume.app

import android.app.Activity
import android.app.NotificationManager
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Environment
import android.provider.Settings
import android.widget.Button
import android.widget.CheckBox
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

class SetupActivity : Activity() {
    private val prefs by lazy { getSharedPreferences("setup-selections", MODE_PRIVATE) }
    private lateinit var fields: LinearLayout
    private val choices = linkedMapOf(
        "host" to "Set up as a host", "controller" to "Use this device as a controller",
        "storage" to "Browse shared storage", "write" to "Review file changes and deletion",
        "site" to "Manage a static website", "ftp" to "Use unencrypted FTP on a trusted LAN",
        "background" to "Keep approved services available with a notification"
    )

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        fields = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            val padding = (18 * resources.displayMetrics.density).toInt()
            setPadding(padding,padding,padding,padding)
        }
        setWorkspacePage(ScrollView(this).apply { addView(fields) })
    }

    override fun onResume() { super.onResume(); showChecklist() }

    private fun text(value: String) = fields.addView(TextView(this).apply { text=value })
    private fun button(value: String, click: () -> Unit) = fields.addView(Button(this).apply {
        text=value; isAllCaps=false; setOnClickListener { click() }
    })
    private fun selected(key: String) = prefs.getBoolean(key,false)
    private fun allowed(permission: String) = checkSelfPermission(permission)==PackageManager.PERMISSION_GRANTED

    private fun showChecklist() {
        fields.removeAllViews()
        text("Device setup")
        text("Choose the capabilities to set up. After pairing, approve each controller and its volumes in Devices.")
        val host = selected("host")
        for ((key,title) in choices) {
            if(!host && key !in listOf("host","controller")) continue
            fields.addView(CheckBox(this).apply {
                text = title
                isChecked = selected(key)
                setOnCheckedChangeListener { _, enabled ->
                    prefs.edit().putBoolean(key,enabled).apply()
                    showChecklist()
                }
            })
        }
        if(host || selected("controller")) {
            val lan = "android.permission.ACCESS_LOCAL_NETWORK"
            if(Build.VERSION.SDK_INT < 37 || allowed(lan)) text("Local network · Granted")
            else button("Local network · Needs attention · Allow") { requestPermissions(arrayOf(lan),1) }
        }
        if(host && selected("storage")) {
            if(Environment.isExternalStorageManager()) text("Shared storage · Granted")
            else button("Shared storage · Needs attention · Open special access settings") {
                val link = Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION,Uri.parse("package:$packageName"))
                runCatching { startActivity(link) }.onFailure { text("Open Settings → Special app access → All files access → Latilume.") }
            }
            text("Android-protected directories stay private. Inbox and Projects support individual file imports.")
        }
        if(host && listOf("background","ftp","site","storage").any(::selected)) {
            val notifications = getSystemService(NotificationManager::class.java)!!
            if(notifications.areNotificationsEnabled()) text("Notifications · Granted")
            else button("Notifications · Needs attention · Enable") {
                if(Build.VERSION.SDK_INT>=33 && !allowed("android.permission.POST_NOTIFICATIONS"))
                    requestPermissions(arrayOf("android.permission.POST_NOTIFICATIONS"),2)
                else startActivity(Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE,packageName))
            }
            text("A visible notification lets you stop each active service. Review battery settings if the phone interrupts sharing.")
        }
        if(host && selected("ftp")) text("FTP exposes passwords and file contents on the LAN. Each remote activation requires confirmation here.")
        if(host || selected("controller")) button("Continue to Devices") { startActivity(Intent(this,DevicesActivity::class.java)); finish() }
        button("Save and close") { finish() }
    }
    override fun onRequestPermissionsResult(requestCode:Int,permissions:Array<out String>,grantResults:IntArray) {
        super.onRequestPermissionsResult(requestCode,permissions,grantResults)
        showChecklist()
        if(grantResults.any { it != PackageManager.PERMISSION_GRANTED }) {
            button("Declined · Review Latilume app permissions") {
                startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS,Uri.parse("package:$packageName")))
            }
        }
    }
}
