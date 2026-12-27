package org.latilume.app

import android.content.Context
import android.os.Environment
import android.os.storage.StorageManager
import org.json.JSONArray
import org.json.JSONObject

internal fun Context.sharedVolumes(): JSONArray {
    val volumes = JSONArray()
    if (!Environment.isExternalStorageManager()) return volumes
    for (volume in getSystemService(StorageManager::class.java)!!.storageVolumes) {
        val directory = volume.directory ?: continue
        if (volume.state != Environment.MEDIA_MOUNTED && volume.state != Environment.MEDIA_MOUNTED_READ_ONLY) continue
        val media = if (volume.isPrimary) "internal" else volume.uuid ?: continue
        volumes.put(JSONObject().put("label", if (volume.isPrimary) "Internal shared storage" else "SD card · $media")
            .put("media", media).put("path", directory.absolutePath).put("removable", volume.isRemovable))
    }
    return volumes
}

internal fun Context.refreshVolumes() {
    Pairing.execute(noBackupFilesDir.path, "set_volumes", sharedVolumes().toString())
}

internal fun Context.refreshNetworkProfile() {
    val manager = getSystemService(android.net.ConnectivityManager::class.java)!!
    val network = manager.activeNetwork
    val boot = android.provider.Settings.Global.getInt(contentResolver, android.provider.Settings.Global.BOOT_COUNT, -1)
    val profile = if (network != null && boot >= 0) "$boot/${network.networkHandle}" else ""
    Pairing.execute(noBackupFilesDir.path, "network_profile", profile)
}
