//! Android JNI bridge connecting `com.mystify.android.NativeBridge`,
//! `KeystoreBridge`, `AndroidPlatformBridge`, and `MediaServiceBridge`
//! to `mystify`, `mystify-core`, and `rust-glass`.

use jni::objects::{GlobalRef, JByteArray, JClass, JFloatArray, JObject, JString, JValue};
use jni::sys::{jboolean, jfloat, jint, jlong, jstring, JNI_FALSE, JNI_TRUE};
use jni::{JNIEnv, JavaVM};
use mystify::android_media::{self, AndroidMediaCommand, AndroidMediaHooks, MediaSnapshot};
use mystify::android_saf::{self, AndroidSafHooks};
use mystify_core::login::keystore::{self, KeystoreProvider};
use mystify_core::playplay::PlayPlayEngine;
use rust_glass::android_hooks::{self, AndroidPlatformHooks};
use std::ffi::CString;
use std::io;
use std::os::raw::{c_char, c_int};
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

static JVM: OnceLock<JavaVM> = OnceLock::new();
// Cache app-classloader GlobalRefs during nativeInit (Java thread) because
// native-attached threads on Android ART cannot FindClass app classes directly.
static KEYSTORE_CLASS_REF: OnceLock<GlobalRef> = OnceLock::new();
static PLATFORM_CLASS_REF: OnceLock<GlobalRef> = OnceLock::new();
static MEDIA_CLASS_REF: OnceLock<GlobalRef> = OnceLock::new();
static SAF_CLASS_REF: OnceLock<GlobalRef> = OnceLock::new();

const KEYSTORE_CLASS: &str = "com/mystify/android/security/KeystoreBridge";
const PLATFORM_CLASS: &str = "com/mystify/android/platform/AndroidPlatformBridge";
const MEDIA_CLASS: &str = "com/mystify/android/media/MediaServiceBridge";
const SAF_CLASS: &str = "com/mystify/android/platform/SafBridge";
const ANDROID_LOG_INFO: c_int = 4;

extern "C" {
    fn __android_log_write(prio: c_int, tag: *const c_char, text: *const c_char) -> c_int;
}

/// Writes structured non-secret diagnostic telemetry to Android `logcat`.
pub(crate) fn android_log_info(tag: &str, msg: &str) {
    let Ok(tag) = CString::new(tag) else { return };
    let Ok(msg) = CString::new(msg) else { return };
    unsafe {
        __android_log_write(ANDROID_LOG_INFO, tag.as_ptr(), msg.as_ptr());
    }
}

fn clear_java_exception(env: &mut JNIEnv<'_>) {
    if env.exception_check().unwrap_or(false) {
        let _ = env.exception_clear();
    }
}

struct JniKeystoreProvider;

impl JniKeystoreProvider {
    fn call_byte_op(method: &str, input: &[u8]) -> io::Result<Vec<u8>> {
        let vm = JVM
            .get()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "JavaVM not initialized"))?;
        let cls_ref = KEYSTORE_CLASS_REF
            .get()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "KeystoreBridge class not cached"))?;
        let mut env = vm
            .attach_current_thread()
            .map_err(|e| io::Error::other(format!("attach_current_thread: {e}")))?;

        let arg = env
            .byte_array_from_slice(input)
            .map_err(|e| io::Error::other(format!("byte_array_from_slice: {e}")))?;
        let arg_obj = JObject::from(arg);
        let cls = <&JClass>::from(cls_ref.as_obj());

        let result =
            env.call_static_method(cls, method, "([B)[B", &[JValue::Object(&arg_obj)]);
        let value = match result {
            Ok(v) => v,
            Err(e) => {
                clear_java_exception(&mut env);
                return Err(io::Error::other(format!("KeystoreBridge.{method} failed: {e}")));
            }
        };

        let out_obj = value
            .l()
            .map_err(|e| io::Error::other(format!("KeystoreBridge.{method} non-object: {e}")))?;
        if out_obj.is_null() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("KeystoreBridge.{method} returned null"),
            ));
        }
        let out_arr = JByteArray::from(out_obj);
        env.convert_byte_array(&out_arr)
            .map_err(|e| io::Error::other(format!("convert_byte_array: {e}")))
    }
}

impl KeystoreProvider for JniKeystoreProvider {
    fn encrypt(&self, plaintext: &[u8]) -> io::Result<Vec<u8>> {
        Self::call_byte_op("encrypt", plaintext)
    }

    fn decrypt(&self, ciphertext: &[u8]) -> io::Result<Vec<u8>> {
        Self::call_byte_op("decrypt", ciphertext)
    }
}

struct JniAndroidPlatformHooks;

impl AndroidPlatformHooks for JniAndroidPlatformHooks {
    fn clipboard_get(&self) -> Option<String> {
        let vm = JVM.get()?;
        let cls_ref = PLATFORM_CLASS_REF.get()?;
        let mut env = vm.attach_current_thread().ok()?;
        let cls = <&JClass>::from(cls_ref.as_obj());
        let value = env
            .call_static_method(cls, "clipboardGet", "()Ljava/lang/String;", &[])
            .map_err(|_| clear_java_exception(&mut env))
            .ok()?;
        let obj = value.l().ok()?;
        if obj.is_null() {
            return None;
        }
        let jstr = JString::from(obj);
        env.get_string(&jstr).ok().map(Into::into)
    }

    fn clipboard_set(&self, text: &str) {
        let Some(vm) = JVM.get() else { return };
        let Some(cls_ref) = PLATFORM_CLASS_REF.get() else { return };
        let Ok(mut env) = vm.attach_current_thread() else { return };
        let Ok(jstr) = env.new_string(text) else { return };
        let obj = JObject::from(jstr);
        let cls = <&JClass>::from(cls_ref.as_obj());
        if env
            .call_static_method(
                cls,
                "clipboardSet",
                "(Ljava/lang/String;)V",
                &[JValue::Object(&obj)],
            )
            .is_err()
        {
            clear_java_exception(&mut env);
        }
    }

    fn open_url(&self, url: &str) {
        if !(url.starts_with("https://") || url.starts_with("http://")) {
            return;
        }
        let Some(vm) = JVM.get() else { return };
        let Some(cls_ref) = PLATFORM_CLASS_REF.get() else { return };
        let Ok(mut env) = vm.attach_current_thread() else { return };
        let Ok(jstr) = env.new_string(url) else { return };
        let obj = JObject::from(jstr);
        let cls = <&JClass>::from(cls_ref.as_obj());
        if env
            .call_static_method(
                cls,
                "openUrl",
                "(Ljava/lang/String;)V",
                &[JValue::Object(&obj)],
            )
            .is_err()
        {
            clear_java_exception(&mut env);
        }
    }

    fn set_ime_visible(&self, visible: bool) {
        let Some(vm) = JVM.get() else { return };
        let Some(cls_ref) = PLATFORM_CLASS_REF.get() else { return };
        let Ok(mut env) = vm.attach_current_thread() else { return };
        let flag = if visible { JNI_TRUE } else { JNI_FALSE };
        let cls = <&JClass>::from(cls_ref.as_obj());
        if env
            .call_static_method(cls, "setImeVisible", "(Z)V", &[JValue::Bool(flag)])
            .is_err()
        {
            clear_java_exception(&mut env);
        }
    }

    fn safe_insets_px(&self) -> [f32; 4] {
        let Some(vm) = JVM.get() else { return [0.0; 4] };
        let Some(cls_ref) = PLATFORM_CLASS_REF.get() else { return [0.0; 4] };
        let Ok(mut env) = vm.attach_current_thread() else { return [0.0; 4] };
        let cls = <&JClass>::from(cls_ref.as_obj());
        let value = match env.call_static_method(cls, "safeInsetsPx", "()[F", &[]) {
            Ok(v) => v,
            Err(_) => {
                clear_java_exception(&mut env);
                return [0.0; 4];
            }
        };
        let Ok(obj) = value.l() else { return [0.0; 4] };
        if obj.is_null() {
            return [0.0; 4];
        }
        let arr = JFloatArray::from(obj);
        let mut buf = [0.0f32; 4];
        if env.get_float_array_region(&arr, 0, &mut buf).is_ok() {
            buf
        } else {
            [0.0; 4]
        }
    }
}

struct JniAndroidMediaHooks;

impl AndroidMediaHooks for JniAndroidMediaHooks {
    fn sync_state(&self, s: &MediaSnapshot) {
        let Some(vm) = JVM.get() else { return };
        let Some(cls_ref) = MEDIA_CLASS_REF.get() else { return };
        let Ok(mut env) = vm.attach_current_thread() else { return };
        let Ok(jtitle) = env.new_string(&s.title) else { return };
        let Ok(jartist) = env.new_string(&s.artist) else { return };
        let Ok(jalbum) = env.new_string(&s.album) else { return };
        let Ok(jart) = env.new_string(&s.art_url) else { return };
        let (otitle, oartist, oalbum, oart) = (
            JObject::from(jtitle),
            JObject::from(jartist),
            JObject::from(jalbum),
            JObject::from(jart),
        );
        let cls = <&JClass>::from(cls_ref.as_obj());
        let res = env.call_static_method(
            cls,
            "syncState",
            "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;ZJJZZ)V",
            &[
                JValue::Object(&otitle),
                JValue::Object(&oartist),
                JValue::Object(&oalbum),
                JValue::Object(&oart),
                JValue::Bool(if s.is_playing { JNI_TRUE } else { JNI_FALSE }),
                JValue::Long(s.position_ms as i64),
                JValue::Long(s.duration_ms as i64),
                JValue::Bool(if s.can_next { JNI_TRUE } else { JNI_FALSE }),
                JValue::Bool(if s.can_prev { JNI_TRUE } else { JNI_FALSE }),
            ],
        );
        if res.is_err() {
            clear_java_exception(&mut env);
        }
    }

    fn stop(&self) {
        let Some(vm) = JVM.get() else { return };
        let Some(cls_ref) = MEDIA_CLASS_REF.get() else { return };
        let Ok(mut env) = vm.attach_current_thread() else { return };
        let cls = <&JClass>::from(cls_ref.as_obj());
        if env.call_static_method(cls, "stopService", "()V", &[]).is_err() {
            clear_java_exception(&mut env);
        }
    }
}

struct JniAndroidSafHooks;

impl JniAndroidSafHooks {
    fn call_picker(method: &str) -> Option<String> {
        let vm = JVM.get()?;
        let cls_ref = SAF_CLASS_REF.get()?;
        let mut env = vm.attach_current_thread().ok()?;
        let cls = <&JClass>::from(cls_ref.as_obj());
        let value = env
            .call_static_method(cls, method, "()Ljava/lang/String;", &[])
            .map_err(|_| clear_java_exception(&mut env))
            .ok()?;
        let obj = value.l().ok()?;
        if obj.is_null() {
            return None;
        }
        let jstr = JString::from(obj);
        env.get_string(&jstr).ok().map(Into::into)
    }
}

impl AndroidSafHooks for JniAndroidSafHooks {
    fn pick_folder(&self) -> Option<String> {
        Self::call_picker("pickFolder")
    }

    fn pick_image(&self) -> Option<String> {
        Self::call_picker("pickImage")
    }

    fn pick_extension(&self) -> Option<String> {
        Self::call_picker("pickExtension")
    }

    fn pick_theme(&self) -> Option<String> {
        Self::call_picker("pickTheme")
    }
}

fn cache_class_ref(
    env: &mut JNIEnv<'_>,
    slot: &OnceLock<GlobalRef>,
    name: &str,
) -> Result<(), String> {
    if slot.get().is_none() {
        let cls = env
            .find_class(name)
            .map_err(|e| format!("find_class({name}): {e}"))?;
        let gref = env
            .new_global_ref(cls)
            .map_err(|e| format!("new_global_ref({name}): {e}"))?;
        let _ = slot.set(gref);
    }
    Ok(())
}

fn init_inner(
    env: &mut JNIEnv<'_>,
    files_dir: JString<'_>,
    cache_dir: JString<'_>,
    device_model: JString<'_>,
    system_locale: JString<'_>,
) -> Result<(), String> {
    let files: String = env
        .get_string(&files_dir)
        .map_err(|e| format!("files_dir: {e}"))?
        .into();
    let cache: String = env
        .get_string(&cache_dir)
        .map_err(|e| format!("cache_dir: {e}"))?
        .into();
    let model: String = env
        .get_string(&device_model)
        .map_err(|e| format!("device_model: {e}"))?
        .into();
    let locale: String = env
        .get_string(&system_locale)
        .map_err(|e| format!("system_locale: {e}"))?
        .into();

    // Note: android-activity initializes ndk_context automatically before android_main.
    // Re-initializing it here would cause a double-init panic.
    if JVM.get().is_none() {
        let vm = env.get_java_vm().map_err(|e| format!("get_java_vm: {e}"))?;
        let _ = JVM.set(vm);
    }
    cache_class_ref(env, &KEYSTORE_CLASS_REF, KEYSTORE_CLASS)?;
    cache_class_ref(env, &PLATFORM_CLASS_REF, PLATFORM_CLASS)?;
    cache_class_ref(env, &MEDIA_CLASS_REF, MEDIA_CLASS)?;
    cache_class_ref(env, &SAF_CLASS_REF, SAF_CLASS)?;

    mystify::set_device_name(model);
    mystify::set_system_locale(locale);
    mystify_core::user_data::set_storage_dirs(
        PathBuf::from(files).join("mystify"),
        PathBuf::from(cache).join("mystify"),
    );
    keystore::register_provider(Arc::new(JniKeystoreProvider));
    android_hooks::register_android_hooks(Arc::new(JniAndroidPlatformHooks));
    android_media::register_media_hooks(Arc::new(JniAndroidMediaHooks));
    android_saf::register_saf_hooks(Arc::new(JniAndroidSafHooks));
    Ok(())
}

pub(crate) fn run_self_test() -> String {
    let data_dir = mystify_core::user_data::data_dir();
    let cache_dir = mystify_core::user_data::cache_dir();
    let storage_ok = !data_dir.as_os_str().is_empty() && !cache_dir.as_os_str().is_empty();

    let keystore_ok = match keystore::self_test_roundtrip() {
        Ok(ok) => ok,
        Err(e) => {
            android_log_info("MystifyAndroid", &format!("KEYSTORE_SELFTEST_ERR {e}"));
            false
        }
    };
    let tls_ok = mystify_core::proxy::ProxySettings::default()
        .client_builder()
        .build()
        .is_ok();

    let playplay_ok = (|| -> Result<bool, String> {
        let response: [u8; 24] = [
            0x0a, 0x10, 0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b,
            0x0c, 0x0d, 0x0e, 0x0f, 0x12, 0x04, 0x01, 0x00, 0x00, 0x00,
        ];
        let mut engine = PlayPlayEngine::new().map_err(|e| e.0)?;
        let key = engine.derive(&response).map_err(|e| e.0)?;
        engine.init_cipher(&key).map_err(|e| e.0)?;
        let mut sample: Vec<u8> = (0..64).map(|i| (i * 3) as u8).collect();
        engine.decrypt(0, &mut sample).map_err(|e| e.0)?;
        Ok(sample[0] == 0x3b && sample[1] == 0xd3)
    })()
    .unwrap_or(false);

    let audio_host = mystify_audio::playback::audio_host_name();
    let audio_b1 = mystify_audio::diagnostics::run_b1_self_test();
    let audio_b1_ok = audio_b1.all_ok();

    let player_b1_ok = (|| -> bool {
        use mystify_core::catalog::{ArtistRef, Track};
        use mystify_core::spclient::AudioQuality;
        use mystify_player::{AbRepeat, AbRepeatAction, QueueModel};

        if AudioQuality::Lossless.rank(22) != Some(0) || AudioQuality::VeryHigh.rank(22).is_some() {
            return false;
        }
        let mk = |id: &str, artist: &str| Track {
            uri: format!("spotify:track:{id}"),
            title: id.into(),
            artists: vec![ArtistRef {
                uri: format!("spotify:artist:{artist}"),
                name: artist.into(),
            }],
            artist_names: artist.into(),
            duration_ms: 180_000,
            playable: true,
            ..Default::default()
        };
        let mut q = QueueModel::new();
        q.set_context(
            "Probe".into(),
            "spotify:playlist:probe".into(),
            vec![mk("1", "a"), mk("2", "a"), mk("3", "b"), mk("4", "b")],
            0,
        );
        q.set_shuffle(true);
        let shuffle_ok = q.shuffle && q.upcoming(10).len() == 3 && q.next_track(true).is_some();

        let mut ab = AbRepeat::default();
        let ab_ok = ab.apply(AbRepeatAction::SetStart, 1000, 10_000)
            && ab.apply(AbRepeatAction::SetEnd, 4000, 10_000)
            && ab.loop_target(4000, 10_000, true, false) == Some(1000);

        let probe_path = data_dir.join("b2_session_probe.json");
        let tmp_path = data_dir.join("b2_session_probe.json.tmp");
        let session_io_ok = (|| -> std::io::Result<bool> {
            std::fs::create_dir_all(&data_dir)?;
            let payload = br#"{"stage":"beta-b2","ok":true}"#;
            std::fs::write(&tmp_path, payload)?;
            std::fs::rename(&tmp_path, &probe_path)?;
            let read_back = std::fs::read(&probe_path)?;
            let _ = std::fs::remove_file(&probe_path);
            Ok(read_back == payload)
        })()
        .unwrap_or(false);

        shuffle_ok && ab_ok && session_io_ok
    })();

    let lyrics_ok = (|| -> bool {
        use mystify_core::lyrics::{parse_lrc, parse_lyrics};
        use serde_json::json;

        let sp = json!({
            "lyrics": {
                "syncType": "LINE_SYNCED",
                "isRtlLanguage": true,
                "lines": [
                    {
                        "startTimeMs": "1000",
                        "words": "مرحبا",
                        "syllables": [
                            {"startTimeMs": 1000, "numChars": 3},
                            {"startTimeMs": 1300, "numChars": 2}
                        ]
                    }
                ]
            }
        });
        let sp_ok = parse_lyrics(&sp).is_some_and(|l| {
            l.is_rtl && l.sync_type == "LINE_SYNCED" && l.lines.len() == 1 && l.lines[0].syllables.len() == 2
        });
        let lrc_ok = parse_lrc(true, b"[00:01.00]<00:01.00>One <00:01.50>two <00:02.00>")
            .is_some_and(|l| l.lines.len() == 1 && l.lines[0].syllables.len() == 2);
        let xml_ok = parse_lrc(
            false,
            br#"<song xmlns="http://openlyrics.info/namespace/2009/song"><lyrics><verse><lines>Hello<br/>World</lines></verse></lyrics></song>"#,
        )
        .is_some_and(|l| l.lines.len() == 2);
        let rejects_huge = parse_lrc(true, &vec![b'x'; 128 * 1024 + 1]).is_none();
        sp_ok && lrc_ok && xml_ok && rejects_huge
    })();

    let readings_start = std::time::Instant::now();
    let readings_ok = (|| -> bool {
        let jp = mystify_core::readings::read(&["春が来た".to_owned()]);
        let kr = mystify_core::readings::read(&["한국어".to_owned()]);
        let zh = mystify_core::readings::read(&["春天来了".to_owned()]);
        !jp[0].ruby.is_empty()
            && jp[0].roman.contains("haru")
            && kr[0].roman == "hangugeo"
            && zh[0].roman.contains("chūn")
    })();
    let readings_ms = readings_start.elapsed().as_millis() as u64;

    let offline_ok = (|| -> bool {
        use mystify_core::cache::AudioCache;
        use mystify_core::catalog::{PlaylistPage, Track};
        use mystify_core::downloads::{export_file_base, OfflineManifest, OfflinePlaylist};

        let manifest_path = data_dir.join("b2_downloads_probe.json");
        let audio_dir = cache_dir.join("b2_audio_probe");
        let _ = std::fs::remove_dir_all(&audio_dir);
        let cache = AudioCache::new(&audio_dir, 256);

        let track = Track {
            uri: "spotify:track:b2offline".into(),
            title: "Offline Probe".into(),
            artist_names: "Artist".into(),
            duration_ms: 120_000,
            playable: true,
            ..Default::default()
        };
        let pin_ok = cache.put_pinned(&track.uri, 22, &[7u8; 128]).is_ok()
            && cache.put("spotify:track:b2fill", 1, &[3u8; 400]).is_ok()
            && cache.is_pinned(&track.uri)
            && cache.open(&track.uri).is_some();

        let mut manifest = OfflineManifest::default();
        manifest.insert(OfflinePlaylist::from(&PlaylistPage {
            uri: "spotify:playlist:b2offline".into(),
            title: "Offline Set".into(),
            tracks: vec![track.clone()],
            total_tracks: 1,
            total_ms: 120_000,
            ..Default::default()
        }));
        let manifest_ok = manifest.save(&manifest_path).is_ok() && {
            let loaded = OfflineManifest::load(&manifest_path);
            loaded.get("spotify:playlist:b2offline").is_some()
                && loaded.library().items.len() == 1
                && loaded.library().items[0].pinned
        };

        let mut evil = track;
        evil.title = "../../etc/passwd".into();
        evil.artist_names = "..\\win".into();
        let safe_name = export_file_base(&evil);
        let safe_key = AudioCache::pin_key("spotify:track:../../etc/passwd");
        let traversal_blocked = !safe_name.contains('/')
            && !safe_name.contains('\\')
            && !safe_key.contains('/')
            && !safe_key.contains('\\')
            && !safe_key.contains("..");

        let _ = std::fs::remove_file(&manifest_path);
        let _ = std::fs::remove_dir_all(&audio_dir);
        pin_ok && manifest_ok && traversal_blocked
    })();

    let local_saf_ok = (|| -> bool {
        use mystify_core::local_files;

        let rejects_bad = android_saf::validate_android_picked_path("../evil").is_none()
            && android_saf::validate_android_picked_path("content://tree/primary").is_none()
            && android_saf::validate_android_picked_path("file:///sdcard/a.mp3").is_none()
            && android_saf::validate_android_picked_path("/data/a:ads").is_none()
            && android_saf::validate_android_picked_path("/data/a\0.mp3").is_none();
        let accepts_sandbox = android_saf::validate_android_picked_path(
            "/data/user/0/com.mystify.android/files/mystify/saf_imports/0123456789abcdef",
        )
        .is_some();

        let probe_dir = data_dir.join("b2_local_probe");
        let _ = std::fs::remove_dir_all(&probe_dir);
        let sidecar_ok = (|| -> bool {
            if std::fs::create_dir_all(&probe_dir).is_err() {
                return false;
            }
            let canon = std::fs::canonicalize(&probe_dir).unwrap_or_else(|_| probe_dir.clone());
            let audio = canon.join("probe.wav");
            let lrc = canon.join("probe.lrc");
            if std::fs::write(&audio, b"RIFF").is_err()
                || std::fs::write(&lrc, b"[00:01.00]Local SAF line").is_err()
            {
                return false;
            }
            let parsed = local_files::lyric_sidecar(&audio)
                .filter(|(timed, _)| *timed)
                .and_then(|(timed, bytes)| mystify_core::lyrics::parse_lrc(timed, &bytes))
                .is_some_and(|l| l.lines[0].words == "Local SAF line");
            let blocks_remote = local_files::embedded_cover(std::path::Path::new("file:///etc/passwd")).is_none()
                && local_files::embedded_cover(std::path::Path::new("../secret.wav")).is_none();
            parsed && blocks_remote
        })();
        let _ = std::fs::remove_dir_all(&probe_dir);
        rejects_bad && accepts_sandbox && sidecar_ok
    })();

    let discover_ok = mystify::discover_b2_self_test();

    let stats_ok = (|| -> bool {
        let key_safe = mystify::stats_account_key_safe("../../someone");
        let path = data_dir.join("b2_stats_probe.jsonl");
        let io_ok = (|| -> std::io::Result<bool> {
            std::fs::write(&path, b"{\"Start\":\"probe\"}\n")?;
            let ok = std::fs::read_to_string(&path)?.contains("probe");
            let _ = std::fs::remove_file(&path);
            Ok(ok)
        })()
        .unwrap_or(false);
        key_safe && io_ok
    })();

    let friends_ok = (|| -> bool {
        use mystify_core::friends::{normalize_image_url, parse_buddylist_json, parse_listening_activity_json};
        use serde_json::json;

        let live = json!({
            "entities": [{
                "userEntity": {
                    "uri": "spotify:user:alice",
                    "activity": {
                        "entityUri": "spotify:track:t1",
                        "contextUri": "spotify:album:a1",
                        "isPlaying": true,
                        "timestamp": "2026-12-26T15:10:00Z"
                    }
                }
            }]
        });
        let legacy = json!({
            "friends": [{
                "timestamp": 2000,
                "user": { "uri": "spotify:user:bob", "name": "Bob", "imageUrl": "spotify:image:ab12" },
                "track": { "uri": "spotify:track:t2", "name": "Song" }
            }]
        });
        parse_listening_activity_json(&live).is_ok_and(|v| v.len() == 1 && v[0].playing)
            && parse_buddylist_json(&legacy).len() == 1
            && normalize_image_url("javascript:alert(1)").is_empty()
            && normalize_image_url("http://evil.invalid/a.png").is_empty()
            && normalize_image_url("spotify:image:../evil").is_empty()
    })();

    let dj_ok = (|| -> bool {
        use mystify_core::dj;
        use serde_json::json;

        dj::is_uri(dj::URI)
            && dj::is_trusted_page_url(&json!({
                "next_page_url": "hm://lexicon-session-provider/context-resolve/v2/session/abc?page=1"
            }))
            && !dj::is_trusted_page_url(&json!({ "next_page_url": "https://evil.invalid/x" }))
            && !dj::is_trusted_page_url(&json!({
                "next_page_url": "hm://lexicon-session-provider/context-resolve/v2/session/%2e%2e/secret"
            }))
            && !dj::is_trusted_page_url(&json!({
                "next_page_url": "hm://lexicon-session-provider/context-resolve/v2/session/a@evil"
            }))
            && dj::is_valid_prompt("Chill jazz")
            && !dj::is_valid_prompt("bad\nprompt")
    })();

    let (canvas_decode_ok, canvas_ms) = mystify::canvas_b2_self_test();
    let canvas_ok = canvas_decode_ok
        && mystify_core::canvas::is_safe_canvas_url("https://canvaz.scdn.co/upload/a/loop.mp4")
        && !mystify_core::canvas::is_safe_canvas_url("http://canvaz.scdn.co/loop.mp4")
        && !mystify_core::canvas::is_safe_canvas_url("file:///etc/passwd");

    let ui_stress = mystify::stress::run_ui_stress(30);
    let backend_stress = mystify::stress::run_backend_stress();
    let quickjs_sandbox_ok = backend_stress.quickjs_watchdog_ok && backend_stress.quickjs_ssrf_ok;

    let ok = storage_ok
        && keystore_ok
        && tls_ok
        && playplay_ok
        && audio_b1_ok
        && player_b1_ok
        && lyrics_ok
        && readings_ok
        && offline_ok
        && local_saf_ok
        && discover_ok
        && stats_ok
        && friends_ok
        && dj_ok
        && canvas_ok
        && ui_stress.ok
        && backend_stress.ok;
    format!(
        r#"{{"ok":{ok},"stage":"{}","storage_ok":{storage_ok},"keystore_ok":{keystore_ok},"tls_ok":{tls_ok},"playplay_ok":{playplay_ok},"audio_host":"{audio_host}","audio_b1_ok":{audio_b1_ok},"flac24_ok":{},"ogg_ok":{},"eq12_ok":{},"spectrum_ok":{},"crossfade_ok":{},"loudness_ok":{},"fuzz_ok":{},"player_b1_ok":{player_b1_ok},"dsp_10ms_us":{},"lyrics_ok":{lyrics_ok},"readings_ok":{readings_ok},"readings_ms":{readings_ms},"offline_ok":{offline_ok},"local_saf_ok":{local_saf_ok},"discover_ok":{discover_ok},"stats_ok":{stats_ok},"friends_ok":{friends_ok},"dj_ok":{dj_ok},"canvas_ok":{canvas_ok},"canvas_ms":{canvas_ms},"connect_ok":{},"themes_css_ok":{},"quickjs_ok":{},"quickjs_sandbox_ok":{quickjs_sandbox_ok},"i18n_13_ok":{},"security_b3_ok":{},"ui_stress_ok":{},"ui_stress_p95_us":{},"backend_stress_ms":{}}}"#,
        crate::ANDROID_STAGE,
        audio_b1.flac24_ok,
        audio_b1.ogg_ok,
        audio_b1.eq_12band_ok,
        audio_b1.spectrum_ok,
        audio_b1.crossfade_ok,
        audio_b1.loudness_ok,
        audio_b1.fuzz_ok,
        audio_b1.dsp_10ms_callback_us,
        backend_stress.connect_ok,
        backend_stress.themes_css_ok,
        backend_stress.quickjs_ok,
        backend_stress.i18n_13_ok,
        backend_stress.security_b3_ok,
        ui_stress.ok,
        ui_stress.p95_us,
        backend_stress.total_ms,
    )
}

#[no_mangle]
pub extern "system" fn Java_com_mystify_android_NativeBridge_nativeInit(
    mut env: JNIEnv<'_>,
    _class: JClass<'_>,
    _app_context: JObject<'_>,
    files_dir: JString<'_>,
    cache_dir: JString<'_>,
    device_model: JString<'_>,
    system_locale: JString<'_>,
) -> jboolean {
    match init_inner(&mut env, files_dir, cache_dir, device_model, system_locale) {
        Ok(()) => JNI_TRUE,
        Err(_) => {
            clear_java_exception(&mut env);
            JNI_FALSE
        }
    }
}

#[no_mangle]
pub extern "system" fn Java_com_mystify_android_NativeBridge_nativeUpdateSafeInsets(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    top: jfloat,
    right: jfloat,
    bottom: jfloat,
    left: jfloat,
) {
    android_hooks::set_cached_safe_insets_px([top, right, bottom, left]);
}

#[no_mangle]
pub extern "system" fn Java_com_mystify_android_NativeBridge_nativeBridgeSummary(
    env: JNIEnv<'_>,
    _class: JClass<'_>,
) -> jstring {
    env.new_string(crate::bridge_summary())
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_mystify_android_NativeBridge_nativeSelfTest(
    env: JNIEnv<'_>,
    _class: JClass<'_>,
) -> jstring {
    env.new_string(run_self_test())
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub extern "system" fn Java_com_mystify_android_NativeBridge_nativeMediaCommand(
    _env: JNIEnv<'_>,
    _class: JClass<'_>,
    opcode: jint,
    arg: jlong,
) -> jboolean {
    let Some(cmd) = AndroidMediaCommand::from_opcode(opcode, arg) else {
        return JNI_FALSE;
    };
    if android_media::dispatch_command(cmd) {
        JNI_TRUE
    } else {
        JNI_FALSE
    }
}
