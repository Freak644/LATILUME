package org.latilume.app

import android.app.Activity
import android.app.ActivityManager
import android.content.Intent
import android.content.res.ColorStateList
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.os.Bundle
import android.os.StatFs
import android.provider.Settings
import android.text.format.DateFormat
import android.text.format.Formatter
import android.view.Gravity
import android.view.View
import android.view.WindowInsets
import android.widget.Button
import android.widget.CheckBox
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import android.widget.TextView
import java.util.Date

class MainActivity : Activity() {
    private fun dp(size: Int) = (size * resources.displayMetrics.density).toInt()

    private fun LinearLayout.label(size: Int, bold: Boolean = false) =
        TextView(context).also {
            it.textSize = size.toFloat()
            it.setTextColor(getColor(R.color.ink))
            if (bold) it.setTypeface(null, Typeface.BOLD)
            addView(it)
        }

    private fun LinearLayout.card(color: Int = R.color.card) =
        LinearLayout(context).also {
            it.orientation = LinearLayout.VERTICAL
            it.setPadding(dp(20), dp(16), dp(20), dp(16))
            it.background = GradientDrawable().apply {
                cornerRadius = dp(20).toFloat()
                setColor(getColor(color))
            }
            addView(it, LinearLayout.LayoutParams(-1, -2).apply { topMargin = dp(14) })
        }

    private inner class Resource(parent: LinearLayout, title: Int) {
        private val box = parent.card()
        private val value = box.label(19, true)
        private val bar = ProgressBar(this@MainActivity, null, android.R.attr.progressBarStyleHorizontal)

        init {
            value.setText(title)
            box.addView(bar, -1, dp(26))
        }

        private val detail = box.label(16)

        fun update(space: Space?) {
            bar.visibility = if (space == null) View.GONE else View.VISIBLE
            if (space == null) {
                detail.setText(R.string.unavailable)
                return
            }
            bar.progress = space.percent
            detail.text = getString(
                R.string.space,
                Formatter.formatShortFileSize(this@MainActivity, space.available),
                Formatter.formatShortFileSize(this@MainActivity, space.total)
            )
        }
    }

    private lateinit var refresh: () -> Unit

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.setDecorFitsSystemWindows(false)
        val scroll = ScrollView(this)
        scroll.setOnApplyWindowInsetsListener { view, insets ->
            val safe = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
            view.setPadding(safe.left, safe.top, safe.right, safe.bottom)
            insets
        }
        val page = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(20), dp(16), dp(20), dp(24))
        }
        scroll.addView(page)
        val brand = LinearLayout(this).apply { gravity = Gravity.CENTER_VERTICAL }
        page.addView(brand)
        brand.addView(ImageView(this).apply {
            setImageResource(R.mipmap.launcher)
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, dp(46), dp(46))
        brand.label(23, true).apply {
            setPadding(dp(10), 0, 0, 0)
            setText(R.string.app_name)
        }
        brand.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
        brand.addView(Button(this).apply {
            setText(R.string.devices)
            setOnClickListener { startActivity(Intent(this@MainActivity, DevicesActivity::class.java)) }
        })
        val hero = page.card(R.color.navy)
        val privacyTitle = hero.label(15, true).apply {
            setTextColor(getColor(R.color.mint))
            setText(R.string.local)
        }
        val name = hero.label(27, true).apply {
            setTextColor(Color.WHITE)
            setPadding(0, dp(8), 0, dp(4))
        }
        val privacyText = hero.label(15).apply {
            setTextColor(Color.WHITE)
            setText(R.string.privacy)
        }
        val memory = Resource(page, R.string.memory)
        val storage = Resource(page, R.string.storage)
        val showName = CheckBox(this).apply {
            setText(R.string.show_name)
            setTextColor(getColor(R.color.ink))
            buttonTintList = ColorStateList.valueOf(getColor(R.color.accent))
            minHeight = dp(52)
            isChecked = savedInstanceState?.getBoolean("name") == true
        }
        page.addView(showName)
        val updated = page.label(15).apply { accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE }
        fun updateName() {
            name.text = deviceName(showName.isChecked) {
                Settings.Global.getString(contentResolver, Settings.Global.DEVICE_NAME)
            }
        }
        showName.setOnCheckedChangeListener { _, checked ->
            visibleName = checked
            updateName()
        }
        visibleName = showName.isChecked
        refresh = {
            if (HostingService.enabled || FtpService.enabled || FileAccessService.enabled) {
                privacyTitle.text = "LAN hosting enabled"
                privacyText.text = "Open Devices or the notification to stop hosting."
            } else {
                privacyTitle.setText(R.string.local)
                privacyText.setText(R.string.privacy)
            }
            updateName()
            memory.update(capacity {
                val info = ActivityManager.MemoryInfo()
                getSystemService(ActivityManager::class.java)!!.getMemoryInfo(info)
                Space(info.availMem, info.totalMem)
            })
            storage.update(capacity {
                val disk = StatFs(filesDir.path)
                Space(disk.availableBytes, disk.totalBytes)
            })
            updated.text = getString(R.string.updated, DateFormat.getTimeFormat(this).format(Date()))
        }
        val actions = LinearLayout(this)
        page.addView(actions, -1, dp(56))
        actions.addView(Button(this).apply {
            setText(R.string.refresh)
            setOnClickListener { refresh() }
        }, LinearLayout.LayoutParams(0, -1, 1f))
        actions.addView(Button(this).apply {
            setText(R.string.inventory)
            setOnClickListener { startActivity(Intent(this@MainActivity, InventoryActivity::class.java)) }
        }, LinearLayout.LayoutParams(0, -1, 1f))
        page.addView(Button(this).apply {
            text = "Set up this device"
            setOnClickListener { startActivity(Intent(this@MainActivity, SetupActivity::class.java)) }
        })
        setWorkspacePage(scroll)
    }

    private var visibleName = false

    override fun onSaveInstanceState(outState: Bundle) {
        outState.putBoolean("name", visibleName)
        super.onSaveInstanceState(outState)
    }

    override fun onResume() {
        super.onResume()
        refresh()
        if (!FileAccessService.enabled && android.os.Environment.isExternalStorageManager()) {
            Pairing.worker.execute {
                val available=runCatching {
                    refreshNetworkProfile()
                    org.json.JSONObject(Pairing.execute(noBackupFilesDir.path,"auto_available","")).optBoolean("available")
                }.getOrDefault(false)
                if(available) runOnUiThread {
                    if(hasWindowFocus() && !FileAccessService.enabled)
                        runCatching { startForegroundService(Intent(this,FileAccessService::class.java).setAction("automatic")) }
                }
            }
        }
    }
}
