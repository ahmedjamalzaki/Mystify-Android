package com.mystify.android

import android.content.Context

/**
 * JNI entry point into `libmystify_android.so`.
 */
object NativeBridge {
    private val loaded: Boolean = runCatching {
        System.loadLibrary("mystify_android")
    }.isSuccess

    fun isLoaded(): Boolean = loaded

    fun initialize(context: Context): Boolean {
        if (!loaded) return false
        val app = context.applicationContext
        return nativeInit(
            app,
            app.filesDir.absolutePath,
            app.cacheDir.absolutePath
        )
    }

    fun summary(): String = if (loaded) nativeBridgeSummary() else "native library not loaded"

    fun selfTest(): String = if (loaded) nativeSelfTest() else """{"ok":false,"error":"not_loaded"}"""

    @JvmStatic
    private external fun nativeInit(
        appContext: Context,
        filesDir: String,
        cacheDir: String
    ): Boolean

    @JvmStatic
    private external fun nativeBridgeSummary(): String

    @JvmStatic
    private external fun nativeSelfTest(): String
}
