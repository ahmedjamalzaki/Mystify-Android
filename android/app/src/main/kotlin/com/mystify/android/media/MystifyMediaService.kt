package com.mystify.android.media

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.os.Build
import android.os.IBinder
import android.support.v4.media.MediaMetadataCompat
import android.support.v4.media.session.MediaSessionCompat
import android.support.v4.media.session.PlaybackStateCompat
import androidx.core.app.NotificationCompat
import androidx.core.app.ServiceCompat
import androidx.media.app.NotificationCompat.MediaStyle
import com.mystify.android.MainActivity
import com.mystify.android.NativeBridge
import com.mystify.android.audio.AudioFocusController

/**
 * Foreground playback service exposing Android lockscreen, notification, and
 * Bluetooth/headset transport controls via MediaSessionCompat.
 */
class MystifyMediaService : Service() {
    companion object {
        const val CHANNEL_ID = "mystify_playback"
        const val NOTIFICATION_ID = 1001
        const val ACTION_SYNC_STATE = "com.mystify.android.action.SYNC_STATE"
        const val ACTION_PLAY_PAUSE = "com.mystify.android.action.PLAY_PAUSE"
        const val ACTION_NEXT = "com.mystify.android.action.NEXT"
        const val ACTION_PREV = "com.mystify.android.action.PREV"
        const val ACTION_STOP = "com.mystify.android.action.STOP"

        const val EXTRA_TITLE = "title"
        const val EXTRA_ARTIST = "artist"
        const val EXTRA_ALBUM = "album"
        const val EXTRA_IS_PLAYING = "is_playing"
        const val EXTRA_POSITION_MS = "position_ms"
        const val EXTRA_DURATION_MS = "duration_ms"
        const val EXTRA_CAN_NEXT = "can_next"
        const val EXTRA_CAN_PREV = "can_prev"
    }

    private lateinit var session: MediaSessionCompat
    private lateinit var audioFocus: AudioFocusController
    private var pausedByFocus = false

    override fun onCreate() {
        super.onCreate()
        ensureChannel()
        session = MediaSessionCompat(this, "MystifyMediaSession").apply {
            setCallback(object : MediaSessionCompat.Callback() {
                override fun onPlay() {
                    NativeBridge.mediaCommand(NativeBridge.OPCODE_PLAY)
                }

                override fun onPause() {
                    NativeBridge.mediaCommand(NativeBridge.OPCODE_PAUSE)
                }

                override fun onSkipToNext() {
                    NativeBridge.mediaCommand(NativeBridge.OPCODE_NEXT)
                }

                override fun onSkipToPrevious() {
                    NativeBridge.mediaCommand(NativeBridge.OPCODE_PREV)
                }

                override fun onSeekTo(pos: Long) {
                    NativeBridge.mediaCommand(NativeBridge.OPCODE_SEEK, pos.coerceAtLeast(0L))
                }

                override fun onStop() {
                    NativeBridge.mediaCommand(NativeBridge.OPCODE_STOP)
                    stopForegroundAndSelf()
                }
            })
            isActive = true
        }

        audioFocus = AudioFocusController(
            context = this,
            onPauseRequired = {
                pausedByFocus = true
                NativeBridge.mediaCommand(NativeBridge.OPCODE_PAUSE)
            },
            onDuckChanged = { ducked ->
                NativeBridge.mediaCommand(NativeBridge.OPCODE_DUCK, if (ducked) 1L else 0L)
            },
            onResumeAllowed = {
                if (pausedByFocus) {
                    pausedByFocus = false
                    NativeBridge.mediaCommand(NativeBridge.OPCODE_PLAY)
                }
            }
        )
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_PLAY_PAUSE -> NativeBridge.mediaCommand(NativeBridge.OPCODE_TOGGLE)
            ACTION_NEXT -> NativeBridge.mediaCommand(NativeBridge.OPCODE_NEXT)
            ACTION_PREV -> NativeBridge.mediaCommand(NativeBridge.OPCODE_PREV)
            ACTION_STOP -> {
                NativeBridge.mediaCommand(NativeBridge.OPCODE_STOP)
                stopForegroundAndSelf()
                return START_NOT_STICKY
            }
            ACTION_SYNC_STATE -> handleSync(intent)
        }
        return START_NOT_STICKY
    }

    private fun handleSync(intent: Intent) {
        val title = intent.getStringExtra(EXTRA_TITLE) ?: "Mystify"
        val artist = intent.getStringExtra(EXTRA_ARTIST) ?: ""
        val album = intent.getStringExtra(EXTRA_ALBUM) ?: ""
        val isPlaying = intent.getBooleanExtra(EXTRA_IS_PLAYING, false)
        val positionMs = intent.getLongExtra(EXTRA_POSITION_MS, 0L)
        val durationMs = intent.getLongExtra(EXTRA_DURATION_MS, 0L)
        val canNext = intent.getBooleanExtra(EXTRA_CAN_NEXT, false)
        val canPrev = intent.getBooleanExtra(EXTRA_CAN_PREV, false)

        if (isPlaying) {
            audioFocus.requestFocus()
        }

        session.setMetadata(
            MediaMetadataCompat.Builder()
                .putString(MediaMetadataCompat.METADATA_KEY_TITLE, title)
                .putString(MediaMetadataCompat.METADATA_KEY_ARTIST, artist)
                .putString(MediaMetadataCompat.METADATA_KEY_ALBUM, album)
                .putLong(MediaMetadataCompat.METADATA_KEY_DURATION, durationMs)
                .build()
        )

        var actions = PlaybackStateCompat.ACTION_PLAY or
            PlaybackStateCompat.ACTION_PAUSE or
            PlaybackStateCompat.ACTION_PLAY_PAUSE or
            PlaybackStateCompat.ACTION_SEEK_TO or
            PlaybackStateCompat.ACTION_STOP
        if (canNext) actions = actions or PlaybackStateCompat.ACTION_SKIP_TO_NEXT
        if (canPrev) actions = actions or PlaybackStateCompat.ACTION_SKIP_TO_PREVIOUS

        val state = if (isPlaying) PlaybackStateCompat.STATE_PLAYING else PlaybackStateCompat.STATE_PAUSED
        session.setPlaybackState(
            PlaybackStateCompat.Builder()
                .setActions(actions)
                .setState(state, positionMs, if (isPlaying) 1.0f else 0.0f)
                .build()
        )

        val notification = buildNotification(title, artist, isPlaying)
        if (isPlaying) {
            val fgType = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK
            } else {
                0
            }
            ServiceCompat.startForeground(this, NOTIFICATION_ID, notification, fgType)
        } else {
            val nm = getSystemService(NotificationManager::class.java)
            nm?.notify(NOTIFICATION_ID, notification)
            ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_DETACH)
        }
    }

    private fun buildNotification(title: String, artist: String, isPlaying: Boolean): Notification {
        val openApp = PendingIntent.getActivity(
            this,
            0,
            Intent(this, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )

        val prev = serviceActionIntent(1, ACTION_PREV)
        val toggle = serviceActionIntent(2, ACTION_PLAY_PAUSE)
        val next = serviceActionIntent(3, ACTION_NEXT)

        return NotificationCompat.Builder(this, CHANNEL_ID)
            .setSmallIcon(android.R.drawable.ic_media_play)
            .setContentTitle(title)
            .setContentText(artist)
            .setContentIntent(openApp)
            .setVisibility(NotificationCompat.VISIBILITY_PUBLIC)
            .setOnlyAlertOnce(true)
            .setOngoing(isPlaying)
            .addAction(android.R.drawable.ic_media_previous, "Previous", prev)
            .addAction(
                if (isPlaying) android.R.drawable.ic_media_pause else android.R.drawable.ic_media_play,
                if (isPlaying) "Pause" else "Play",
                toggle
            )
            .addAction(android.R.drawable.ic_media_next, "Next", next)
            .setStyle(
                MediaStyle()
                    .setMediaSession(session.sessionToken)
                    .setShowActionsInCompactView(0, 1, 2)
            )
            .build()
    }

    private fun serviceActionIntent(requestCode: Int, action: String): PendingIntent {
        val intent = Intent(this, MystifyMediaService::class.java).setAction(action)
        return PendingIntent.getService(
            this,
            requestCode,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
    }

    private fun stopForegroundAndSelf() {
        audioFocus.abandonFocus()
        ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE)
        stopSelf()
    }

    private fun ensureChannel() {
        val nm = getSystemService(NotificationManager::class.java) ?: return
        if (nm.getNotificationChannel(CHANNEL_ID) == null) {
            val channel = NotificationChannel(
                CHANNEL_ID,
                "Playback",
                NotificationManager.IMPORTANCE_LOW
            ).apply {
                description = "Mystify playback controls"
                setShowBadge(false)
            }
            nm.createNotificationChannel(channel)
        }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        audioFocus.abandonFocus()
        session.release()
        super.onDestroy()
    }
}
