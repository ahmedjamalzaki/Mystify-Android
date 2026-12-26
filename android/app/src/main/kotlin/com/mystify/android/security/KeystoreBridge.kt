package com.mystify.android.security

import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Hardware-backed AndroidKeyStore AES-256-GCM bridge invoked by Rust via JNI.
 * Payload wire format: [12-byte IV || ciphertext || 16-byte GCM authentication tag].
 */
object KeystoreBridge {
    private const val KEYSTORE_PROVIDER = "AndroidKeyStore"
    private const val KEY_ALIAS = "com.mystify.android.session_key_v1"
    private const val TRANSFORMATION = "AES/GCM/NoPadding"
    private const val KEY_SIZE_BITS = 256
    internal const val IV_LEN_BYTES = 12
    internal const val TAG_LEN_BITS = 128
    internal const val TAG_LEN_BYTES = TAG_LEN_BITS / 8
    internal val AAD: ByteArray = "mystify-android-session-v1".toByteArray(Charsets.UTF_8)

    internal fun validatePayloadBounds(payload: ByteArray) {
        val minSize = IV_LEN_BYTES + TAG_LEN_BYTES
        require(payload.size >= minSize) {
            "Encrypted session payload too short: ${payload.size} < $minSize"
        }
    }

    private fun getOrCreateKey(): SecretKey {
        val store = KeyStore.getInstance(KEYSTORE_PROVIDER).apply { load(null) }
        val existing = store.getKey(KEY_ALIAS, null) as? SecretKey
        if (existing != null) return existing

        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, KEYSTORE_PROVIDER)
        val spec = KeyGenParameterSpec.Builder(
            KEY_ALIAS,
            KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
        )
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setKeySize(KEY_SIZE_BITS)
            .setRandomizedEncryptionRequired(true)
            .build()
        generator.init(spec)
        return generator.generateKey()
    }

    @JvmStatic
    fun encrypt(plaintext: ByteArray): ByteArray {
        val cipher = Cipher.getInstance(TRANSFORMATION)
        cipher.init(Cipher.ENCRYPT_MODE, getOrCreateKey())
        cipher.updateAAD(AAD)
        val ciphertext = cipher.doFinal(plaintext)
        val iv = cipher.iv
        require(iv.size == IV_LEN_BYTES) { "Unexpected GCM IV length: ${iv.size}" }
        val out = ByteArray(iv.size + ciphertext.size)
        System.arraycopy(iv, 0, out, 0, iv.size)
        System.arraycopy(ciphertext, 0, out, iv.size, ciphertext.size)
        return out
    }

    @JvmStatic
    fun decrypt(payload: ByteArray): ByteArray {
        validatePayloadBounds(payload)
        val iv = payload.copyOfRange(0, IV_LEN_BYTES)
        val ciphertext = payload.copyOfRange(IV_LEN_BYTES, payload.size)
        val cipher = Cipher.getInstance(TRANSFORMATION)
        val spec = GCMParameterSpec(TAG_LEN_BITS, iv)
        cipher.init(Cipher.DECRYPT_MODE, getOrCreateKey(), spec)
        cipher.updateAAD(AAD)
        return cipher.doFinal(ciphertext)
    }
}
