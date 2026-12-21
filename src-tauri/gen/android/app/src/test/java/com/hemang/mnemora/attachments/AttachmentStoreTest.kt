package com.hemang.mnemora.attachments

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import java.io.File
import java.nio.file.Files

/** Which files the page and the sheet may have Kotlin hand to other apps: the attachments store only. */
class AttachmentStoreTest {
    @get:Rule val folder = TemporaryFolder()

    private val sha = "ab".repeat(32)

    private fun root(): File = AttachmentFiles.storeRoot(folder.newFolder("data"), "com.hemang.mnemora")

    @Test
    fun theStoreIsWhereRustKeepsItBesideTheDatabase() {
        val data = File("/data/user/0/com.hemang.mnemora")
        assertEquals(
            File("/data/user/0/com.hemang.mnemora/com.hemang.mnemora/data/attachments"),
            AttachmentFiles.storeRoot(data, "com.hemang.mnemora"),
        )
    }

    @Test
    fun aHashNamesAFileInItsShardFolder() {
        val root = root()
        assertEquals(File(root, "ab/$sha"), AttachmentFiles.blobFile(root, sha))
    }

    @Test
    fun anythingThatIsNotALowercaseSha256IsRefused() {
        val root = root()
        for (bad in listOf("", "ab", "../../mnemora.db", "../" + "a".repeat(61), sha.uppercase(), sha + "0", " $sha", "$sha/..")) {
            assertNull("accepted <$bad>", AttachmentFiles.blobFile(root, bad))
        }
    }

    @Test
    fun aShardFolderThatIsALinkOutOfTheStoreIsRefused() {
        val root = root()
        val outside = folder.newFolder("databases")
        File(outside, sha).writeText("secret")
        root.mkdirs()
        Files.createSymbolicLink(File(root, "ab").toPath(), outside.toPath())
        assertNull(AttachmentFiles.blobFile(root, sha))
    }

    @Test
    fun aFileLinkedToOutsideTheStoreIsRefused() {
        val root = root()
        val outside = folder.newFile("mnemora.db")
        File(root, "ab").mkdirs()
        Files.createSymbolicLink(File(root, "ab/$sha").toPath(), outside.toPath())
        assertNull(AttachmentFiles.blobFile(root, sha))
    }

    @Test
    fun aStoredFileIsFoundOnceItIsThere() {
        val root = root()
        assertFalse(AttachmentFiles.blobFile(root, sha)!!.isFile)
        File(root, "ab").mkdirs()
        File(root, "ab/$sha").writeText("bytes")
        assertTrue(AttachmentFiles.blobFile(root, sha)!!.isFile)
        assertNotNull(AttachmentFiles.PickKind.parse("camera"))
        assertEquals(AttachmentFiles.PickKind.ANY, AttachmentFiles.PickKind.parse("../x"))
    }
}
