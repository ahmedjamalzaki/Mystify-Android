package com.mystify.android.platform

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Handler
import android.os.Looper
import androidx.browser.customtabs.CustomTabsIntent
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import java.lang.ref.WeakReference
import java.net.URI
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicReference

/**
 * Host platform callbacks invoked by `rust-glass` via JNI:
 * clipboard, Chrome Custom Tabs external links, soft keyboard (IME),
 * and safe-area window insets.
 */
object AndroidPlatformBridge {
    private val activityRef = AtomicReference<WeakReference<Activity>?>(null)
    private val safeInsets = AtomicReference(floatArrayOf(0f, 0f, 0f, 0f))
    private val mainHandler by lazy { Handler(Looper.getMainLooper()) }

    fun attach(activity: Activity) {
        activityRef.set(WeakReference(activity))
    }

    fun detach(activity: Activity) {
        val current = activityRef.get()?.get()
        if (current === activity) {
            activityRef.set(null)
        }
    }

    internal fun updateSafeInsets(top: Int, right: Int, bottom: Int, left: Int) {
        safeInsets.set(
            floatArrayOf(
                top.coerceAtLeast(0).toFloat(),
                right.coerceAtLeast(0).toFloat(),
                bottom.coerceAtLeast(0).toFloat(),
                left.coerceAtLeast(0).toFloat()
            )
        )
    }

    /**
     * Strictly allows only `https://` and `http://` URLs with a non-empty host
     * and no ASCII control characters (blocks `javascript:`, `file:`, `content:`, `intent:`).
     */
    internal fun isAllowedExternalUrl(url: String): Boolean {
        if (url.isBlank() || url.any { it.code < 0x20 || it.code == 0x7F }) {
            return false
        }
        return runCatching {
            val parsed = URI(url)
            val scheme = parsed.scheme?.lowercase() ?: return false
            (scheme == "https" || scheme == "http") && !parsed.host.isNullOrBlank()
        }.getOrDefault(false)
    }

    private fun <T> runOnMainSync(timeoutMs: Long = 1000L, block: () -> T): T? {
        if (Looper.myLooper() == Looper.getMainLooper()) {
            return runCatching(block).getOrNull()
        }
        val result = AtomicReference<T?>(null)
        val latch = CountDownLatch(1)
        mainHandler.post {
            try {
                result.set(runCatching(block).getOrNull())
            } finally {
                latch.countDown()
            }
        }
        latch.await(timeoutMs, TimeUnit.MILLISECONDS)
        return result.get()
    }

    @JvmStatic
    fun clipboardGet(): String? {
        val activity = activityRef.get()?.get() ?: return null
        return runOnMainSync {
            val cm = activity.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
                ?: return@runOnMainSync null
            val clip = cm.primaryClip ?: return@runOnMainSync null
            if (clip.itemCount == 0) return@runOnMainSync null
            clip.getItemAt(0).coerceToText(activity)?.toString()
        }
    }

    @JvmStatic
    fun clipboardSet(text: String) {
        val activity = activityRef.get()?.get() ?: return
        mainHandler.post {
            runCatching {
                val cm = activity.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
                    ?: return@runCatching
                cm.setPrimaryClip(ClipData.newPlainText("Mystify", text))
            }
        }
    }

    @JvmStatic
    fun openUrl(url: String) {
        if (!isAllowedExternalUrl(url)) return
        val activity = activityRef.get()?.get() ?: return
        mainHandler.post {
            val uri = Uri.parse(url)
            val launched = runCatching {
                CustomTabsIntent.Builder().build().launchUrl(activity, uri)
            }.isSuccess
            if (!launched) {
                runCatching {
                    activity.startActivity(Intent(Intent.ACTION_VIEW, uri))
                }
            }
        }
    }

    @JvmStatic
    fun setImeVisible(visible: Boolean) {
        val activity = activityRef.get()?.get() ?: return
        mainHandler.post {
            runCatching {
                val controller = WindowCompat.getInsetsController(activity.window, activity.window.decorView)
                if (visible) {
                    controller.show(WindowInsetsCompat.Type.ime())
                } else {
                    controller.hide(WindowInsetsCompat.Type.ime())
                }
            }
        }
    }

    @JvmStatic
    fun safeInsetsPx(): FloatArray = safeInsets.get().copyOf()
}
