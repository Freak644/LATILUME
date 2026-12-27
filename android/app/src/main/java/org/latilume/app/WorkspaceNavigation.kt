package org.latilume.app

import android.app.Activity
import android.content.Intent
import android.view.View
import android.view.WindowInsets
import android.widget.Button
import android.widget.LinearLayout

internal fun Activity.setWorkspacePage(content: View) {
    val layout = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
    layout.addView(content, LinearLayout.LayoutParams(-1, 0, 1f))
    val bar = LinearLayout(this)
    layout.addView(bar, -1, -2)
    layout.setOnApplyWindowInsetsListener { _, insets ->
        val safe = insets.getInsets(WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout())
        bar.setPadding(safe.left, 0, safe.right, safe.bottom)
        insets
    }
    for ((label, target) in listOf("Home" to MainActivity::class.java,
        "Devices" to DevicesActivity::class.java, "Files" to FoldersActivity::class.java,
        "Tools" to ToolsActivity::class.java)) {
        bar.addView(Button(this).apply {
            text = label
            isAllCaps = false
            isEnabled = this@setWorkspacePage.javaClass != target
            setOnClickListener {
                startActivity(Intent(this@setWorkspacePage, target).addFlags(Intent.FLAG_ACTIVITY_REORDER_TO_FRONT))
            }
        }, LinearLayout.LayoutParams(0, -2, 1f))
    }
    setContentView(layout)
}
