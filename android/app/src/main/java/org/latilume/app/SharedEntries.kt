package org.latilume.app

import java.io.File
import java.nio.file.Files
import java.nio.file.LinkOption

internal val sharedFolders = listOf("Inbox", "Projects")

// The app storage prefix may be an OS alias. Reject links at each child
// without comparing the app's absolute path to its resolved path.
internal fun sharedEntries(directory: File, atRoot: Boolean): List<File> {
    val entries = if (atRoot) sharedFolders.map { File(directory, it) }
        else directory.listFiles()?.toList().orEmpty()
    return entries.filter { entry ->
        val path = entry.toPath()
        !entry.name.startsWith(".latilume-") &&
            (Files.isDirectory(path, LinkOption.NOFOLLOW_LINKS) ||
                (!atRoot && Files.isRegularFile(path, LinkOption.NOFOLLOW_LINKS)))
    }.sortedBy { it.name }
}
