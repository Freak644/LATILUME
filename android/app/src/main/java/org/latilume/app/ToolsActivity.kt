package org.latilume.app

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.text.Editable
import android.text.TextWatcher
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

class ToolsActivity : Activity() {
    private lateinit var list: LinearLayout
    private val groups = linkedMapOf(
        "Storage" to listOf("Files","Transfers","FTP Server"),
        "Compute" to listOf("Web Hosting","Resources","Deploy App","Terminal","Compute Pool"),
        "Remote" to listOf("Remote Desktop","Screen Mirror","Keyboard & Mouse","Second Display","Unlock"),
        "Media" to listOf("Camera & Mic","Audio"),
        "System" to listOf("Permissions","Device setup","Activity Logs","Automation","Backups")
    )
    private val screens = mapOf(
        "Files" to FoldersActivity::class.java, "Transfers" to FoldersActivity::class.java,
        "FTP Server" to DevicesActivity::class.java, "Web Hosting" to DevicesActivity::class.java,
        "Permissions" to DevicesActivity::class.java, "Resources" to InventoryActivity::class.java,
        "Device setup" to SetupActivity::class.java
    )
    private val prefs by lazy { getSharedPreferences("pinned-tools", MODE_PRIVATE) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val tools = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            val pad = (20 * resources.displayMetrics.density).toInt()
            setPadding(pad, pad, pad, pad)
        }
        tools.addView(TextView(this).apply { text = "All tools"; textSize = 26f })
        val search = EditText(this).apply { hint="Search tools"; setSingleLine() }
        tools.addView(search)
        list = LinearLayout(this).apply { orientation=LinearLayout.VERTICAL }
        tools.addView(list)
        search.addTextChangedListener(object: TextWatcher {
            override fun beforeTextChanged(s:CharSequence?, start:Int, count:Int, after:Int) {}
            override fun onTextChanged(s:CharSequence?, start:Int,before:Int,count:Int) { render(s.toString()) }
            override fun afterTextChanged(s:Editable?) {}
        })
        render("")
        setWorkspacePage(ScrollView(this).apply { addView(tools) })
    }

    private fun render(query:String) {
        list.removeAllViews()
        val pinned=screens.keys.filter { prefs.getBoolean(it,false) }
        val sections=linkedMapOf("Pinned" to pinned).apply { putAll(groups) }
        for ((group,tools) in sections) {
            val matches=tools.filter { it.contains(query,ignoreCase=true) }
            if(matches.isEmpty()) continue
            list.addView(TextView(this).apply { text=group; textSize=19f })
            for (name in matches) {
                val target=screens[name]
                if(target==null) {
                    list.addView(TextView(this).apply { text="$name · Planned" })
                } else {
                    val row=LinearLayout(this)
                    row.addView(Button(this).apply {
                        text=name; isAllCaps=false
                        setOnClickListener { startActivity(Intent(this@ToolsActivity,target).putExtra("tool",name)) }
                    },LinearLayout.LayoutParams(0,-2,1f))
                    val isPinned=name in pinned
                    row.addView(Button(this).apply {
                        text=if(isPinned) "Unpin" else "Pin"
                        contentDescription="$text $name"
                        setOnClickListener { prefs.edit().putBoolean(name,!isPinned).apply();render(query) }
                    })
                    list.addView(row)
                }
            }
        }
        if(list.childCount==0) list.addView(TextView(this).apply {text="No matching tools."})
    }
}
