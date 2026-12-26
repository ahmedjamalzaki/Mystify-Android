package com.mystify.android.platform

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Host JVM tests for AndroidPlatformBridge URL hardening and safe-area insets.
 */
class AndroidPlatformBridgeTest {
    @Test
    fun allowsOnlyHttpAndHttpsWithHost() {
        assertTrue(AndroidPlatformBridge.isAllowedExternalUrl("https://accounts.spotify.com/pair"))
        assertTrue(AndroidPlatformBridge.isAllowedExternalUrl("https://github.com/ahmedjamalzaki/Mystify-Android"))
        assertTrue(AndroidPlatformBridge.isAllowedExternalUrl("http://localhost:8080/callback"))

        assertFalse(AndroidPlatformBridge.isAllowedExternalUrl(""))
        assertFalse(AndroidPlatformBridge.isAllowedExternalUrl("javascript:alert(1)"))
        assertFalse(AndroidPlatformBridge.isAllowedExternalUrl("file:///etc/passwd"))
        assertFalse(AndroidPlatformBridge.isAllowedExternalUrl("content://com.android.providers/secret"))
        assertFalse(AndroidPlatformBridge.isAllowedExternalUrl("intent://scan/#Intent;end"))
        assertFalse(AndroidPlatformBridge.isAllowedExternalUrl("https://"))
        assertFalse(AndroidPlatformBridge.isAllowedExternalUrl("https://example.com/\nInjected"))
    }

    @Test
    fun safeInsetsClampAndReturnDefensiveCopy() {
        AndroidPlatformBridge.updateSafeInsets(96, -4, 48, 0)
        val first = AndroidPlatformBridge.safeInsetsPx()
        assertArrayEquals(floatArrayOf(96f, 0f, 48f, 0f), first, 0.001f)
        first[0] = 999f
        val second = AndroidPlatformBridge.safeInsetsPx()
        assertArrayEquals(floatArrayOf(96f, 0f, 48f, 0f), second, 0.001f)
    }
}
