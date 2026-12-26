package com.mystify.android.security

import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Test
import java.security.SecureRandom
import javax.crypto.AEADBadTagException
import javax.crypto.Cipher
import javax.crypto.spec.GCMParameterSpec
import javax.crypto.spec.SecretKeySpec

/**
 * Host JVM tests mirroring KeystoreBridge's wire envelope and AES-256-GCM contract.
 */
class KeystoreFormatTest {
    private fun encryptMirror(key: ByteArray, plaintext: ByteArray): ByteArray {
        val iv = ByteArray(KeystoreBridge.IV_LEN_BYTES).also { SecureRandom().nextBytes(it) }
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(
            Cipher.ENCRYPT_MODE,
            SecretKeySpec(key, "AES"),
            GCMParameterSpec(KeystoreBridge.TAG_LEN_BITS, iv)
        )
        cipher.updateAAD(KeystoreBridge.AAD)
        val ct = cipher.doFinal(plaintext)
        return iv + ct
    }

    private fun decryptMirror(key: ByteArray, payload: ByteArray): ByteArray {
        KeystoreBridge.validatePayloadBounds(payload)
        val iv = payload.copyOfRange(0, KeystoreBridge.IV_LEN_BYTES)
        val ct = payload.copyOfRange(KeystoreBridge.IV_LEN_BYTES, payload.size)
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(
            Cipher.DECRYPT_MODE,
            SecretKeySpec(key, "AES"),
            GCMParameterSpec(KeystoreBridge.TAG_LEN_BITS, iv)
        )
        cipher.updateAAD(KeystoreBridge.AAD)
        return cipher.doFinal(ct)
    }

    @Test
    fun rejectsEmptyAndShortPayloads() {
        assertThrows(IllegalArgumentException::class.java) {
            KeystoreBridge.validatePayloadBounds(ByteArray(0))
        }
        assertThrows(IllegalArgumentException::class.java) {
            KeystoreBridge.validatePayloadBounds(ByteArray(KeystoreBridge.IV_LEN_BYTES + KeystoreBridge.TAG_LEN_BYTES - 1))
        }
    }

    @Test
    fun roundtripAndTamperRejection() {
        val key = ByteArray(32) { 0x42.toByte() }
        val plaintext = """{"refresh_token":"probe-secret"}""".toByteArray(Charsets.UTF_8)
        val first = encryptMirror(key, plaintext)
        val second = encryptMirror(key, plaintext)
        assertFalse(first.contentEquals(second))
        assertArrayEquals(plaintext, decryptMirror(key, first))

        val tampered = first.copyOf()
        tampered[tampered.lastIndex] = (tampered[tampered.lastIndex].toInt() xor 0x55).toByte()
        assertThrows(AEADBadTagException::class.java) {
            decryptMirror(key, tampered)
        }
    }
}
