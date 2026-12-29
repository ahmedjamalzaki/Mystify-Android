package com.mystify.android

import android.os.Bundle
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import com.google.androidgamesdk.GameActivity
import com.mystify.android.media.MediaServiceBridge
import com.mystify.android.platform.AndroidPlatformBridge
import com.mystify.android.platform.SafBridge

/**
 * Beta B2 GameActivity launching the full `crates/mystify` application
 * natively on Vulkan/GLES3 via `libmystify_android.so` (`android_main`),
 * with scoped Android SAF document/tree picking.
 */
class MainActivity : GameActivity() {
    private val safLauncher = registerForActivityResult(
        ActivityResultContracts.StartActivityForResult()
    ) { result ->
        SafBridge.onActivityResult(result.resultCode, result.data)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        // Initialize storage dirs, Keystore JNI provider, platform hooks, SAF bridge,
        // media service bridge, and Connect smartphone model before GameActivity spawns android_main.
        NativeBridge.initialize(applicationContext)
        AndroidPlatformBridge.attach(this)
        SafBridge.attach(this) { intent ->
            safLauncher.launch(intent)
            true
        }
        MediaServiceBridge.attach(applicationContext)
        super.onCreate(savedInstanceState)

        WindowCompat.setDecorFitsSystemWindows(window, false)
        ViewCompat.setOnApplyWindowInsetsListener(window.decorView) { view, insets ->
            val mask = WindowInsetsCompat.Type.systemBars() or
                WindowInsetsCompat.Type.displayCutout() or
                WindowInsetsCompat.Type.ime()
            val bars = insets.getInsets(mask)
            AndroidPlatformBridge.updateSafeInsets(bars.top, bars.right, bars.bottom, bars.left)
            NativeBridge.updateSafeInsets(bars.top, bars.right, bars.bottom, bars.left)
            ViewCompat.onApplyWindowInsets(view, insets)
        }
    }

    override fun onDestroy() {
        SafBridge.detach(this)
        AndroidPlatformBridge.detach(this)
        super.onDestroy()
    }
}
