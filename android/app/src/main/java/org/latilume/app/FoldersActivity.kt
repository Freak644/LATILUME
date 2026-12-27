package org.latilume.app

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.view.WindowInsets
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import java.io.File

/** Android's document picker grants access to a single import or export. */
@Suppress("DEPRECATION")
class FoldersActivity : Activity() {
    private val base get() = File(noBackupFilesDir, "Shared")
    private lateinit var body: LinearLayout
    private lateinit var current: File
    private var selected: File? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        current = File(savedInstanceState?.getString("folder") ?: base.path)
        selected = savedInstanceState?.getString("selected")?.let { File(it) }
        body = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        setWorkspacePage(ScrollView(this).apply {
            addView(body)
            setOnApplyWindowInsetsListener { view, insets ->
                val bars = insets.getInsets(WindowInsets.Type.systemBars())
                view.setPadding(24 + bars.left, 24 + bars.top, 24 + bars.right, 24 + bars.bottom)
                insets
            }
        })
        for (name in sharedFolders) File(base, name).mkdirs()
        showFolder()
    }

    override fun onSaveInstanceState(outState: Bundle) {
        outState.putString("folder", current.path)
        outState.putString("selected", selected?.path)
        super.onSaveInstanceState(outState)
    }

    private fun button(label: String, action: () -> Unit) {
        body.addView(Button(this).apply { text = label; isAllCaps = false; setOnClickListener { action() } })
    }

    private fun showFolder(message: String = "Choose a folder or tap a file to export it.") {
        body.removeAllViews()
        body.addView(TextView(this).apply { text = "Shared/${current.relativeTo(base).path}\n$message" })
        button("Done") { finish() }
        if (current == base) {
            val hosts = LinearLayout(this).also { it.orientation = LinearLayout.VERTICAL; body.addView(it) }
            Pairing.worker.execute {
                val state = runCatching { org.json.JSONObject(Pairing.execute(noBackupFilesDir.path,"view","")) }.getOrNull()
                val trusted = state?.optJSONArray("trusted")
                runOnUiThread {
                    if (!isDestroyed && hosts.parent === body && state?.optString("role") in listOf("Controller","Hybrid") && trusted != null) {
                        for (i in 0 until trusted.length()) {
                            val id = trusted.getJSONObject(i).getString("id")
                            hosts.addView(Button(this).apply {
                                text = "Files · " + id.take(12)
                                setOnClickListener { startActivity(Intent(this@FoldersActivity,PeerFilesActivity::class.java).putExtra("peer",id)) }
                            })
                        }
                    }
                }
            }
        }
        if (current != base) {
            button("Up") { current = requireNotNull(current.parentFile); showFolder() }
            button("Import file") {
                startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                    type = "*/*"
                    addCategory(Intent.CATEGORY_OPENABLE)
                }, 1)
            }
        }
        val entries = sharedEntries(current, current == base)
        if (current == base && entries.size != sharedFolders.size) {
            body.addView(TextView(this).apply { text = "Some folders are unavailable. Check app storage." })
        }
        entries.forEach { item ->
            if (item.isDirectory) button("Folder · " + item.name) { current = item; showFolder() }
            else button(item.name) {
                selected = item
                startActivityForResult(Intent(Intent.ACTION_CREATE_DOCUMENT).apply {
                    type = "application/octet-stream"
                    putExtra(Intent.EXTRA_TITLE, item.name)
                }, 2)
            }
        }
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (resultCode != RESULT_OK) return
        val uri = data?.data ?: return
        val folder = current
        val source = selected
        body.removeAllViews()
        body.addView(TextView(this).apply { text = "Copying…" })
        Thread {
            val result = runCatching {
                if (requestCode == 1) {
                    val column = android.provider.OpenableColumns.DISPLAY_NAME
                    val name = contentResolver.query(uri, arrayOf(column), null, null, null)?.use {
                        if (it.moveToFirst()) it.getString(0) else null
                    } ?: "Import"
                    require(name.isNotBlank() && name != "." && name != ".." && !name.startsWith(".latilume-"))
                    require(name.none { it == '/' || it == '\\' || it.isISOControl() })
                    val target = File(folder, name)
                    val temp = File.createTempFile(".latilume-part-", null, folder)
                    try {
                        requireNotNull(contentResolver.openInputStream(uri)).use { input ->
                            temp.outputStream().use { input.copyTo(it) }
                        }
                        java.nio.file.Files.move(temp.toPath(), target.toPath())
                    } finally {
                        temp.delete()
                    }
                } else {
                    requireNotNull(source).inputStream().use { input ->
                        requireNotNull(contentResolver.openOutputStream(uri, "wt")).use { input.copyTo(it) }
                    }
                }
            }
            runOnUiThread {
                if (!isDestroyed) showFolder(if (result.isSuccess) "Copied." else "Copy failed. Check access, name and available space.")
            }
        }.start()
    }
}
