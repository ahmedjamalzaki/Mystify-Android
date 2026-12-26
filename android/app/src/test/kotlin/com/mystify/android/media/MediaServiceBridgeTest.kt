package com.mystify.android.media

import com.mystify.android.NativeBridge
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * Host JVM tests verifying metadata sanitization and media command opcode contract.
 */
class MediaServiceBridgeTest {
    @Test
    fun sanitizesControlCharsAndClampsLength() {
        assertEquals("Mystify", MediaServiceBridge.sanitizeMetadataText(null, "Mystify"))
        assertEquals("Mystify", MediaServiceBridge.sanitizeMetadataText("   \n\t ", "Mystify"))
        assertEquals("Hello World", MediaServiceBridge.sanitizeMetadataText("Hello\u0000 World\n", "Mystify"))
        assertEquals(20, MediaServiceBridge.sanitizeMetadataText("a".repeat(100), "Mystify", maxLen = 20).length)
    }

    @Test
    fun opcodesAreDistinctAndMatchRustContract() {
        val codes = listOf(
            NativeBridge.OPCODE_PLAY,
            NativeBridge.OPCODE_PAUSE,
            NativeBridge.OPCODE_TOGGLE,
            NativeBridge.OPCODE_NEXT,
            NativeBridge.OPCODE_PREV,
            NativeBridge.OPCODE_SEEK,
            NativeBridge.OPCODE_STOP,
            NativeBridge.OPCODE_DUCK
        )
        assertEquals(8, codes.toSet().size)
        assertEquals((0..7).toList(), codes)
    }
}
