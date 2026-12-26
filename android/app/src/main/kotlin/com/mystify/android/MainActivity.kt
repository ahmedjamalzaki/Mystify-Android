package com.mystify.android

import android.os.Bundle
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity

/**
 * Alpha A1 host activity verifying native Rust bridge initialization,
 * Android Keystore encryption, rustls TLS, PlayPlay VM, and AAudio backend.
 * Alpha A2/A3 replaces this screen with GameActivity running rust-glass + wgpu.
 */
class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val ok = NativeBridge.initialize(applicationContext)
        val view = TextView(this).apply {
            text = buildString {
                appendLine(NativeBridge.summary())
                appendLine("init_ok=$ok")
                appendLine(NativeBridge.selfTest())
            }
            setPadding(48, 96, 48, 48)
        }
        setContentView(view)
    }
}
