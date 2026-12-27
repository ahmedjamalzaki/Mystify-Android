package com.mystify.android.audio

import android.media.AudioManager
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class AudioFocusControllerTest {
    @Test
    fun mapsAllFocusTransitionsDeterministically() {
        assertEquals(
            AudioFocusPolicy.FocusAction.PAUSE,
            AudioFocusPolicy.decide(AudioManager.AUDIOFOCUS_LOSS)
        )
        assertEquals(
            AudioFocusPolicy.FocusAction.PAUSE,
            AudioFocusPolicy.decide(AudioManager.AUDIOFOCUS_LOSS_TRANSIENT)
        )
        assertEquals(
            AudioFocusPolicy.FocusAction.DUCK_ON,
            AudioFocusPolicy.decide(AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK)
        )
        assertEquals(
            AudioFocusPolicy.FocusAction.DUCK_OFF_AND_RESUME,
            AudioFocusPolicy.decide(AudioManager.AUDIOFOCUS_GAIN)
        )
        assertEquals(
            AudioFocusPolicy.FocusAction.NONE,
            AudioFocusPolicy.decide(9999)
        )
    }

    @Test
    fun detectsOnlyBecomingNoisyBroadcastAction() {
        assertTrue(AudioFocusPolicy.isBecomingNoisy(AudioManager.ACTION_AUDIO_BECOMING_NOISY))
        assertFalse(AudioFocusPolicy.isBecomingNoisy("android.intent.action.OTHER"))
        assertFalse(AudioFocusPolicy.isBecomingNoisy(null))
        assertFalse(AudioFocusPolicy.isBecomingNoisy(""))
    }
}
