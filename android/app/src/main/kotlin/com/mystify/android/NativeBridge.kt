package com.mystify.android

import android.content.Context
import android.os.Build
import java.util.Locale

/**
 * JNI entry point into `libmystify_android.so`.
 */
object NativeBridge {
    const val OPCODE_PLAY: Int = 0
    const val OPCODE_PAUSE: Int = 1
    const val OPCODE_TOGGLE: Int = 2
    const val OPCODE_NEXT: Int = 3
    const val OPCODE_PREV: Int = 4
    const val OPCODE_SEEK: Int = 5
    const val OPCODE_STOP: Int = 6
    const val OPCODE_DUCK: Int = 7

    private val loaded: Boolean = runCatching {
        System.loadLibrary("mystify_android")
    }.isSuccess

    fun isLoaded(): Boolean = loaded

    fun initialize(context: Context): Boolean {
        if (!loaded) return false
        val app = context.applicationContext
        val model = Build.MODEL?.takeIf { it.isNotBlank() } ?: "Mystify Android"
        val locale = Locale.getDefault().toLanguageTag().takeIf { it.isNotBlank() } ?: "en"
        return nativeInit(
            app,
            app.filesDir.absolutePath,
            app.cacheDir.absolutePath,
            model,
            locale
        )
    }

    fun updateSafeInsets(top: Int, right: Int, bottom: Int, left: Int) {
        if (!loaded) return
        nativeUpdateSafeInsets(
            top.coerceAtLeast(0).toFloat(),
            right.coerceAtLeast(0).toFloat(),
            bottom.coerceAtLeast(0).toFloat(),
            left.coerceAtLeast(0).toFloat()
        )
    }

    fun summary(): String = if (loaded) nativeBridgeSummary() else "native library not loaded"

    fun selfTest(): String = if (loaded) nativeSelfTest() else """{"ok":false,"error":"not_loaded"}"""

    fun mediaCommand(opcode: Int, arg: Long = 0L): Boolean {
        if (!loaded) return false
        return nativeMediaCommand(opcode, arg)
    }

    @JvmStatic
    private external fun nativeInit(
        appContext: Context,
        filesDir: String,
        cacheDir: String,
        deviceModel: String,
        systemLocale: String
    ): Boolean

    @JvmStatic
    private external fun nativeUpdateSafeInsets(
        top: Float,
        right: Float,
        bottom: Float,
        left: Float
    )

    @JvmStatic
    private external fun nativeBridgeSummary(): String

    @JvmStatic
    private external fun nativeSelfTest(): String

    @JvmStatic
    private external fun nativeMediaCommand(opcode: Int, arg: Long): Boolean
}
