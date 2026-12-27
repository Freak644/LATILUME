package org.latilume.app

import android.app.Activity
import android.app.AlertDialog
import android.app.NotificationManager
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Typeface
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.InputFilter
import android.text.InputType
import android.view.View
import android.view.WindowInsets
import android.view.WindowManager
import android.widget.ArrayAdapter
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.Spinner
import android.widget.TextView
import org.json.JSONObject
import java.util.concurrent.Executors

internal object Pairing {
    val worker = Executors.newSingleThreadExecutor()
    init { System.loadLibrary("latilume_lan") }

    @JvmStatic external fun execute(directory: String, action: String, argument: String): String
}

class DevicesActivity : Activity() {
    companion object {
        @Volatile var visible = false
            private set
        private const val LAN = "android.permission.ACCESS_LOCAL_NETWORK"
        // Serialize shutdown and startup across activity recreation.
        private val worker = Pairing.worker
    }

    private val handler = Handler(Looper.getMainLooper())
    private lateinit var page: LinearLayout
    private lateinit var status: TextView
    private lateinit var countdown: TextView
    private lateinit var controls: LinearLayout
    private var shape = ""
    private var active = false
    private var generation = 0
    private val poll = Runnable { command("tick") }

    private fun dp(value: Int) = (resources.displayMetrics.density * value).toInt()

    private fun LinearLayout.label(value: String, heading: Boolean = false) =
        TextView(context).also {
            it.text = value
            it.textSize = if (heading) 21f else 16f
            it.setTextColor(getColor(R.color.ink))
            if (heading) it.setTypeface(null, Typeface.BOLD)
            it.setPadding(0, dp(10), 0, dp(6))
            addView(it)
        }

    private fun button(value: String, action: () -> Unit) {
        controls.addView(Button(this).apply {
            text = value
            isAllCaps = false
            setOnClickListener { action() }
        }, -1, -2)
    }

    private fun field(hintId: Int) = EditText(this).also {
        it.setHint(hintId)
        it.setSingleLine()
        it.isSaveEnabled = false
        it.importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO
        controls.addView(it, -1, -2)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.setDecorFitsSystemWindows(false)
        val scroll = ScrollView(this)
        scroll.setOnApplyWindowInsetsListener { view, insets ->
            val safe = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
            view.setPadding(safe.left, safe.top, safe.right, safe.bottom)
            insets
        }
        page = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(22), dp(18), dp(22), dp(24))
        }
        page.label(intent.getStringExtra("tool") ?: getString(R.string.devices), true)
        page.label(getString(R.string.lan_hint))
        status = page.label(getString(R.string.lan_disabled))
        status.setTextColor(getColor(R.color.accent))
        status.accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
        countdown = page.label("")
        controls = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        page.addView(controls)
        scroll.addView(page)
        setWorkspacePage(scroll)
    }

    override fun onStart() {
        super.onStart()
        visible = true
        active = true
        command("tick")
    }

    override fun onStop() {
        visible = false
        active = false
        generation++
        handler.removeCallbacks(poll)
        controls.removeAllViews()
        shape = ""
        val directory = noBackupFilesDir.path
        worker.execute { runCatching { Pairing.execute(directory, "leave", "") } }
        super.onStop()
    }

    private var previouslyStartedFtp = false

    private fun startFtp(options: String) {
        val info = android.app.ActivityManager.MemoryInfo()
        getSystemService(android.app.ActivityManager::class.java)!!.getMemoryInfo(info)
        if (!ftpMemoryAvailable(info.lowMemory, info.availMem, JSONObject(options).getInt("limit"))) {
            AlertDialog.Builder(this).setMessage("Check the client limit and available memory.")
                .setPositiveButton("OK", null).show()
            return
        }
        FtpService.pending = options
        try {
            startForegroundService(Intent(this, FtpService::class.java).setAction("start"))
            previouslyStartedFtp = true
        } catch (_: RuntimeException) {
            FtpService.pending = null
            status.text = "FTP service unavailable."
        }
    }

    private fun configureFtp(ip: String, volumes: org.json.JSONArray, requester: String?, policy: JSONObject?) {
        if (Build.VERSION.SDK_INT >= 33 &&
            checkSelfPermission("android.permission.POST_NOTIFICATIONS") != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(arrayOf("android.permission.POST_NOTIFICATIONS"), 2)
            return
        }
        val manager = getSystemService(NotificationManager::class.java)!!
        if (!manager.areNotificationsEnabled() ||
            manager.getNotificationChannel("ftp")?.importance == NotificationManager.IMPORTANCE_NONE) {
            AlertDialog.Builder(this).setMessage("Enable FTP notifications in Settings first.")
                .setPositiveButton("OK", null).show()
            return
        }
        val form = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(18), dp(6), dp(18), dp(6))
        }
        form.label("FTP exposes passwords and files unencrypted. Use a unique password. Start only if you trust the LAN on $ip.")
        val exports=policy?.optJSONArray("ftp")
        val approved=if(exports==null) emptySet() else (0 until exports.length()).map {exports.getString(it)}.toSet()
        val future=policy?.optBoolean("future_ftp")==true
        val limited=approved.isNotEmpty() || future
        val localFolders=if(limited) emptyList() else sharedFolders
        val choices = (0 until volumes.length()).map { volumes.getJSONObject(it) }.filter {
            !limited || it.getString("id") in approved || (future && it.optBoolean("removable"))
        }
        if(limited && choices.isEmpty()) {status.text="Approved FTP volume unavailable. Review volume permissions.";return}
        val labels = localFolders + choices.map { it.getString("label") }
        val ids = localFolders + choices.map { it.getString("id") }
        val pref = getSharedPreferences("ftp-export", MODE_PRIVATE)
        val key = requester ?: "local"
        val folder = Spinner(this).apply {
            adapter = ArrayAdapter(context, android.R.layout.simple_spinner_dropdown_item, labels)
            setSelection(ids.indexOf(pref.getString(key,null)).coerceAtLeast(0))
        }
        form.addView(folder)
        fun entry(title: String, initial: String, type: Int) = EditText(this).apply {
            hint = title
            inputType = type
            setSingleLine()
            isSaveEnabled = false
            importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO
            setText(initial)
            form.label(title)
            form.addView(this)
        }
        val user = entry("Username", "latilume", InputType.TYPE_CLASS_TEXT)
        val secret = entry("Unique password (12+ characters)", java.util.UUID.randomUUID().toString().take(16),
            InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD)
        val port = entry("Port", "2121", InputType.TYPE_CLASS_NUMBER)
        val limit = entry("Client limit (1–16)", "4", InputType.TYPE_CLASS_NUMBER)
        val write = android.widget.CheckBox(this).apply { text = "Allow changes, replacement and deletion"; isEnabled = !limited || policy?.optBoolean("ftpWrite")==true }
        form.addView(write)
        val dialog = AlertDialog.Builder(this).setTitle("Unencrypted FTP")
            .setView(ScrollView(this).apply { addView(form) })
            .setNegativeButton(android.R.string.cancel, null)
            .setPositiveButton("Trust LAN and start") { _, _ ->
                val name = user.text.toString()
                val number = port.text.toString().toIntOrNull() ?: 0
                if (!name.matches(Regex("[A-Za-z0-9_.-]{1,64}")) || name.lowercase() in listOf("ftp", "anonymous") ||
                    secret.text.toString().toByteArray().size !in 12..128 || number !in 1024..65535 || number == 42561) {
                    AlertDialog.Builder(this).setMessage("Use a named account, unique password and port 1024–65535 except 42561.")
                        .setPositiveButton("OK", null).show()
                } else {
                    pref.edit().putString(key,ids[folder.selectedItemPosition]).apply()
                    startFtp(JSONObject().put("ip", ip).put("trusted", true).put("label", folder.selectedItem.toString())
                        .put("requester", requester).put("volume", choices.getOrNull(folder.selectedItemPosition - localFolders.size)?.getString("id"))
                        .put("user", name).put("password", secret.text.toString()).put("port", number)
                        .put("limit", limit.text.toString().toIntOrNull() ?: 0).put("write", write.isChecked).toString())
                }
            }.create()
        dialog.window?.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN)
        dialog.window?.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        dialog.show()
    }

    private fun ftpControls(data: JSONObject) {
        val ftp = data.optJSONObject("ftp")
        if (ftp == null) {
            if (!data.isNull("ftpRequest")) {
                controls.label("Device " + data.getString("ftpRequest").take(12) + " requests unencrypted FTP. Only you can start it.")
                button("Decline request") { command("ftp_deny") }
            }
            button("FTP server") {
                val requester = data.optString("ftpRequest").takeIf { !data.isNull("ftpRequest") }
                val peers=data.getJSONArray("trusted")
                val policy=(0 until peers.length()).map {peers.getJSONObject(it)}.find {it.getString("id")==requester}?.optJSONObject("policy")
                configureFtp(data.getString("local"),data.getJSONArray("volumes"),requester,policy)
            }
            if (previouslyStartedFtp && data.isNull("ftpRequest")) {
                button("Restart unencrypted FTP") { configureFtp(data.getString("local"),data.getJSONArray("volumes"),null,null) }
            }
        } else {
            button("Stop FTP") { command("ftp_stop") }
            controls.label("Unencrypted FTP · " + ftp.getString("address"), true)
            val clients = ftp.getJSONArray("clients")
            controls.label((if (ftp.getBoolean("write")) "Read/write" else "Read only") +
                " · Clients " + clients.length() + "/" + ftp.getInt("limit"))
            for (i in 0 until clients.length()) {
                val client = clients.getJSONObject(i)
                val id = client.getLong("id")
                controls.label(client.getString("activity") + " · " + client.getLong("bytes") + " bytes")
                button("Disconnect $id") { command("ftp_disconnect", id.toString()) }
            }
            val events = ftp.getJSONArray("logs")
            for (i in 0 until events.length()) controls.label(events.getString(i))
        }
    }

    private fun startFileAccess(grant: String? = null) {
        val manager = getSystemService(NotificationManager::class.java)!!
        if (Build.VERSION.SDK_INT >= 33 && checkSelfPermission("android.permission.POST_NOTIFICATIONS") != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(arrayOf("android.permission.POST_NOTIFICATIONS"), 2)
            return
        }
        if (!manager.areNotificationsEnabled() || manager.getNotificationChannel("files")?.importance == NotificationManager.IMPORTANCE_NONE) {
            status.text = "Enable file access notifications in Settings."
            return
        }
        try {
            startForegroundService(Intent(this, FileAccessService::class.java).setAction("enable").putExtra("grant", grant))
        } catch (_: RuntimeException) {
            status.text = "File access unavailable. Check notification and background settings."
        }
    }

    private fun storageSettings() {
        AlertDialog.Builder(this).setTitle("Access shared storage")
            .setMessage("Allow Latilume to manage shared files using Android Settings. Then choose which volumes each paired device can read or change. You can also use Inbox and Projects without granting whole-storage access.")
            .setNegativeButton("Cancel", null).setPositiveButton("Open settings") { _, _ ->
                val intent = Intent(android.provider.Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION,
                    android.net.Uri.parse("package:$packageName"))
                runCatching { startActivity(intent) }.onFailure { status.text = "Open Settings → Special app access → All files access → Latilume." }
            }.show()
    }

    private fun reviewVolumes(id: String, data: JSONObject) {
        val volumes = data.getJSONArray("volumes")
        val form = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        form.label("Select shared files for this controller on " + data.getString("local") + ". Protected Android directories and hidden files are excluded.")
        fun check(label: String) = android.widget.CheckBox(this).also { it.text = label; form.addView(it) }
        val choices = (0 until volumes.length()).map { volumes.getJSONObject(it) }.map {
            it.getString("id") to check(it.getString("label"))
        }
        val write = check("Allow changes")
        val delete = check("Allow deletion")
        form.label("Separate FTP export scope. Each remote activation requires confirmation on this phone.")
        val exports=(0 until volumes.length()).map { volumes.getJSONObject(it) }.map {
            it.getString("id") to check("FTP · "+it.getString("label"))
        }
        val ftpWrite=check("Allow FTP changes and deletion")
        val futureFtp=check("Include newly inserted SD cards for FTP")
        val site = check("Allow a static website on this LAN")
        val future = check("Include newly inserted SD cards")
        val remember = check(if (data.optBoolean("canRemember")) "Remember for this network connection" else "Session only · network identity unavailable").apply { isEnabled = data.optBoolean("canRemember") }
        val auto = check("Resume these grants when Latilume opens on this trusted connection").apply { isEnabled = false }
        remember.setOnCheckedChangeListener { _, checked -> auto.isEnabled=checked; if(!checked) auto.isChecked=false }
        AlertDialog.Builder(this).setTitle("Permissions · " + id.take(12))
            .setView(ScrollView(this).apply { addView(form) }).setNegativeButton("Cancel", null)
            .setNeutralButton("Revoke access") { _, _ -> command("revoke_access", id) }
            .setPositiveButton("Apply access") { _, _ ->
                val read = org.json.JSONArray(choices.filter { it.second.isChecked }.map { it.first })
                startFileAccess(JSONObject().put("id", id).put("network", data.getString("scope"))
                    .put("read", read).put("write", write.isChecked).put("delete", write.isChecked && delete.isChecked)
                    .put("ftp",org.json.JSONArray(exports.filter { it.second.isChecked }.map { it.first }))
                    .put("ftpWrite",ftpWrite.isChecked).put("future_ftp",futureFtp.isChecked)
                    .put("auto", auto.isChecked && remember.isChecked).put("site", site.isChecked).put("future", future.isChecked).put("remember", remember.isChecked).toString())
            }.show()
    }

    private fun shareFolder(id: String) {
        val form = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(20), dp(8), dp(20), dp(8))
        }
        form.label("Allow reading until you leave Devices. Existing files, trash and pending uploads count toward the quota in MB.")
        val picker = Spinner(this).apply {
            adapter = ArrayAdapter(context, android.R.layout.simple_spinner_dropdown_item, sharedFolders)
        }
        val quota = EditText(this).apply {
            hint = "Quota in MB"
            inputType = InputType.TYPE_CLASS_NUMBER
            setText("500")
        }
        val write = android.widget.CheckBox(this).apply { text = "Allow uploads, rename and restore" }
        val delete = android.widget.CheckBox(this).apply { text = "Allow trash and replacement" }
        form.addView(picker)
        form.addView(quota)
        form.addView(write)
        form.addView(delete)
        AlertDialog.Builder(this).setTitle("Share with ${id.take(12)}?")
            .setView(form).setNegativeButton(android.R.string.cancel, null)
            .setPositiveButton("Share folder") { _, _ ->
                val limit = quota.text.toString().toIntOrNull() ?: 0
                if (limit !in 1..1000000 || (delete.isChecked && !write.isChecked)) {
                    AlertDialog.Builder(this).setMessage("Use 1–1000000 MB. Trash requires write access.")
                        .setPositiveButton(android.R.string.ok, null).show()
                } else {
                    command("share", JSONObject().put("id", id).put("label", picker.selectedItem.toString())
                        .put("quota", limit).put("write", write.isChecked).put("delete", delete.isChecked).toString())
                }
            }.show()
    }

    private fun allowHosting(id: String) {
        val info = android.app.ActivityManager.MemoryInfo()
        getSystemService(android.app.ActivityManager::class.java)!!.getMemoryInfo(info)
        if (info.lowMemory || info.availMem < 4_000_000L) {
            AlertDialog.Builder(this).setMessage("Low memory. Free space in RAM before enabling hosting.")
                .setPositiveButton("OK", null).show()
            return
        }
        if (Build.VERSION.SDK_INT >= 33 &&
            checkSelfPermission("android.permission.POST_NOTIFICATIONS") != PackageManager.PERMISSION_GRANTED) {
            status.text = "Enable notifications, then choose Allow hosting again."
            requestPermissions(arrayOf("android.permission.POST_NOTIFICATIONS"), 2)
            return
        }
        val manager = getSystemService(NotificationManager::class.java)!!
        if (!manager.areNotificationsEnabled() ||
            manager.getNotificationChannel("hosting")?.importance == NotificationManager.IMPORTANCE_NONE) {
            AlertDialog.Builder(this).setMessage("Enable LAN hosting notifications in Settings first.")
                .setPositiveButton("OK", null).show()
            return
        }
        AlertDialog.Builder(this)
            .setTitle("Allow hosting for ${id.take(12)}?")
            .setMessage("This controller can start and stop one HTML page at a time. Anyone on this subnet can read it over unencrypted HTTP. The session stays active after you leave. Stop LAN or use the notification to end access.")
            .setNegativeButton("Cancel", null)
            .setPositiveButton("Allow session") { _, _ ->
                try {
                    startForegroundService(Intent(this, HostingService::class.java).putExtra("peer", id))
                } catch (_: RuntimeException) {
                    status.text = "Hosting unavailable. Check permissions and retry."
                }
            }.show()
    }

    private fun permitted() = Build.VERSION.SDK_INT < 37 ||
        checkSelfPermission(LAN) == PackageManager.PERMISSION_GRANTED

    private fun command(action: String, argument: String = "") {
        if (!active) return
        handler.removeCallbacks(poll)
        val version = ++generation
        val directory = noBackupFilesDir.path
        worker.execute {
            val result = runCatching {
                refreshNetworkProfile()
                if (action == "tick") refreshVolumes()
                JSONObject(Pairing.execute(directory, action, argument))
            }.getOrNull()
            handler.post {
                if (!active || version != generation) return@post
                if (result == null || !result.has("role")) {
                    status.setText(R.string.lan_failure)
                    return@post
                }
                render(result)
                handler.postDelayed(poll, 650)
            }
        }
    }

    private fun render(data: JSONObject) {
        val role = data.getString("role")
        val pending = data.optJSONObject("pending")
        val seconds = pending?.optInt("seconds") ?: data.optInt("invite")
        val allowed = permitted()
        val notice = data.getString("notice")
        if (status.text.toString() != notice) status.text = notice
        countdown.visibility = if (seconds > 0) View.VISIBLE else View.GONE
        if (seconds > 0) {
            val text = getString(R.string.expires, countdownUpperBound(seconds))
            if (countdown.text.toString() != text) countdown.text = text
        }

        // Keep the keyboard, input contents and focus across polling ticks.
        pending?.remove("seconds")
        data.remove("notice")
        data.put("invite", seconds > 0)
        val layout = data.toString() + allowed
        if (shape == layout) return
        shape = layout
        controls.removeAllViews()
        if (pending != null) window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        else window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
        var address: EditText? = null
        if (role == "Off") {
            previouslyStartedFtp = false
            button("My shared folders") {
                startActivity(Intent(this, FoldersActivity::class.java))
            }
            val interfaces = data.getJSONArray("interfaces")
            when {
                !allowed -> {
                    controls.label(getString(R.string.lan_denied))
                    button(getString(R.string.allow_lan)) { requestPermissions(arrayOf(LAN), 1) }
                }
                interfaces.length() == 0 -> controls.label(getString(R.string.no_network))
                else -> {
                    val ips = List(interfaces.length()) { interfaces.getString(it) }
                    val selector = Spinner(this)
                    selector.adapter = ArrayAdapter(this, android.R.layout.simple_spinner_dropdown_item, ips)
                    controls.addView(selector, -1, dp(52))
                    controls.label(getString(R.string.role_hint))
                    for ((label, choice) in listOf("Set up as a host" to "Host", "Use this device as a controller" to "Controller", "Use both" to "Hybrid")) {
                        button(label) { command(choice, selector.selectedItem.toString()) }
                    }
                }
            }
        } else {
            controls.label(getString(R.string.local_role, role, data.getString("local")), true)
            button(getString(R.string.stop_lan)) { command("stop") }
            if (role != "Controller" && pending == null && allowed) {
                if (!android.os.Environment.isExternalStorageManager()) button("Allow shared storage access") { storageSettings() }
                if (data.optInt("fileGrants") > 0) button("Pause file access") { command("pause_access") }
                else if (data.optInt("remembered") > 0) button("Resume approved file access") { startFileAccess() }
                ftpControls(data)
            }
            val hosting = data.optJSONObject("hosting")
            if (hosting != null) {
                controls.label("LAN hosting · ${hosting.getString("health")}", true)
                if (!hosting.isNull("url")) controls.label(hosting.getString("url"))
                controls.label("Requests served · ${hosting.getInt("hits")}")
                controls.label("Stop LAN ends the hosting grant and clears the page.")
                val logs = hosting.getJSONArray("logs")
                for (i in 0 until logs.length()) controls.label(logs.getString(i))
            } else if (pending != null) {
                pairing(pending)
            } else {
                if (role != "Controller") {
                    if (seconds > 0) button(getString(R.string.cancel_pairing)) { command("cancel") }
                    else button(getString(R.string.open_pairing)) { command("invite") }
                }
                if (role != "Host") address = controller(data)
            }
        }
        if (!data.isNull("shared")) {
            controls.label("Sharing " + data.getString("shared"), true)
            button("Stop sharing") { command("unshare") }
        }
        controls.label(getString(R.string.trusted), true)
        val trusted = data.getJSONArray("trusted")
        if (trusted.length() == 0) controls.label(getString(R.string.no_peers))
        for (index in 0 until trusted.length()) {
            val peer = trusted.getJSONObject(index)
            val id = peer.getString("id")
            val ip = peer.getString("address")
            controls.label(getString(R.string.peer, id.take(12), ip))
            address?.let { input ->
                button(getString(R.string.use_address)) { input.setText(ip) }
            }
            if ((role == "Host" || role == "Hybrid") && pending == null && data.isNull("hosting") && allowed) {
                button("Allow hosting") { allowHosting(id) }
            }
            if ((role == "Host" || role == "Hybrid") && pending == null && data.isNull("shared") && allowed) {
                if (data.getJSONArray("volumes").length() > 0) button("Volume permissions") { reviewVolumes(id, data) }
                button("Share files") { shareFolder(id) }
            }
            button(getString(R.string.revoke)) { command("revoke", id) }
        }
    }

    private fun controller(data: JSONObject): EditText {
        controls.label(getString(R.string.connect_hint))
        button(getString(R.string.find_hosts)) { command("scan") }
        val input = field(R.string.address_hint)
        val nearby = data.getJSONArray("nearby")
        for (i in 0 until nearby.length()) {
            val host = nearby.getString(i)
            button(host) { input.setText(host) }
        }
        button(getString(R.string.pair)) { command("pair", input.text.toString()) }
        button(getString(R.string.reconnect)) { command("reconnect", input.text.toString()) }
        return input
    }

    private fun pairing(pending: JSONObject) {
        controls.label(getString(R.string.pair_with, pending.getString("address")), true)
        controls.label(getString(R.string.code_hint))
        controls.label(pending.getString("code"), true)
        if (pending.getBoolean("confirmed")) {
            controls.label(getString(R.string.peer_wait))
        } else {
            val input = field(R.string.other_code)
            input.inputType = InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_VARIATION_PASSWORD
            input.filters = arrayOf(InputFilter.LengthFilter(6))
            button(getString(R.string.confirm)) { command("confirm", input.text.toString()) }
        }
        button(getString(R.string.cancel_pairing)) { command("cancel") }
    }
}
