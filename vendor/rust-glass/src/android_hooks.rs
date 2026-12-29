//! Platform hooks supplied by the Android host (clipboard, external URLs,
//! soft keyboard IME visibility, and safe-area window insets).

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::Arc;
#[cfg(not(test))]
use std::sync::RwLock;

static HAS_CACHED_INSETS: AtomicBool = AtomicBool::new(false);
static CACHED_INSETS: [AtomicU32; 4] = [
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
    AtomicU32::new(0),
];

/// Pushes safe-area insets `[top, right, bottom, left]` in physical pixels from
/// Kotlin `OnApplyWindowInsetsListener`, avoiding per-frame JNI calls.
pub fn set_cached_safe_insets_px(insets: [f32; 4]) {
    for (slot, val) in CACHED_INSETS.iter().zip(insets) {
        let clamped = if val.is_finite() { val.max(0.0) } else { 0.0 };
        slot.store(clamped.to_bits(), Ordering::Relaxed);
    }
    HAS_CACHED_INSETS.store(true, Ordering::Release);
}

/// Returns cached safe-area insets pushed by Android, falling back to JNI once if unset.
#[allow(dead_code)]
pub(crate) fn cached_safe_insets_px() -> [f32; 4] {
    if HAS_CACHED_INSETS.load(Ordering::Acquire) {
        [
            f32::from_bits(CACHED_INSETS[0].load(Ordering::Relaxed)),
            f32::from_bits(CACHED_INSETS[1].load(Ordering::Relaxed)),
            f32::from_bits(CACHED_INSETS[2].load(Ordering::Relaxed)),
            f32::from_bits(CACHED_INSETS[3].load(Ordering::Relaxed)),
        ]
    } else {
        safe_insets_px()
    }
}

/// Callbacks provided by the Android host activity via JNI.
pub trait AndroidPlatformHooks: Send + Sync {
    /// Returns the current text on the Android clipboard, if any.
    fn clipboard_get(&self) -> Option<String>;
    /// Replaces the text on the Android clipboard.
    fn clipboard_set(&self, text: &str);
    /// Opens a validated `https://` or `http://` URL (e.g. Chrome Custom Tabs).
    fn open_url(&self, url: &str);
    /// Shows or hides the Android soft keyboard (IME).
    fn set_ime_visible(&self, visible: bool);
    /// Safe-area insets `[top, right, bottom, left]` in physical pixels.
    fn safe_insets_px(&self) -> [f32; 4];
}

#[cfg(not(test))]
static HOOKS: RwLock<Option<Arc<dyn AndroidPlatformHooks>>> = RwLock::new(None);

/// Registers the Android platform hooks implementation used by `rust-glass`.
#[cfg(not(test))]
pub fn register_android_hooks(hooks: Arc<dyn AndroidPlatformHooks>) {
    *HOOKS.write().unwrap_or_else(|e| e.into_inner()) = Some(hooks);
}

#[cfg(not(test))]
fn get_hooks() -> Option<Arc<dyn AndroidPlatformHooks>> {
    HOOKS.read().unwrap_or_else(|e| e.into_inner()).clone()
}

#[cfg(test)]
thread_local! {
    static TEST_HOOKS: std::cell::RefCell<Option<Arc<dyn AndroidPlatformHooks>>> =
        const { std::cell::RefCell::new(None) };
}

/// Registers the Android platform hooks implementation used by `rust-glass`.
#[cfg(test)]
pub fn register_android_hooks(hooks: Arc<dyn AndroidPlatformHooks>) {
    TEST_HOOKS.with(|slot| *slot.borrow_mut() = Some(hooks));
}

#[cfg(test)]
fn get_hooks() -> Option<Arc<dyn AndroidPlatformHooks>> {
    TEST_HOOKS.with(|slot| slot.borrow().clone())
}

#[allow(dead_code)]
pub(crate) fn clipboard_get() -> Option<String> {
    get_hooks().and_then(|h| h.clipboard_get())
}

#[allow(dead_code)]
pub(crate) fn clipboard_set(text: &str) {
    if let Some(h) = get_hooks() {
        h.clipboard_set(text);
    }
}

#[allow(dead_code)]
pub(crate) fn open_url(url: &str) {
    if let Some(h) = get_hooks() {
        h.open_url(url);
    }
}

#[allow(dead_code)]
pub(crate) fn set_ime_visible(visible: bool) {
    if let Some(h) = get_hooks() {
        h.set_ime_visible(visible);
    }
}

#[allow(dead_code)]
pub(crate) fn safe_insets_px() -> [f32; 4] {
    get_hooks().map_or([0.0; 4], |h| h.safe_insets_px())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct MockHooks {
        clip: Mutex<Option<String>>,
        urls: Mutex<Vec<String>>,
        ime: Mutex<Vec<bool>>,
        insets: [f32; 4],
    }

    impl AndroidPlatformHooks for MockHooks {
        fn clipboard_get(&self) -> Option<String> {
            self.clip.lock().unwrap().clone()
        }
        fn clipboard_set(&self, text: &str) {
            *self.clip.lock().unwrap() = Some(text.to_owned());
        }
        fn open_url(&self, url: &str) {
            self.urls.lock().unwrap().push(url.to_owned());
        }
        fn set_ime_visible(&self, visible: bool) {
            self.ime.lock().unwrap().push(visible);
        }
        fn safe_insets_px(&self) -> [f32; 4] {
            self.insets
        }
    }

    #[test]
    fn hooks_roundtrip_clipboard_url_ime_and_insets() {
        let mock = Arc::new(MockHooks {
            insets: [84.0, 0.0, 48.0, 0.0],
            ..Default::default()
        });
        register_android_hooks(mock.clone());

        clipboard_set("mystify-test");
        assert_eq!(clipboard_get().as_deref(), Some("mystify-test"));

        open_url("https://accounts.spotify.com/pair");
        assert_eq!(*mock.urls.lock().unwrap(), ["https://accounts.spotify.com/pair"]);

        set_ime_visible(true);
        set_ime_visible(false);
        assert_eq!(*mock.ime.lock().unwrap(), [true, false]);

        assert_eq!(safe_insets_px(), [84.0, 0.0, 48.0, 0.0]);

        set_cached_safe_insets_px([100.0, 0.0, 64.0, f32::NAN]);
        assert_eq!(cached_safe_insets_px(), [100.0, 0.0, 64.0, 0.0]);
    }
}
