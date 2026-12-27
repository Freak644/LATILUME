package org.latilume.app

import android.app.Activity
import android.app.ActivityManager
import android.content.pm.PackageManager
import android.graphics.Typeface
import android.net.ConnectivityManager
import android.os.BatteryManager
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.os.Process
import android.os.StatFs
import android.text.InputType
import android.view.View
import android.view.WindowInsets
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import org.json.JSONObject

private object Planner {
    init { System.loadLibrary("latilume_lan") }
    @JvmStatic external fun estimate(request: String, disk: Long, memory: Long): String
}

class InventoryActivity : Activity() {
    private val fields = linkedMapOf<String, EditText>()
    private lateinit var summary: TextView
    private lateinit var details: TextView
    private lateinit var scroll: ScrollView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val pad = (20 * resources.displayMetrics.density).toInt()
        scroll = ScrollView(this)
        scroll.setOnApplyWindowInsetsListener { view, insets ->
            val safe = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
            view.setPadding(safe.left, safe.top, safe.right, safe.bottom)
            insets
        }
        val page = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(pad, pad, pad, pad)
        }
        scroll.addView(page)
        fun label(heading: Boolean = false) = TextView(this).apply {
            textSize = if (heading) 22f else 16f
            if (heading) setTypeface(null, Typeface.BOLD)
            setTextColor(getColor(R.color.ink))
            setPadding(0, pad / 2, 0, 0)
            page.addView(this, -1, -2)
        }
        label(true).setText(R.string.plan_heading)
        summary = label().apply { accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE }
        label(true).setText(R.string.inventory_title)
        details = label()
        label().setText(R.string.assumptions)
        val supported = if (Process.is64Bit()) Build.SUPPORTED_64_BIT_ABIS else Build.SUPPORTED_32_BIT_ABIS
        fun field(key: String, title: String, initial: String) {
            val caption = label().apply { text = title }
            fields[key] = EditText(this).apply {
                id = View.generateViewId()
                isSaveEnabled = false
                caption.labelFor = id
                inputType = if (key == "abi") InputType.TYPE_CLASS_TEXT else InputType.TYPE_CLASS_NUMBER
                setSingleLine()
                setText(savedInstanceState?.getString(key) ?: initial)
                page.addView(this, -1, -2)
            }
        }
        field("abi", "Runtime ABI", supported.firstOrNull().orEmpty())
        field("download", "Download (MB)", "0")
        field("lan", "LAN copy (MB)", "5")
        field("scratch", "Extra workspace (MB)", "2")
        field("installed", "Final size (MB)", "5")
        field("ram", "Expected RAM (MB)", "64")
        field("internet", "Internet speed (Mbps)", "")
        field("local", "LAN speed (Mbps)", "")
        page.addView(Button(this).apply {
            setText(R.string.estimate)
            setOnClickListener {
                currentFocus?.clearFocus()
                window.insetsController?.hide(WindowInsets.Type.ime())
                calculate()
                scroll.post { scroll.scrollTo(0, 0) }
            }
        }, -1, -2)
        setWorkspacePage(scroll)
    }

    override fun onResume() {
        super.onResume()
        calculate()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        fields.forEach { (key, input) -> outState.putString(key, input.text.toString()) }
        super.onSaveInstanceState(outState)
    }

    private fun calculate() {
        val memory = runCatching {
            val info = ActivityManager.MemoryInfo()
            getSystemService(ActivityManager::class.java)!!.getMemoryInfo(info)
            info.availMem.takeIf { info.totalMem > 0 && it in 0..info.totalMem }
        }.getOrNull()
        val disk = runCatching { StatFs(filesDir.path).availableBytes }.getOrNull()
        val request = JSONObject()
        fields.forEach { (key, input) -> request.put(key, input.text.toString().trim()) }
        val result = JSONObject(Planner.estimate(request.toString(), disk ?: -1L, memory ?: -1L))
        summary.text = if (!result.has("verdict")) "Check workload inputs" else buildString {
            appendLine(result.getString("verdict"))
            for ((key, title) in listOf("download" to "Download", "lan" to "LAN copy",
                "peak" to "Temporary peak", "installed" to "Final size", "ram" to "Expected RAM")) {
                appendLine("$title · ${result.getLong(key)} MB")
            }
            append("Estimated transfer time · ")
            append(if (result.isNull("seconds")) "Unknown" else "${result.getLong("seconds")} s")
        }
        details.text = inventory(memory, disk)
    }

    private fun inventory(memory: Long?, disk: Long?): String = buildString {
        fun size(value: Long?) = value?.let { "${it / 1_000_000} MB" } ?: "Unknown"
        val battery = getSystemService(BatteryManager::class.java)
        val percent = runCatching { battery?.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY) }
            .getOrNull()?.takeIf { it in 0..100 }?.let { "$it%" }
        val charging = runCatching { battery?.isCharging }.getOrNull()
        val thermal = runCatching { getSystemService(PowerManager::class.java)?.currentThermalStatus }
            .getOrNull()?.let { listOf("None", "Light", "Moderate", "Severe", "Critical", "Emergency", "Shutdown").getOrNull(it) }
        val speed = runCatching {
            val manager = getSystemService(ConnectivityManager::class.java)!!
            manager.getNetworkCapabilities(manager.activeNetwork)?.linkDownstreamBandwidthKbps
        }.getOrNull()
        val lan = when {
            Build.VERSION.SDK_INT < 37 -> "No runtime prompt"
            checkSelfPermission("android.permission.ACCESS_LOCAL_NETWORK") == PackageManager.PERMISSION_GRANTED -> "Allowed"
            else -> "Not granted"
        }
        appendLine("Android ${Build.VERSION.RELEASE} · API ${Build.VERSION.SDK_INT}")
        appendLine("ABI · ${Build.SUPPORTED_ABIS.joinToString()}")
        appendLine("CPU threads · ${Runtime.getRuntime().availableProcessors()}")
        appendLine("Available RAM · ${size(memory)}")
        appendLine("Free storage · ${size(disk)}")
        appendLine("LAN permission · $lan")
        appendLine("Network · ${linkEstimate(speed)}")
        appendLine("Battery · ${percent ?: "Unknown"}")
        appendLine("Charging · ${when (charging) { true -> "Yes"; false -> "No"; null -> "Unknown" }}")
        append("Thermal · ${thermal ?: "Unknown"}")
    }
}
