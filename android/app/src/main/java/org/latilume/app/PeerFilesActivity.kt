package org.latilume.app

import android.app.Activity
import android.os.Bundle
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import org.json.JSONObject
import java.io.File
import java.util.concurrent.Executors

/** One pane at a time. File contents remain in the bounded native relay. */
class PeerFilesActivity : Activity() {
    private lateinit var body: LinearLayout
    private val worker = Executors.newSingleThreadExecutor()
    private var peer = ""
    private var remote = true
    private val paths = arrayOf("", "")
    private var job: Selection? = null

    private data class Selection(val remote: Boolean, val path: String, val root: String, val size: Long, val name: String)

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        peer = intent.getStringExtra("peer") ?: run { finish(); return }
        body = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            val pad = (16 * resources.displayMetrics.density).toInt()
            setPadding(pad,pad,pad,pad)
        }
        setWorkspacePage(ScrollView(this).apply { addView(body) })
        worker.execute {
            val prepared = runCatching {
                val inbox = File(noBackupFilesDir, "Shared/Inbox")
                inbox.mkdirs()
                val result = JSONObject(Pairing.execute(noBackupFilesDir.path,"choose",
                    JSONObject().put("peer",peer).put("path",inbox.path).toString()))
                check(!result.has("error")) { result.optString("error") }
            }
            runOnUiThread { if(!isFinishing && !isDestroyed) {
                prepared.fold({ browse() }, { label(it.message ?: "Inbox unavailable") })
            } }
        }
    }

    override fun onDestroy() {
        worker.shutdownNow()
        super.onDestroy()
    }

    private fun label(s: String) = body.addView(TextView(this).apply { text=s; textSize=17f })
    private fun button(s: String, click: () -> Unit) = body.addView(Button(this).apply {
        text=s; isAllCaps=false; setOnClickListener { click() }
    })
    private fun call(side: Boolean, request: JSONObject): JSONObject {
        val cmd=JSONObject().put("peer",peer).put("remote",side).put("request",request)
        val result=JSONObject(Pairing.execute(noBackupFilesDir.path,"files",cmd.toString()))
        if(result.has("error")) throw IllegalStateException(result.getString("error"))
        return result
    }
    private fun request(op: String,path: String,root: String) = JSONObject().put("op",op).put("path",path).put("root",root)
    private fun join(dir:String,name:String) = if (dir.isEmpty()) name else "$dir/$name"

    private fun browse(message: String = "", offset: Long = 0) {
        val side = remote
        val index = if (side) 1 else 0
        val path = paths[index]
        body.removeAllViews()
        label("Loading folder…")
        worker.execute {
            val read = runCatching { call(side,JSONObject().put("op","list").put("path",path).put("limit",64).put("offset",offset)) }
            runOnUiThread {
                if (isDestroyed || isFinishing) return@runOnUiThread
                body.removeAllViews()
                label((if (side) "Device " + peer.take(12) else "This phone · Inbox") + " /$path")
                if(message.isNotEmpty()) label(message)
                button(if (side) "Open phone Inbox" else "Open paired host") { remote=!remote; browse() }
                if(path.isNotEmpty()) button("Up") { paths[index]=path.substringBeforeLast('/',""); browse() }
                val listing=read.getOrElse { label(it.message ?: "Connection interrupted"); button("Retry") { browse() }; return@runOnUiThread }
                val root=listing.optString("root")
                val selected=job
                if(selected != null && selected.remote!=side && listing.optBoolean("write")) {
                    button("Copy " + selected.name + " here") { copy(selected,join(path,selected.name),root,false) }
                    if (canMove) button("Move " + selected.name + " here") { copy(selected,join(path,selected.name),root,true) }
                }
                val entries=listing.getJSONArray("items")
                for(i in 0 until entries.length()) {
                    val entry=entries.getJSONObject(i)
                    if(entry.optBoolean("trash")) continue
                    val name=entry.getString("name")
                    val child=join(path,name)
                    if(entry.getBoolean("folder")) button("Folder · $name") { paths[index]=child; browse() }
                    else button("Select $name") {
                        job=Selection(side,child,root,entry.getLong("size"),name)
                        canMove=listing.optBoolean("delete")
                        remote=!remote
                        browse("Choose destination for $name")
                    }
                }
                if(offset>0) button("Previous page") { browse(offset=(offset-64).coerceAtLeast(0)) }
                if(!listing.isNull("next")) button("Next page") { browse(offset=listing.getLong("next")) }
            }
        }
    }
    private var canMove=false
    private fun copy(source: Selection, destination: String, root: String, move: Boolean) {
        body.removeAllViews()
        label("Transferring " + source.name)
        val cancel=java.util.concurrent.atomic.AtomicBoolean(false)
        button("Pause") { cancel.set(true) }
        worker.execute {
            val result=runCatching {
                val hash=call(source.remote,request("hash",source.path,source.root)).getString("hash")
                val dest=request("offset",destination,root).put("hash",hash)
                var offset=call(!source.remote,dest).getLong("offset")
                check(offset<=source.size) { "Partial file changed." }
                while(offset<source.size || source.size==0L) {
                    check(!cancel.get() && !Thread.currentThread().isInterrupted) { "Paused. Choose the destination again to resume." }
                    val pump=JSONObject().put("op","pump")
                        .put("source",request("read",source.path,source.root).put("offset",offset))
                        .put("dest",JSONObject(dest.toString()).put("offset",offset))
                    val written=call(source.remote,pump).getLong("written")
                    if(source.size==0L) break
                    check(written>0) { "Source changed. Original retained." }
                    offset+=written
                }
                check(!cancel.get() && !Thread.currentThread().isInterrupted) { "Paused" }
                call(!source.remote,dest.put("op","commit"))
                check(call(!source.remote,request("hash",destination,root)).getString("hash")==hash &&
                    call(source.remote,request("hash",source.path,source.root)).getString("hash")==hash) { "Verification failed. Original retained." }
                if(move) call(source.remote,request("trash",source.path,source.root).put("hash",hash))
            }
            runOnUiThread { if(!isDestroyed && !isFinishing) {
                if(result.isSuccess) job=null
                browse(result.exceptionOrNull()?.message ?: "Transfer verified")
            } }
        }
    }
}
