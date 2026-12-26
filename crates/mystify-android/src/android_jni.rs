//! Android JNI bridge connecting `com.mystify.android.NativeBridge` and
//! `com.mystify.android.security.KeystoreBridge` to the Rust core crates.

use jni::objects::{JByteArray, JClass, JObject, JString, JValue};
use jni::sys::{jboolean, jstring, JNI_FALSE, JNI_TRUE};
use jni::{JNIEnv, JavaVM};
use mystify_core::login::keystore::{self, KeystoreProvider};
use mystify_core::playplay::PlayPlayEngine;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, OnceLock};

static INIT_ONCE: OnceLock<()> = OnceLock::new();
static JVM: OnceLock<JavaVM> = OnceLock::new();

const KEYSTORE_CLASS: &str = "com/mystify/android/security/KeystoreBridge";

struct JniKeystoreProvider;

impl JniKeystoreProvider {
    fn call_byte_op(method: &str, input: &[u8]) -> io::Result<Vec<u8>> {
        let vm = JVM
            .get()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotConnected, "JavaVM not initialized"))?;
        let mut env = vm
            .attach_current_thread()
            .map_err(|e| io::Error::other(format!("attach_current_thread: {e}")))?;

        let arg = env
            .byte_array_from_slice(input)
            .map_err(|e| io::Error::other(format!("byte_array_from_slice: {e}")))?;
        let arg_obj = JObject::from(arg);

        let result = env.call_static_method(KEYSTORE_CLASS, method, "([B)[B", &[JValue::Object(&arg_obj)]);
        let value = match result {
            Ok(v) => v,
            Err(e) => {
                if env.exception_check().unwrap_or(false) {
                    let _ = env.exception_clear();
                }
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

fn init_inner(
    env: &mut JNIEnv<'_>,
    app_context: JObject<'_>,
    files_dir: JString<'_>,
    cache_dir: JString<'_>,
) -> Result<(), String> {
    let files: String = env
        .get_string(&files_dir)
        .map_err(|e| format!("files_dir: {e}"))?
        .into();
    let cache: String = env
        .get_string(&cache_dir)
        .map_err(|e| format!("cache_dir: {e}"))?
        .into();

    if INIT_ONCE.get().is_none() {
        let vm = env.get_java_vm().map_err(|e| format!("get_java_vm: {e}"))?;
        let vm_ptr = vm.get_java_vm_pointer() as *mut std::ffi::c_void;
        let global_ref = env
            .new_global_ref(app_context)
            .map_err(|e| format!("new_global_ref: {e}"))?;
        let ctx_ptr = global_ref.as_obj().as_raw() as *mut std::ffi::c_void;
        std::mem::forget(global_ref);
        unsafe {
            ndk_context::initialize_android_context(vm_ptr, ctx_ptr);
        }
        let _ = JVM.set(vm);
        let _ = INIT_ONCE.set(());
    }

    mystify_core::user_data::set_storage_dirs(
        PathBuf::from(files).join("mystify"),
        PathBuf::from(cache).join("mystify"),
    );
    keystore::register_provider(Arc::new(JniKeystoreProvider));
    Ok(())
}

fn run_self_test() -> String {
    let data_dir = mystify_core::user_data::data_dir();
    let cache_dir = mystify_core::user_data::cache_dir();
    let storage_ok = !data_dir.as_os_str().is_empty() && !cache_dir.as_os_str().is_empty();

    let keystore_ok = keystore::self_test_roundtrip().unwrap_or(false);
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
    let ok = storage_ok && keystore_ok && tls_ok && playplay_ok;
    format!(
        r#"{{"ok":{ok},"stage":"{}","storage_ok":{storage_ok},"keystore_ok":{keystore_ok},"tls_ok":{tls_ok},"playplay_ok":{playplay_ok},"audio_host":"{audio_host}"}}"#,
        crate::ANDROID_STAGE
    )
}

#[no_mangle]
pub extern "system" fn Java_com_mystify_android_NativeBridge_nativeInit(
    mut env: JNIEnv<'_>,
    _class: JClass<'_>,
    app_context: JObject<'_>,
    files_dir: JString<'_>,
    cache_dir: JString<'_>,
) -> jboolean {
    match init_inner(&mut env, app_context, files_dir, cache_dir) {
        Ok(()) => JNI_TRUE,
        Err(_) => {
            if env.exception_check().unwrap_or(false) {
                let _ = env.exception_clear();
            }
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
