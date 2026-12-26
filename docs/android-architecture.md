# Mystify-Android Architecture Blueprint

This repository ports [Mystify](https://github.com/Angelydapeely56/Mystify) (`v0.6.11`) to Android as a native APK **while keeping both the `vendor/rust-glass` UI and the Rust core logic intact**.

## Core Strategy

| Layer | Upstream Crate(s) | Android Role |
| --- | --- | --- |
| Protocol & Queries | `crates/mystify-proto` | Reused unchanged (Spotify endpoints & Pathfinder GraphQL). |
| Core Logic & Streaming | `crates/mystify-core` | Reused; switch TLS to `rustls`, add Android `filesDir`/`cacheDir`, and Android Keystore session encryption. |
| Audio Engine & DSP | `crates/mystify-audio` | Reused; `cpal 0.18` Oboe/AAudio output + Android AudioFocus & BecomingNoisy bridge. |
| Playback & Queue | `crates/mystify-player` | Reused unchanged (Queue, Shuffle styles, A-B Repeat, Sessions, Listening history). |
| GPU UI Engine | `vendor/rust-glass` | Reused; add `run_android` (`GameActivity` + `winit`), surface lifecycle (`Resumed`/`Suspended`), Vulkan→GLES3 fallback, JNI clipboard & IME/WindowInsets. |
| Application UI | `crates/mystify` | Reused; remove desktop `MIN_SIZE` lock on Android and add responsive compact layout (`< 680pt`) while preserving Liquid Glass shaders, widgets, themes, and extensions (`rquickjs`). |
| Android Bridge | `crates/mystify-android` | `cdylib` (`libmystify_android.so`) exposing JNI hooks & `android_main`. |
| Android Host | `android/` | Gradle/Kotlin shell: `MainActivity` (`GameActivity` in A2/A3), Chrome Custom Tabs login, `MediaSessionService` foreground playback, SAF folder picker, `AudioManager` focus/noisy handlers. |

## Release Tracks

- **Phase 0 (Current):** Repository setup, workspace bridge skeleton, hardened Android manifest, automated security gates, and GitHub Actions CI baseline.
- **Alpha (`v0.1.0-alpha`) — Working APK:**
  - **A1:** Android cross-compile of `mystify-core`/`mystify-audio`/`mystify-player` (`rustls`, Keystore, storage paths, Oboe audio).
  - **A2:** `vendor/rust-glass` on Android (`GameActivity`, lifecycle, Vulkan/GLES3 fallback, clipboard, IME, insets).
  - **A3:** Full `crates/mystify` UI inside APK with compact mobile layout, Chrome Custom Tabs Device Auth, and `MediaSessionService` foreground playback.
- **Beta (`v0.2.0-beta`) — Full Feature & Option Verification:**
  - **B1:** Audio quality (up to FLAC 24-bit), 6/12-band EQ + spectrum, Smart Crossfade, loudness normalization, shuffle modes, Undo, sessions.
  - **B2:** Synced lyrics + romanization, offline downloads (Airplane Mode), SAF local files, Quick Discover, listening stats, Friend Activity, DJ, H.264 Canvas.
  - **B3:** Spotify Connect (`SMARTPHONE`), Liquid Glass & flat themes + custom CSS, QuickJS (`rquickjs`) extensions & sandbox tests, all 12+ languages.
- **Stable (`v1.0.0`) — Production Release:**
  - **S1:** Performance, VRAM/RAM (`onTrimMemory`), idle battery, stress & network-flap testing.
  - **S2:** Final security certification (`cargo-audit`, `cargo-deny`, Android Lint, R8/ProGuard, log redaction check).
  - **S3:** Release signing via GitHub Secrets, `arm64-v8a` (+ optional `universal`) APK, `SHA256SUMS.txt`, and GitHub Release publication.

## Mandatory Quality Gates per Stage

1. Functional tests (`cargo test`, Android unit tests, emulator smoke tests).
2. Performance audit (build/decode timings, `FrameTimes`, FPS, RAM/VRAM, APK size, audio stability).
3. Security audit (Manifest hardening, TLS, Keystore, secret scan, `cargo-audit`, QuickJS sandbox).
4. Progress log update in `PROGRESS.md` (what was done, exact results, stopping point, next step).
5. Full sync with GitHub `origin/main` and green CI.

## Licensing & Attribution

All original Mystify MIT licensing (`LICENSE`) and bundled resource notices (`crates/mystify-core/src/playplay/data/NOTICE.md`, `crates/mystify-core/src/readings/data/NOTICE.md`) are preserved unmodified. PlayPlay resources are **CC BY-NC-SA 4.0 (non-commercial)**.
