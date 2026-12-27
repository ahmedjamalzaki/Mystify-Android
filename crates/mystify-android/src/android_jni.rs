//! Android JNI bridge connecting `com.mystify.android.NativeBridge`,
//! `KeystoreBridge`, `AndroidPlatformBridge`, and `MediaServiceBridge`
//! to `mystify`, `mystify-core`, and `rust-glass`.

use jni::objects::{GlobalRef, JByteArray, JClass, JFloatArray, JObject, JString, JValue};
use jni::sys::{jboolean, jint, jlong, jstring, JNI_FALSE, JNI_TRUE};
use jni::{JNIEnv, JavaVM};
use mystify::android_media::{self, AndroidMediaCommand, AndroidMediaHooks, MediaSnapshot};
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

const KEYSTORE_CLASS: &str = "com/mystify/android/security/KeystoreBridge";
const PLATFORM_CLASS: &str = "com/mystify/android/platform/AndroidPlatformBridge";
const MEDIA_CLASS: &str = "com/mystify/android/media/MediaServiceBridge";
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

    // Note: android-activity initializes ndk_context automatically before android_main.
    // Re-initializing it here would cause a double-init panic.
    if JVM.get().is_none() {
        let vm = env.get_java_vm().map_err(|e| format!("get_java_vm: {e}"))?;
        let _ = JVM.set(vm);
    }
    cache_class_ref(env, &KEYSTORE_CLASS_REF, KEYSTORE_CLASS)?;
    cache_class_ref(env, &PLATFORM_CLASS_REF, PLATFORM_CLASS)?;
    cache_class_ref(env, &MEDIA_CLASS_REF, MEDIA_CLASS)?;

    mystify::set_device_name(model);
    mystify_core::user_data::set_storage_dirs(
        PathBuf::from(files).join("mystify"),
        PathBuf::from(cache).join("mystify"),
    );
    keystore::register_provider(Arc::new(JniKeystoreProvider));
    android_hooks::register_android_hooks(Arc::new(JniAndroidPlatformHooks));
    android_media::register_media_hooks(Arc::new(JniAndroidMediaHooks));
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
        use mystify_player::{AbRepeat, AbRepeatAction, QueueModel, ShuffleMode};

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
        q.set_shuffle_mode(ShuffleMode::Balanced);
        q.set_context(
            "Probe".into(),
            "spotify:playlist:probe".into(),
            vec![mk("1", "a"), mk("2", "a"), mk("3", "b"), mk("4", "b")],
            0,
        );
        q.set_shuffle(true);
        let shuffle_ok = q.shuffle_order.len() == 4;

        let mut ab = AbRepeat::default();
        let ab_ok = ab.apply(AbRepeatAction::SetStart, 1000, 10_000)
            && ab.apply(AbRepeatAction::SetEnd, 4000, 10_000)
            && ab.loop_target(4000, 10_000, true, false) == Some(1000);

        let probe_path = data_dir.join("b1_session_probe.json");
        let tmp_path = data_dir.join("b1_session_probe.json.tmp");
        let session_io_ok = (|| -> std::io::Result<bool> {
            std::fs::create_dir_all(&data_dir)?;
            let payload = br#"{"stage":"beta-b1","ok":true}"#;
            std::fs::write(&tmp_path, payload)?;
            std::fs::rename(&tmp_path, &probe_path)?;
            let read_back = std::fs::read(&probe_path)?;
            let _ = std::fs::remove_file(&probe_path);
            Ok(read_back == payload)
        })()
        .unwrap_or(false);

        shuffle_ok && ab_ok && session_io_ok
    })();

    let ok = storage_ok && keystore_ok && tls_ok && playplay_ok && audio_b1_ok && player_b1_ok;
    format!(
        r#"{{"ok":{ok},"stage":"{}","storage_ok":{storage_ok},"keystore_ok":{keystore_ok},"tls_ok":{tls_ok},"playplay_ok":{playplay_ok},"audio_host":"{audio_host}","audio_b1_ok":{audio_b1_ok},"flac24_ok":{},"ogg_ok":{},"eq12_ok":{},"spectrum_ok":{},"crossfade_ok":{},"loudness_ok":{},"fuzz_ok":{},"player_b1_ok":{player_b1_ok},"dsp_10ms_us":{}}}"#,
        crate::ANDROID_STAGE,
        audio_b1.flac24_ok,
        audio_b1.ogg_ok,
        audio_b1.eq_12band_ok,
        audio_b1.spectrum_ok,
        audio_b1.crossfade_ok,
        audio_b1.loudness_ok,
        audio_b1.fuzz_ok,
        audio_b1.dsp_10ms_callback_us,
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
) -> jboolean {
    match init_inner(&mut env, files_dir, cache_dir, device_model) {
        Ok(()) => JNI_TRUE,
        Err(_) => {
            clear_java_exception(&mut env);
            JNI_FALSE
        }
    }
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
