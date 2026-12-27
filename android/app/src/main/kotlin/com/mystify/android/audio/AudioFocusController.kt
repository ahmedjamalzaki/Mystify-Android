package com.mystify.android.audio

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.media.AudioAttributes
import android.media.AudioFocusRequest
import android.media.AudioManager
import androidx.core.content.ContextCompat

/**
 * Pure policy helper mapping Android audio focus changes and headset-unplug
 * broadcast actions into deterministic playback actions.
 */
object AudioFocusPolicy {
    enum class FocusAction {
        NONE,
        PAUSE,
        DUCK_ON,
        DUCK_OFF_AND_RESUME,
    }

    fun decide(focusChange: Int): FocusAction = when (focusChange) {
        AudioManager.AUDIOFOCUS_LOSS,
        AudioManager.AUDIOFOCUS_LOSS_TRANSIENT -> FocusAction.PAUSE
        AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK -> FocusAction.DUCK_ON
        AudioManager.AUDIOFOCUS_GAIN -> FocusAction.DUCK_OFF_AND_RESUME
        else -> FocusAction.NONE
    }

    fun isBecomingNoisy(action: String?): Boolean =
        action == AudioManager.ACTION_AUDIO_BECOMING_NOISY
}

/**
 * Manages Android audio focus (API 26+) and headset/Bluetooth disconnect events
 * with hardened Android 14+ non-exported broadcast receiver registration.
 */
class AudioFocusController(
    context: Context,
    private val onPauseRequired: () -> Unit,
    private val onDuckChanged: (ducked: Boolean) -> Unit,
    private val onResumeAllowed: () -> Unit
) {
    private val appContext = context.applicationContext
    private val audioManager = appContext.getSystemService(Context.AUDIO_SERVICE) as AudioManager
    private var noisyReceiverRegistered = false

    private val focusListener = AudioManager.OnAudioFocusChangeListener { change ->
        when (AudioFocusPolicy.decide(change)) {
            AudioFocusPolicy.FocusAction.PAUSE -> onPauseRequired()
            AudioFocusPolicy.FocusAction.DUCK_ON -> onDuckChanged(true)
            AudioFocusPolicy.FocusAction.DUCK_OFF_AND_RESUME -> {
                onDuckChanged(false)
                onResumeAllowed()
            }
            AudioFocusPolicy.FocusAction.NONE -> Unit
        }
    }

    private val focusRequest: AudioFocusRequest = AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
        .setAudioAttributes(
            AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_MEDIA)
                .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                .build()
        )
        .setWillPauseWhenDucked(false)
        .setOnAudioFocusChangeListener(focusListener)
        .build()

    private val noisyReceiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context?, intent: Intent?) {
            if (AudioFocusPolicy.isBecomingNoisy(intent?.action)) {
                onPauseRequired()
            }
        }
    }

    fun requestFocus(): Boolean {
        val granted = audioManager.requestAudioFocus(focusRequest) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED
        if (granted && !noisyReceiverRegistered) {
            ContextCompat.registerReceiver(
                appContext,
                noisyReceiver,
                IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY),
                ContextCompat.RECEIVER_NOT_EXPORTED
            )
            noisyReceiverRegistered = true
        }
        return granted
    }

    fun abandonFocus() {
        if (noisyReceiverRegistered) {
            runCatching { appContext.unregisterReceiver(noisyReceiver) }
            noisyReceiverRegistered = false
        }
        audioManager.abandonAudioFocusRequest(focusRequest)
    }
}
