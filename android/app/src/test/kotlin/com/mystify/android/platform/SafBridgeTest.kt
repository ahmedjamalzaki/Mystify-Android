package com.mystify.android.platform

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.io.File
import java.nio.file.Files

class SafBridgeTest {
    @Test
    fun sanitizeSegmentRejectsTraversalAndUnsafeChars() {
        val rejected = listOf(
            "",
            " ",
            ".",
            "..",
            "../secret.mp3",
            "dir/song.mp3",
            "dir\\song.mp3",
            "song.mp3:stream",
            "bad\u0000.mp3",
            "bad\n.mp3",
            "trailing.",
            "trailing ",
            "a".repeat(181)
        )
        for (input in rejected) {
            assertNull("expected rejection for: $input", SafPathPolicy.sanitizeSegment(input))
        }
        assertEquals("Artist - Song.flac", SafPathPolicy.sanitizeSegment("Artist - Song.flac"))
        assertEquals("lyrics.lrc", SafPathPolicy.sanitizeSegment("lyrics.lrc"))
    }

    @Test
    fun extensionAllowlistAndSizeCapsAreEnforced() {
        assertTrue(SafPathPolicy.isAllowedExtension("track.FLAC", SafPathPolicy.KIND_FOLDER))
        assertTrue(SafPathPolicy.isAllowedExtension("track.mp3", SafPathPolicy.KIND_FOLDER))
        assertTrue(SafPathPolicy.isAllowedExtension("track.lrc", SafPathPolicy.KIND_FOLDER))
        assertFalse(SafPathPolicy.isAllowedExtension("evil.apk", SafPathPolicy.KIND_FOLDER))
        assertFalse(SafPathPolicy.isAllowedExtension("lib.so", SafPathPolicy.KIND_FOLDER))
        assertFalse(SafPathPolicy.isAllowedExtension("run.sh", SafPathPolicy.KIND_FOLDER))
        assertFalse(SafPathPolicy.isAllowedExtension("theme.css", SafPathPolicy.KIND_FOLDER))

        assertTrue(SafPathPolicy.isAllowedExtension("cover.png", SafPathPolicy.KIND_IMAGE))
        assertFalse(SafPathPolicy.isAllowedExtension("cover.svg", SafPathPolicy.KIND_IMAGE))
        assertTrue(SafPathPolicy.isAllowedExtension("plugin.js", SafPathPolicy.KIND_EXTENSION))
        assertFalse(SafPathPolicy.isAllowedExtension("plugin.js.exe", SafPathPolicy.KIND_EXTENSION))
        assertTrue(SafPathPolicy.isAllowedExtension("glass.css", SafPathPolicy.KIND_THEME))

        assertEquals(SafPathPolicy.MAX_LYRIC_BYTES, SafPathPolicy.maxBytesFor("song.lrc", SafPathPolicy.KIND_FOLDER))
        assertEquals(SafPathPolicy.MAX_AUDIO_BYTES, SafPathPolicy.maxBytesFor("song.flac", SafPathPolicy.KIND_FOLDER))
        assertEquals(SafPathPolicy.MAX_IMAGE_BYTES, SafPathPolicy.maxBytesFor("art.jpg", SafPathPolicy.KIND_IMAGE))
        assertEquals(SafPathPolicy.MAX_SCRIPT_OR_CSS_BYTES, SafPathPolicy.maxBytesFor("t.css", SafPathPolicy.KIND_THEME))
        assertNull(SafPathPolicy.maxBytesFor("payload.dex", SafPathPolicy.KIND_FOLDER))
    }

    @Test
    fun resolveWithinRootPreventsEscape() {
        val root = Files.createTempDirectory("mystify-saf-test").toFile()
        try {
            val ok = SafPathPolicy.resolveWithinRoot(root, listOf("Album", "Song.mp3"))
            assertNotNull(ok)
            assertTrue(ok!!.path.startsWith(root.canonicalFile.path + File.separator))

            assertNull(SafPathPolicy.resolveWithinRoot(root, emptyList()))
            assertNull(SafPathPolicy.resolveWithinRoot(root, listOf("..", "outside.mp3")))
            assertNull(SafPathPolicy.resolveWithinRoot(root, listOf("Album", "..", "x.mp3")))
            assertNull(SafPathPolicy.resolveWithinRoot(root, listOf("/etc/passwd")))
        } finally {
            root.deleteRecursively()
        }
    }

    @Test
    fun treeKeyIsDeterministicAndFilesystemSafe() {
        val k1 = SafPathPolicy.treeKey("content://com.android.externalstorage.documents/tree/primary%3AMusic")
        val k2 = SafPathPolicy.treeKey("content://com.android.externalstorage.documents/tree/primary%3AMusic")
        val k3 = SafPathPolicy.treeKey("content://com.android.externalstorage.documents/tree/primary%3AOther")
        assertEquals(16, k1.length)
        assertEquals(k1, k2)
        assertNotEquals(k1, k3)
        assertTrue(k1.all { it in '0'..'9' || it in 'a'..'f' })
    }
}
