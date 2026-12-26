package com.mystify.android.media

import android.content.Context
import android.content.Intent
import androidx.core.content.ContextCompat
import java.util.concurrent.atomic.AtomicReference

/**
 * JNI bridge invoked by `crates/mystify/src/media.rs` to keep the Android
 * foreground `MystifyMediaService` notification & lockscreen controls in sync.
 */
object MediaServiceBridge {
    private val contextRef = AtomicReference<Context?>(null)

    fun attach(context: Context) {
        contextRef.set(context.applicationContext)
    }

    internal fun sanitizeMetadataText(raw: String?, fallback: String, maxLen: Int = 200): String {
        val cleaned = raw
            ?.filter { it.code >= 0x20 && it.code != 0x7F }
            ?.trim()
            .orEmpty()
        if (cleaned.isEmpty()) return fallback
        return if (cleaned.length > maxLen) cleaned.substring(0, maxLen) else cleaned
    }

    @JvmStatic
    fun syncState(
        title: String,
        artist: String,
        album: String,
        artUrl: String,
        isPlaying: Boolean,
        positionMs: Long,
        durationMs: Long,
        canNext: Boolean,
        canPrev: Boolean
    ) {
        val ctx = contextRef.get() ?: return
        val intent = Intent(ctx, MystifyMediaService::class.java).apply {
            action = MystifyMediaService.ACTION_SYNC_STATE
            putExtra(MystifyMediaService.EXTRA_TITLE, sanitizeMetadataText(title, "Mystify"))
            putExtra(MystifyMediaService.EXTRA_ARTIST, sanitizeMetadataText(artist, ""))
            putExtra(MystifyMediaService.EXTRA_ALBUM, sanitizeMetadataText(album, ""))
            putExtra(MystifyMediaService.EXTRA_IS_PLAYING, isPlaying)
            putExtra(MystifyMediaService.EXTRA_POSITION_MS, positionMs.coerceAtLeast(0L))
            putExtra(MystifyMediaService.EXTRA_DURATION_MS, durationMs.coerceAtLeast(0L))
            putExtra(MystifyMediaService.EXTRA_CAN_NEXT, canNext)
            putExtra(MystifyMediaService.EXTRA_CAN_PREV, canPrev)
        }
        runCatching {
            if (isPlaying) {
                ContextCompat.startForegroundService(ctx, intent)
            } else {
                ctx.startService(intent)
            }
        }
    }

    @JvmStatic
    fun stopService() {
        val ctx = contextRef.get() ?: return
        runCatching {
            ctx.stopService(Intent(ctx, MystifyMediaService::class.java))
        }
    }
}
