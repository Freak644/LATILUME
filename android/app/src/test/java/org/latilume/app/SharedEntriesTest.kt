package org.latilume.app

import java.nio.file.Files
import org.junit.Assert.assertEquals
import org.junit.Test

class SharedEntriesTest {
    @Test fun appStorageAliasKeepsRootsAndFilesVisibleWithoutFollowingChildLinks() {
        val temp = Files.createTempDirectory("shared-entries")
        val alias = temp.resolve("alias")
        val link = temp.resolve("private/Shared/Inbox/link")
        try {
            val app = Files.createDirectory(temp.resolve("private"))
            Files.createSymbolicLink(alias, app)
            val base = alias.resolve("Shared").toFile()
            val inbox = base.resolve("Inbox")
            check(inbox.mkdirs())
            check(base.resolve("Projects").mkdirs())
            check(base.resolve("Other").mkdirs())
            inbox.resolve("verified.txt").writeText("fixture")
            inbox.resolve(".latilume-part-test").writeText("partial")
            Files.createSymbolicLink(link, temp)
            assertEquals(listOf("Inbox", "Projects"), sharedEntries(base, true).map { it.name })
            assertEquals(listOf("verified.txt"), sharedEntries(inbox, false).map { it.name })
        } finally {
            Files.deleteIfExists(link)
            Files.deleteIfExists(alias)
            temp.toFile().deleteRecursively()
        }
    }
}
