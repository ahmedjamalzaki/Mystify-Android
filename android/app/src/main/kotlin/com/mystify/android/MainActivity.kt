package com.mystify.android

import android.os.Bundle
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import com.google.androidgamesdk.GameActivity
import com.mystify.android.platform.AndroidPlatformBridge

/**
 * Alpha A2 GameActivity hosting `rust-glass` natively on Vulkan/GLES3 via
 * `libmystify_android.so` (`android_main`).
 */
class MainActivity : GameActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        // Initialize storage dirs, Keystore JNI provider, and rust-glass platform hooks
        // before GameActivity spawns the native android_main thread.
        NativeBridge.initialize(applicationContext)
        AndroidPlatformBridge.attach(this)
        super.onCreate(savedInstanceState)

        WindowCompat.setDecorFitsSystemWindows(window, false)
        ViewCompat.setOnApplyWindowInsetsListener(window.decorView) { view, insets ->
            val mask = WindowInsetsCompat.Type.systemBars() or
                WindowInsetsCompat.Type.displayCutout() or
                WindowInsetsCompat.Type.ime()
            val bars = insets.getInsets(mask)
            AndroidPlatformBridge.updateSafeInsets(bars.top, bars.right, bars.bottom, bars.left)
            ViewCompat.onApplyWindowInsets(view, insets)
        }
    }

    override fun onDestroy() {
        AndroidPlatformBridge.detach(this)
        super.onDestroy()
    }
}
