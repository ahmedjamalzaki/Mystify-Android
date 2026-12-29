# سجل تقدم مشروع Mystify-Android (Progress Tracker)

> هذا الملف يُحدَّث إلزامياً بعد إتمام كل مرحلة ويُزامَن فوراً مع مستودع GitHub (`origin/main`).
> الهدف: نقل واجهة **`vendor/rust-glass`** ومنطق **`mystify-core` / `mystify-audio` / `mystify-player`** كما هما إلى تطبيق **Android APK** مثالي عبر ثلاث نسخ: **Alpha → Beta → Stable**.

## خريطة المراحل والحالة الحالية

| النسخة | المرحلة | الوصف | الحالة |
| --- | --- | --- | --- |
| Foundation | **Phase 0** | تأسيس مستودع GitHub، استيراد Mystify `v0.6.11`، هيكل `android/` و `mystify-android`، بوابات الأمان، وخط CI/CD | ✅ مكتمل ومُتحقق (CI Green) |
| Alpha (`v0.1.0-alpha`) | **A1** | تهيئة نواة Rust لأندرويد (`rustls`، `filesDir`/`cacheDir`، Android Keystore، صوت Oboe/AAudio) | ✅ مكتمل ومُتحقق (APK Built + CI Green) |
| Alpha (`v0.1.0-alpha`) | **A2** | تكييف محرك الواجهة `vendor/rust-glass` لأندرويد (`GameActivity`، Lifecycle، Vulkan/GLES3، IME، Clipboard، Insets) | ✅ مكتمل ومُتحقق (Emulator + CI Green) |
| Alpha (`v0.1.0-alpha`) | **A3** | دمج `crates/mystify` في APK مع تخطيط مدمج للهاتف، Chrome Custom Tabs، و `MediaSessionService` | ✅ مكتمل ومُتحقق (Full App on Emulator + `v0.1.0-alpha.1` + CI Green) |
| Beta (`v0.2.0-beta`) | **B1** | اختبار وتفعيل منظومة الصوت الكاملة (FLAC 24-bit، EQ 6/12، Crossfade، Loudness، Shuffle، Undo، Sessions) | ✅ مكتمل ومُتحقق (Full Audio/DSP + Fuzz + Emulator + CI Green) |
| Beta (`v0.2.0-beta`) | **B2** | الكلمات المتزامنة، الأوفلاين، الملفات المحلية (SAF)، الاستكشاف، التاريخ، Friends، DJ، Canvas | ✅ مكتمل ومُتحقق (Lyrics/Readings + Offline Airplane Mode + SAF + Discover/Stats/Friends/DJ/Canvas + CI Green) |
| Beta (`v0.2.0-beta`) | **B3** | Spotify Connect (`SMARTPHONE`)، الثيمات و CSS، الإضافات (`rquickjs`) وعزل Sandbox، اللغات + تحسين أداء الهواتف الاقتصادية وبار الضغط الدائم | ✅ مكتمل ومُتحقق (`v0.2.0-beta.3` Pre-Release + Stress Bar + Security Hardening + CI Green) |
| Stable (`v1.0.0`) | **S1** | تحسين الأداء، إدارة الذاكرة/VRAM (`onTrimMemory`)، البطارية، واختبارات الإجهاد | ⏳ قيد الانتظار |
| Stable (`v1.0.0`) | **S2** | التدقيق الأمني الشامل النهائي (`cargo-audit`, `cargo-deny`, Android Lint, R8/ProGuard) | ⏳ قيد الانتظار |
| Stable (`v1.0.0`) | **S3** | التوقيع عبر GitHub Secrets وإصدار `v1.0.0` APK + `SHA256SUMS.txt` على GitHub Releases | ⏳ قيد الانتظار |

---

## سجل المرحلة: Phase 0 — التأسيس والبيئة وخط CI/CD

- **Upstream Base Commit:** `ce1ed7396b9c7021b20202ba0062f27a64cdaeea` (`Angelydapeely56/Mystify` v0.6.11)
- **GitHub Repository:** https://github.com/ahmedjamalzaki/Mystify-Android (Public)
- **Tested Commit SHA:** `580dbe62736960fde1e6ff53ff0dcc0d9bca97d2`
- **CI Run URL:** https://github.com/ahmedjamalzaki/Mystify-Android/actions/runs/52005510761 (النتيجة: **Success** — المدة الإجمالية `7m 47s`)

### ما تم تنفيذه في Phase 0
1. إنشاء المستودع العام `Mystify-Android` على GitHub وربطه بالمجلد المحلي مع الإبقاء على `upstream` مرتبطاً بـ `Angelydapeely56/Mystify`.
2. استيراد كامل كود Mystify الأصلي مع الحفاظ الكامل دون تعديل على `LICENSE` وملفات `NOTICE.md` (`playplay/data/NOTICE.md` و `readings/data/NOTICE.md`).
3. إنشاء حزمة الجسر `crates/mystify-android` (`cdylib` + `rlib`) وإضافتها إلى `Cargo.toml` مع اختبارات ربط أساسية لنواة Mystify.
4. إنشاء هيكل مشروع أندرويد محصّن أمنياً في `android/` (`compileSdk 35`, `minSdk 26`, `targetSdk 35`, `arm64-v8a` & `x86_64`, `allowBackup="false"`, `usesCleartextTraffic="false"`, أقل صلاحيات ممكنة فقط).
5. تحديث `.gitignore` لمنع رفع أي مفاتيح توقيع (`*.keystore`, `*.jks`, `keystore.properties`) أو بيانات جلسة (`session.json`) أو ملفات بناء أندرويد (`*.apk`, `local.properties`).
6. إضافة سكربتات بوابة الأمان الآلية `tests/security/check_phase0.sh` و `tests/security/check_phase0.ps1`.
7. كتابة المرجع المعماري `docs/android-architecture.md`.
8. إنشاء خط أنابيب GitHub Actions في `.github/workflows/android-ci.yml` يشمل:
   - الاختبارات الوظيفية وقياس خط الأساس للأداء (`functional-and-performance`).
   - بوابة الأمان وفحص الاعتماديات `cargo-audit` وفحص الأسرار `gitleaks` (`security-audit`).
   - فحص جاهزية Android SDK / NDK / JDK على runner (`android-ndk-check`).

### نتائج الاختبارات (محلياً و CI)
- **فحص الأمان المحلي (`check_phase0.ps1`):** ✅ نجح (12/12 فحصاً)
- **الاختبارات الوظيفية على CI (`ubuntu-latest`):** ✅ نجحت بالكامل (الوظيفة: `7m 23s`):
  - `mystify-proto`, `mystify-core`, `mystify-audio`, `mystify-player`, `mystify-android`: ✅ نجح (`155s` شاملة البناء الأولي)
  - `rust-glass` (`--lib`): ✅ نجح (`81s`)
  - `mystify` (`--bin Mystify` headless): ✅ نجح (`93s`)
- **نتائج الأداء (Phase 0 Baseline — Cold Build):**
  - `PlayPlay` (`--release` build + test): `68s`
  - أحجام الأصول المدمجة: `playplay/data` = **13 MB**، `readings/data` = **1.4 MB**، `assets/fonts` = **800 KB**، بقية `assets/` = **732 KB**
- **نتائج الأمان (`Security Gate & Dependency Audit` — `11s`):** ✅ نجح بالكامل:
  - `tests/security/check_phase0.sh`: ✅ نجح
  - `gitleaks` (`8.24.2`): ✅ صفر أسرار مسربة في ملفات Phase 0
  - `cargo-audit` (فحص **519** حزمة عبر **1691** نشرة أمنية): ✅ **0 ثغرات / 0 CVEs**؛ تم تسجيل **4 تحذيرات `unmaintained` فقط** (`ttf-parser 0.25.1` + 3 حزم Linux-only: `zbus_names`, `zvariant`, `zvariant_derive` لن تُدرج في بناء أندرويد)
- **جاهزية Android Runner (`Android SDK / NDK Readiness Check` — `6s`):** ✅ جاهز:
  - `ANDROID_HOME`: `/usr/local/lib/android/sdk`
  - `ANDROID_NDK_ROOT`: `ndk/27.3.13750724` (ومتاح أيضاً `29.0.14206865` و `30.0.16248370`)
  - Platforms: `android-34`, `android-35`, `android-36` | Build-Tools: `34.0.0`, `35.0.0`, `35.0.1`, `36.0.0`
  - ملاحظة مهمة لـ Alpha A1: بيئة Runner الافتراضية تستخدم `OpenJDK 25.0.5.1`، لذا يجب تثبيت **JDK 17** عبر `actions/setup-java` عند تشغيل Gradle (`AGP 8.7.3`).

### أين توقفنا بالضبط
- اكتملت المرحلة **Phase 0** بالكامل واجتازت جميع بوابات الاختبار والأداء والأمان على GitHub Actions CI، والمستودع متزامن 100% بين الملفات المحلية و `origin/main`.
- **آخر Commit تم اختباره على CI:** `580dbe62736960fde1e6ff53ff0dcc0d9bca97d2` (ويليه commit تحديث `PROGRESS.md` هذا فقط).

### الخطوة التالية
- **Alpha — A2:** تكييف محرك الواجهة `vendor/rust-glass` للعمل على أندرويد (اكتملت أدناه ✅).

---

## سجل المرحلة: Alpha — A3 (دمج كامل `crates/mystify` وتتويج إصدار `v0.1.0-alpha.1`)

- **Release Tag:** `v0.1.0-alpha.1` (`versionCode = 4`, `versionName = "0.1.0-alpha.1"`)
- **Tested Commit SHA:** `4e9b2b619fc0f0e320d64e6ff8811a2ab28bb59d`
- **CI Run URL:** https://github.com/ahmedjamalzaki/Mystify-Android/actions/runs/52022655282 (النتيجة: **Success** — المدة الإجمالية `8m 37s` — **4/4 وظائف خضراء**)
- **APK Artifact:** `mystify-android-alpha-a3-debug-apk` (`56.5 MB` zip / `59,270,871 bytes` — `sha256:9fdef189db50b246c424143feb537e41190dbacc0b6ff892536e0228f55f2c52`)
- **Screenshots Artifact:** `mystify-android-alpha-a3-screenshots` (`189 KB` zip / `193,993 bytes` — `sha256:7d7be2237e84b2ed9022d9ea3d8bead88d1ae330163dbc430993403eb832f477`)

### ما تم تنفيذه في Alpha — A3
1. **تحويل `crates/mystify` إلى مكتبة قابلة للتشغيل على أندرويد:**
   - تحويل `main.rs` إلى `lib.rs` وإبقاء `main.rs` كـ launcher رقيق يستدعي `mystify::run_desktop()`.
   - إضافة `run_android(AndroidApp)`، و `set_android_telemetry_logger`، و `set_android_self_test`، وإزالة قيد `MIN_SIZE` المكتبي إلى `(320., 480.)` على أندرويد، وتعيين `zoom() = 1.0` و `corner_radius() = 0.`، وتخطي `set_maximized` على أندرويد.
   - إضافة تبعيات أندرويد في `crates/mystify/Cargo.toml`: `android-activity` (`game-activity`)، و `libc = "0.2"`، و `rquickjs` (`["std", "bindgen"]`).
   - إضافة `#[cfg(target_os = "android")] fn system()` لقراءة `/proc` في `debug_info.rs`، وتصحيح استعارة `target` في `updater.rs`.
2. **التخطيط الاستجابي للهاتف بنفس واجهة `vendor/rust-glass` (Liquid Glass):**
   - تعديل `chrome.rs` (تعطيل أزرار النافذة المكتبية و `OWN_FRAME`) و `mini.rs` (`can_mini_player() = false` على أندرويد) و `ui_kit.rs` (تحجيم `welcome_panel` للشاشات الضيقة) و `skin.rs` (تراص عمودي عند `width < 560pt` مع احترام `safe_insets`).
   - إضافة `mobile_layout()` في `shell.rs` وربطه من `spotify.rs` عند `width < 680pt`: بحث Liquid Glass + زر درج المكتبة + صفحة بعرض كامل + مشغل مصغر عائم + شريط تنقل سفلي من 4 تبويبات + درج مكتبة منزلق + ربط زر الرجوع في أندرويد بـ `history_back()` داخل `escape()`.
   - تحديث `connect/mod.rs` لإضافة `set_device_name()` واستخدام `DeviceType::SMARTPHONE` وعنوان `"This phone"` على أندرويد.
3. **خدمة الوسائط بالخلفية (`MystifyMediaService`) و `MediaSession`:**
   - إضافة `pub mod android_media` في `crates/mystify/src/media.rs` (`MediaSnapshot`، أوامر `0..=7`، `dispatch_command` مع idempotent play/pause و ducking، ومنع التكرار `should_sync`) مع اختبارات وحدة.
   - ربط `MEDIA_CLASS_REF` كـ `GlobalRef` في `crates/mystify-android/src/android_jni.rs`، وتمرير `Build.MODEL` إلى `mystify::set_device_name()`، وتعريض `nativeMediaCommand(opcode, arg)`، وتشغيل `mystify::run_android(app)` من `android_ui.rs`.
   - إنشاء `MystifyMediaService.kt` (`MediaSessionCompat`، `AudioFocusController`، `NotificationCompat.MediaStyle`، `PendingIntent.FLAG_IMMUTABLE`، `ServiceCompat.startForeground`) مسجلة كخدمة غير مصدّرة (`exported="false"`, `foregroundServiceType="mediaPlayback"`) و `MediaServiceBridge.kt` (`sanitizeMetadataText`) واختبارها في `MediaServiceBridgeTest.kt`.
4. **بوابات الأمان والاختبار وإصلاحات CI أثناء المرحلة:**
   - إضافة `tests/security/check_a3.{sh,ps1}` (اجتياز **34/34** محلياً وعلى CI) و `tests/android/emulator_smoke_a3.sh`، وتحديث `.github/workflows/android-ci.yml` لتثبيت `clang libclang-dev` لبناء `rquickjs-sys` عبر `bindgen`.
   - `2d2f66f` → `31ae86a`: تصحيح أسماء أيقونات `rust-glass` في `shell.rs` (`Icon::SkipForward`, `Icon::Gear`, `Icon::Library`) وتفعيل `rquickjs` `"bindgen"` على أندرويد.
   - `31ae86a` → `4e9b2b6`: إضافة `libc = "0.2"` لـ `listening.rs`، وإضافة `debug_info::system()` لأندرويد، وتصحيح حقول `song.album` و `can_next`/`can_prev` في `media.rs`، وإصلاح `target.clone()` في `updater.rs`.

### نتائج الاختبارات والأداء والأمان (Alpha — A3 / `v0.1.0-alpha.1`)
- **الاختبارات الوظيفية (`Functional Tests & Performance Baseline` — `4m 30s`):** ✅ نجحت بالكامل:
  - نواة Mystify + `rustls` + storage + Keystore + `mystify-android`: ✅ (`CORE_TESTS_SECONDS=131s`)
  - `rust-glass --lib`: ✅ (`RUST_GLASS_TESTS_SECONDS=3s`)
  - `mystify --lib` + `mystify --bin Mystify`: ✅ (`MYSTIFY_TESTS_SECONDS=34s`)
  - `PlayPlay --release`: **`28s`** | `Keystore AEAD 100 roundtrips`: **`0ms`**
  - أحجام الأصول: `playplay/data` = **`13M`** | `readings/data` = **`1.4M`** | `assets/fonts` = **`800K`** | `assets` = **`732K`**
- **التصريف العابر والـ APK (`Android Cross-Compile (.so) & Debug APK` — `6m 35s`):** ✅ نجح:
  - `NDK_BUILD_SECONDS`: **`268s`** | `GRADLE_BUILD_SECONDS`: **`56s`** (`Gradle 8.11.1`, `testDebugUnitTest assembleDebug`)
  - ELF `NEEDED` (`arm64-v8a`): `[libdl.so, libandroid.so, libaaudio.so, liblog.so, libm.so, libc.so]` (نظيف تماماً بدون `libc++_shared.so` ومع ربط `libaaudio.so` مباشرة)
  - حجم `libmystify_android.so`: **`50M`** (`arm64-v8a`) و **`50M`** (`x86_64`)
  - حجم APK المزدوج (`app-debug.apk`): **`104M`** (`108,049,421 bytes`) — سيُقلَّص لاحقاً في Stable عبر ABI splits و `strip` و R8
- **اختبار المحاكي الحقيقي (`Android Emulator Smoke & Lifecycle Test` — `1m 47s`, API 34 x86_64 SwiftShader):** ✅ نجح بالكامل:
  - **الإقلاع البارد (`am start -W`):** `TotalTime: 1759 ms` (`WaitTime: 1761 ms`)
  - **أول إطار GPU (كامل تطبيق Mystify / Vulkan):**
    `MYSTIFY_A3_FRAME frame=1 ui_ms=0.00 encode_ms=0.00 backend=SwiftShader Device (Subzero), Cpu, Vulkan, driver SwiftShader driver self_test={"ok":true,"stage":"alpha-a3","storage_ok":true,"keystore_ok":true,"tls_ok":true,"playplay_ok":true,"audio_host":"AAudio"}`
  - **توقيت الإطار الثاني (`MYSTIFY_A3_PERF`):** `frame=2 ui_ms=8.86 encode_ms=5.53`
  - **اختبار اللمس واللقطات:** النقر عند `(160, 243)` على `320x640` — `mystify_a3_launch.png` (`132,320 bytes`) ← `mystify_a3_after_tap.png` (`62,888 bytes`)
  - **دورة الحياة `Suspend` → `Resume`:** `MYSTIFY_A3_SUSPENDED` → `LaunchState: HOT` (`TotalTime: 62 ms`, `WaitTime: 65 ms`) → `MYSTIFY_A3_RESUMED_FRAME frame=62 ui_ms=37.26 encode_ms=9.73`
  - **الذاكرة (`dumpsys meminfo`, PID `2173`):** **`TOTAL PSS: 76.3 MB` (`76,329 KB`)** | `TOTAL RSS: 181.6 MB` (`181,572 KB`) | `Native Heap: 20.5 MB` (`20,464 KB`) | `SWAP: 0 KB`
  - **الاستقرار والأمان أثناء التشغيل:** **0 انهيارات، 0 ANR، 0 تسريب توكنات في `logcat`** ✅
- **نتائج الأمان (`Security Gate & Dependency Audit` — `9s`):** ✅ نجح بالكامل:
  - `check_a3.ps1` محلياً: **34/34 ✅** | `check_a3.sh` على CI: ✅
  - `cargo tree`: **`0 openssl-sys / 0 native-tls`** ✅
  - `gitleaks 8.24.2`: **0 أسرار مسرّبة** ✅
  - `cargo-audit` (519 حزمة / 1691 نشرة): **0 ثغرات / 0 CVEs** (4 تحذيرات `unmaintained` قديمة فقط: `ttf-parser 0.25.1`, `zbus_names 4.3.5`, `zvariant 5.15.1`, `zvariant_derive 5.15.1`) ✅
  - صلاحيات APK (`aapt2`): الصلاحيات الأربع الأساسية فقط + `DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION` ✅
  - ملاحظة صيانة غير معيقة للبيتا: تنبيه GitHub حول تقادم Node.js 20 في `actions/upload-artifact@v4`, `actions/download-artifact@v4`, `gradle/actions/setup-gradle@v4`، وتحذير deprecation بسيط في `extensions/engine.rs:311` (`fetch_update` ← `try_update`).

### أين توقفنا بالضبط
- اكتملت سلسلة **Alpha (`A1 + A2 + A3`)** بالكامل بنسبة **100% GREEN** وتم إصدار وسم **`v0.1.0-alpha.1`** بنجاح: تطبيق **Mystify** الكامل بواجهة `vendor/rust-glass` GPU Liquid Glass الحقيقية ونواة Rust (`rustls` + Android Keystore + PlayPlay VM + AAudio + `MystifyMediaService` + تخطيط الهاتف المدمج) يعمل على **Android 14 Emulator** بدون أي انهيارات أو ثغرات وبذاكرة `76.3 MB PSS` فقط.
- **آخر Commit تم اختباره على CI:** `4e9b2b619fc0f0e320d64e6ff8811a2ab28bb59d` (يليه commit توثيق `PROGRESS.md` ووسم `v0.1.0-alpha.1`).

### الخطوة التالية
- **Beta — B1:** اختبار وتفعيل منظومة الصوت الكاملة على أندرويد (اكتملت أدناه ✅).

---

## سجل المرحلة: Beta — B3 (تحسين أداء الهواتف الاقتصادية، بار الضغط الدائم، إغلاق الثغرات، Connect، الثيمات/CSS، QuickJS، و 13 لغة — `v0.2.0-beta.3`)

- **Release Tag:** `v0.2.0-beta.3` (`versionCode = 7`, `versionName = "0.2.0-beta.3"`)
- **GitHub Release URL:** https://github.com/ahmedjamalzaki/Mystify-Android/releases/tag/v0.2.0-beta.3
- **Tested Commit SHA:** `ac00072`
- **CI Run URL:** https://github.com/ahmedjamalzaki/Mystify-Android/actions/runs/52576927832 (النتيجة: **Success** — **4/4 وظائف خضراء**)
- **APK Artifact:** `mystify-android-beta-b3-debug-apk` (`59,401,895 bytes` zip / `107,809,537 bytes` APK — `sha256:973aa1ccb4dc46c4c691ae1366124c22f5c8aa2ada455fe6ac5cb010f4af3bfe`)
- **Screenshots Artifact:** `mystify-android-beta-b3-screenshots` (`194,352 bytes` — `sha256:7934f62cb7df41899881444d879d3fd64917ee79096d54ac7881dbf674a00c64`)

### ما تم تنفيذه في Beta — B3
1. **إصلاح جذري لأداء الهواتف الاقتصادية (مع الحفاظ الكامل على واجهة `vendor/rust-glass`):**
   - `vendor/rust-glass/src/app.rs`: تفعيل **triple buffering** على أندرويد (`desired_maximum_frame_latency = 2`)، حد رفع صورتين لكل إطار (`max_uploads = 2`) لمنع التقطيع عند تحميل الأغلفة، واستخدام بديل CPU لتفعيل `Quality::Auto` تلقائياً على بطاقات Mali/Adreno الاقتصادية التي لا تدعم `TIMESTAMP_QUERY`.
   - `vendor/rust-glass/src/android_hooks.rs` + `MainActivity.kt` + `NativeBridge.kt` + `android_jni.rs`: **صفر استدعاءات JNI لكل إطار** لقراءة `safe_insets` عبر الدفع المخزّن ذرياً `nativeUpdateSafeInsets` / `cached_safe_insets_px()`.
   - `vendor/rust-glass/src/gpu/mod.rs`: تحويل `HALF_FORMAT` على أندرويد إلى `Rgba8Unorm` (نصف استهلاك VRAM وعرض النطاق)، تحجيم خلايا `Grid`/`Damage` مع الـ DPI (خفض عمل CPU على شاشات 3× DPI حتى 9 أضعاف)، تسريع `halve()` وتحديد `mips <= 4` على أندرويد، تقليص `lod` عند `Quality::Low`، بدء `AutoQuality` على أندرويد من `Reduced`، وإضافة `bench_plan_and_damage`.
   - `crates/mystify/src/model.rs`: ضبط `Graphics::Medium` على أندرويد إلى `Quality::Auto` التكيّفي مع بقاء Liquid Glass.
   - `crates/mystify/src/session.rs`: إضافة **`SaveWorker` غير متزامن مدمج (coalescing)** لـ `Desk::save()` مع `flush` عند `shutdown()` للقضاء على تجمّد الواجهة بسبب كتابة eMMC/UFS.
   - `crates/mystify/src/shell.rs`: تخطي رسم الصفحة المخفية خلف نافذة الهاتف الكاملة (`pane >= 0.995`) وتخطي الصفحة القديمة المتلاشية عند `Quality::Low` / `reduce_motion`.
   - `crates/mystify/src/themes/files.rs` + `crates/mystify/src/lib.rs`: إطالة فترة فحص مجلد الثيمات على أندرويد إلى `3s` وإزالة polling `400ms` الخاص بـ `custom_css`.
2. **ثغرات الأمان المكتشفة والمُغلقة في Beta — B3:**
   - `crates/mystify/src/session.rs`: تحصين `remote_image_url` لحظر `http://` غير المشفّر، وuserinfo (`@`), و`\`, وحروف التحكم، و`../` داخل `spotify:image:`.
   - `crates/mystify/src/css.rs`: فرض سقف **`MAX_CSS_BYTES = 256 KB`** لمنع هجمات DoS/OOM وإيقاف `xdg-open` على أندرويد.
   - `crates/mystify/src/themes/files.rs`: تشديد `plain_name` لحظر `..` وحروف التحكم.
   - `crates/mystify/src/extensions/engine.rs` و`mod.rs`: خفض سقف ذاكرة `rquickjs` على أندرويد إلى **`32 MB`** والمكدس إلى **`4 MB`** لتجنّب قتل `lmkd`، وإضافة `sandbox_probe()`، وحظر userinfo (`@`) وتصفية الـ headers الخطيرة (`Host`/`Cookie`/`Authorization`/`Proxy-Authorization`/`Content-Length`/`Transfer-Encoding`/CRLF).
3. **مزايا Beta B3 الكاملة:**
   - **Spotify Connect (`SMARTPHONE`):** فحص `b3_connect_self_test()` (تشفير/فك تشفير Protobuf وهوية `"This phone"`).
   - **13 لغة تلقائياً من أندرويد:** تمرير `Locale.getDefault().toLanguageTag()` عبر JNI إلى `mystify::set_system_locale()` + اختبار تحميل قواميس اللغات الـ 13 بالكامل.
   - **بار الضغط الدائم (UI + Backend):** إنشاء `crates/mystify/src/stress.rs` وتفعيله في كلٍ من CI (`--release`) والفحص الحي على جهاز أندرويد (`MYSTIFY_B3_STRESS_STATS`).
4. **أتمتة الإصدار وبوابة الأمان:**
   - إضافة `tests/security/check_b3.{sh,ps1}` (اجتياز **60/60** فحصاً) و`tests/android/emulator_smoke_b3.sh` (15 سحباً/نقرة سريعة + Back + وضع الطيران).
   - تحديث `.github/workflows/android-ci.yml` لإضافة وظيفة `github-release` التلقائية للوسوم `v*` مع توليد `SHA256SUMS.txt`.

### نتائج الاختبارات وبار الضغط والأمان (Beta — B3 / `v0.2.0-beta.3`)
- **CI Run #27 (`52576927832`) — 4/4 وظائف خضراء:**
  - `Functional Tests & Performance Baseline`: ✅ (`CORE=153s`, `RUST_GLASS=4s`, `MYSTIFY=40s`)
  - `Android Cross-Compile (.so) & Debug APK`: ✅ (`NDK=155s`, `GRADLE=37s`, APK `103M` / `107,809,537 bytes`, `0 openssl-sys / 0 native-tls`)
  - `Security Gate & Dependency Audit`: ✅ (`check_b3.sh` **60/60**, `gitleaks` 0 أسرار, `0 High/Critical CVEs` — مع بقاء `zbus 5.19.0` لينكس فقط `RUSTSEC-2026-0724` `medium` + 4 تحذيرات `unmaintained` للمعالجة في S2)
  - `Android Emulator Smoke & Lifecycle Test`: ✅ (`1m 35s`)
- **بار الضغط والأداء (Host `--release`):**
  - `PlayPlay --release`: **`37s`** | `Keystore AEAD 100 roundtrips`: **`0ms`**
  - `DSP 10ms callback`: **`143 us`** (`1.43%` CPU)
  - `Offline Readings (JP/KR/CH)`: **`17,689 us`** (`17.7 ms`)
  - `H.264 Canvas decode (288×512 NV12)`: **`13 ms`**
  - **UI Stress Bar (`1080×2400 @ 3× DPI`, 6 Glass + 120 rows, 60 frames):** `avg=192 us`, **`p95=213 us`**, `max=256 us`
  - **Backend Stress Bar (`Connect + 500-rule CSS + QuickJS Watchdog + 13 Langs`):** **`254 ms`** (`quickjs_watchdog_ms=250`, `css_parse_us=469`, `i18n_13langs_us=3478`)
- **نتائج المحاكي الحقيقي (API 34 x86_64 SwiftShader):**
  - `ok:true`, `stage:"beta-b3"`, جميع أعلام B1/B2/B3 = `true` (`connect_ok`, `themes_css_ok`, `quickjs_ok`, `quickjs_sandbox_ok`, `i18n_13_ok`, `security_b3_ok`, `ui_stress_ok`)
  - **الإقلاع البارد:** `1938 ms` | **وضع الطيران (إقلاع بارد):** **`1663 ms`** (`offline_ok:true`)
  - **بار الضغط على الجهاز:** `ui_stress_p95_us=52 us` | `backend_stress_ms=254 ms` | `dsp_10ms_us=109–122 us` | `readings_ms=16–18 ms` | `canvas_ms=34–55 ms`
  - **موجة الضغط التفاعلي (15 سحباً/نقرة + Back):** `AutoQuality` تكيّف تلقائياً **`Reduced → Low`**، وحافظ على **`avg_encode_ms=3.71 ms`** (`max=14.09 ms`)؛ `avg_ui_ms=98.16 ms` (`max=506.79 ms` على معالج SwiftShader CPU — مُسجّلة كهدف تحسين إضافي لـ Stable S1)
  - **الذاكرة:** `TOTAL PSS: 86.0 MB` (`86,020 KB`) | `TOTAL RSS: 191.6 MB` | `Native Heap: 24.2 MB` | `SWAP: 0 KB`
  - **الاستقرار والأمان:** **0 انهيارات، 0 ANR، 0 تسريب توكنات في `logcat`** ✅

### الخطوة التالية
- **Stable — S1 / S2 / S3 (`v1.0.0`):** تحسين `avg_ui_ms` تحت الضغط + `onTrimMemory`/VRAM eviction، `cargo-deny` + Android Lint + R8/ProGuard + ترقية `zbus 5.19.0` (`RUSTSEC-2026-0724`)، وتوقيع Release النهائي `v1.0.0`.

---

## سجل المرحلة: Beta — B2 (الكلمات المتزامنة والرومنة، الأوفلاين، SAF، الاستكشاف، التاريخ، Friends، DJ، و H.264 Canvas)

- **Version:** `0.2.0-beta.2` (`versionCode = 6`)
- **Tested Commit SHA:** `2f6ab9d`
- **CI Run URL:** https://github.com/ahmedjamalzaki/Mystify-Android/actions/runs/52569193304 (النتيجة: **Success** — **4/4 وظائف خضراء**)
- **APK Artifact:** `mystify-android-beta-b2-debug-apk` (`59,567,463 bytes` — `sha256:a0d28e24dcf772897a54cc12c576bc2e2844ed7e4300b9bcde8cad4e73170356`)
- **Screenshots Artifact:** `mystify-android-beta-b2-screenshots` (`194,532 bytes` — `sha256:fdbe987308c872054ace9099fe6d4c3aebb4fdc77d9f6df296c82270c0ba7041`)

### ما تم تنفيذه في Beta — B2
1. **جسر Android SAF المحصّن (`SafBridge.kt` + `SafBridgeTest.kt` + `MainActivity.kt` + `native.rs::android_saf` + `android_jni.rs`):**
   - استبدال أدوات سطح المكتب (`zenity`/`kdialog`/`wl-copy`/`xclip`) بمنتقيات `ACTION_OPEN_DOCUMENT_TREE` و`ACTION_OPEN_DOCUMENT` مع صفر صلاحيات تخزين واسعة (`READ_EXTERNAL_STORAGE`/`READ_MEDIA_AUDIO`/`MANAGE_EXTERNAL_STORAGE`).
   - فرض `SafPathPolicy` (حظر `..` و`/` و`\` و`:` وcontrol chars، التحقق من `canonicalFile` داخل `filesDir/mystify/saf_imports/`، قائمة امتدادات بيضاء، وحدود حجم قصوى للملفات).
   - تخزين `SAF_CLASS_REF` كـ `GlobalRef` في `android_jni.rs` وربط `android_saf::validate_android_picked_path`.
2. **تحصين وإصلاحات وحدات B2 الأساسية:**
   - `crates/mystify/src/offline.rs`: توجيه `default_download_dir()` على أندرويد مباشرة إلى `user_data::data_dir().join("Downloads")`.
   - `crates/mystify-core/src/canvas.rs` و`crates/mystify/src/canvas_codec.rs`: إضافة `is_safe_canvas_url` (HTTPS فقط بدون userinfo/`\`/control chars) و`MAX_CANVAS_BYTES = 24 MB`، إضافة `catch_unwind` وفحص `entries(data, stts, 8)`/`entries(data, ctts, 8)` وحدود أبعاد الفيديو، وفحص فك تشفير H.264 فعلي على الجهاز باستخدام `canvas_tiny.mp4` (`4.3 KB`).
   - `crates/mystify-core/src/dj.rs`: تشديد `page_url()` لحظر `%2e` و`\` و`@` وحروف التحكم وإتاحة `is_trusted_page_url` و`is_valid_prompt`.
   - `crates/mystify-core/src/friends.rs`: إتاحة `normalize_image_url` وتحصينها ضد `http://`/`javascript:`/`../`.
   - `crates/mystify-core/src/downloads.rs` و`cache.rs`: اختبارات منع path traversal في أسماء الملفات المصدّرة ومفاتيح الكاش.
   - `crates/mystify/src/discover.rs`: تحسين عرض أزرار Quick Discover للشاشات الضيقة (`< 360pt`).
   - `crates/mystify-core/src/readings/mod.rs`: فصل اختبار القراءة اليابانية/الكورية/الصينية وإضافة معيار `perf_readings_offline_under_budget`.
3. **بوابات الأمان واختبار المحاكي الحقيقي (`check_b2.{sh,ps1}` + `emulator_smoke_b2.sh`):**
   - اجتياز **51/51** فحص أمان محلياً وعلى CI (`check_b2.{ps1,sh}`).
   - اختبار الإقلاع البارد في **وضع الطيران (`airplane-mode enable`)** والتحقق من بقاء الأصول المثبتة والتطبيق يعمل بدون أي انهيار.

### نتائج الاختبارات والأداء والأمان (Beta — B2 / `v0.2.0-beta.2`)
- **CI Run #24 (`52569193304`) — 4/4 وظائف خضراء:**
  - `Functional Tests & Performance Baseline`: ✅ (`10m 47s`)
  - `Android Cross-Compile (.so) & Debug APK`: ✅ (`4m 37s`)
  - `Security Gate & Dependency Audit`: ✅ (`10s`)
  - `Android Emulator Smoke & Lifecycle Test`: ✅ (`1m 19s`)
- **نتائج المحاكي الحقيقي (API 34 x86_64 SwiftShader — Run #23/#24):**
  - `ok:true`, `stage:"beta-b2"`, `storage_ok:true`, `keystore_ok:true`, `tls_ok:true`, `playplay_ok:true`, `audio_host:"AAudio"`, `audio_b1_ok:true`, `player_b1_ok:true`, `lyrics_ok:true`, `readings_ok:true`, `offline_ok:true`, `local_saf_ok:true`, `discover_ok:true`, `stats_ok:true`, `friends_ok:true`, `dj_ok:true`, `canvas_ok:true`
  - **On-Device DSP 10ms:** `148 us` (من `10,000 us`)
  - **On-Device Offline Readings (JP/KR/CH):** `21 ms`
  - **On-Device H.264 Canvas Decode (288×512 NV12):** `21–63 ms`
  - **Airplane Mode Cold Launch (`enabled`):** `TotalTime: 1691 ms` (`offline_ok:true`)
  - **الذاكرة:** `TOTAL PSS: 82.9 MB` (`82,899 KB`) | `TOTAL RSS: 188.6 MB` | `Native Heap: 22.2 MB` | `SWAP: 0 KB`
  - **الاستقرار والأمان:** **0 انهيارات، 0 ANR، 0 تسريب توكنات في `logcat`** ✅

### الخطوة التالية
- **Beta — B3 (`v0.2.0-beta.3` Release):** إصلاح جذري لأداء الهواتف الاقتصادية (`rust-glass` + `app.rs` + `gpu/mod.rs` + async `SaveWorker` + تحسين الانتقالات)، إغلاق ثغرات أمان B3 (`remote_image_url`, `MAX_CSS_BYTES`, `QuickJS` limits/SSRF/header filtering, `plain_name`), تفعيل 13 لغة تلقائياً من أندرويد، التحقق من `Connect SMARTPHONE`، إضافة بار ضغط UI + Backend دائم، وإصدار **`v0.2.0-beta.3`** على GitHub Releases.

---

## سجل المرحلة: Beta — B1 (منظومة الصوت الكاملة، معالجة DSP، وأمان الملفات المشوّهة)

- **Version:** `0.2.0-beta.1` (`versionCode = 5`)
- **Tested Commit SHA:** `e50cea91b143065204ef8d5df6e767405a10b900`
- **CI Run URL:** https://github.com/ahmedjamalzaki/Mystify-Android/actions/runs/52182888777 (النتيجة: **Success** — المدة الإجمالية `6m 57s` — **4/4 وظائف خضراء**)
- **APK Artifact:** `mystify-android-beta-b1-debug-apk` (`56.8 MB` zip / `59,517,328 bytes` — `sha256:d38c02b93ee2d1a0039d9222c68f0ed1b5fae4ecf4c67af14fbbf517c49a81e0`)
- **Screenshots Artifact:** `mystify-android-beta-b1-screenshots` (`190 KB` zip / `194,852 bytes` — `sha256:ff0de208aa6600d34099a432989684f1fa64d3eb76a2a8ce1ce07bd53c2c1ea9`)

### ما تم تنفيذه في Beta — B1
1. **تحصين مفكّكات الصوت ضد الانهيار وهجمات الذاكرة:**
   - تحديث `crates/mystify-audio/src/flac.rs` بـ `catch_unwind` وحدود صارمة (`MAX_FLAC_CHANNELS = 8`, `MAX_FLAC_SAMPLE_RATE = 384_000`, `MAX_FLAC_BITS = 32`, `MAX_DECODED_SAMPLES = 64_000_000`) وفحص القيم غير المحدودة (`is_finite()`).
   - تحديث `crates/mystify-audio/src/ogg.rs` بـ `catch_unwind` وحدود صارمة (`MAX_OGG_CHANNELS = 8`, `MAX_OGG_SAMPLE_RATE = 384_000`, `MAX_OGG_SAMPLES = 64_000_000`) وفحص القيم غير المحدودة.
2. **إنشاء وحدة الفحص والمعايرة والأمان `crates/mystify-audio/src/diagnostics.rs`:**
   - مولّد FLAC 24-bit ستيريو أصلي متوافق مع RFC 9639 (`CRC-8`/`CRC-16`) وفحص فكّ الترميز عبر `decode_flac` و `StreamDecoder::audio`.
   - فحص `Ogg Vorbis` (`loud.ogg` مع ذروة فوق `1.0`)، و **EQ 12-band + 8 مؤثرات + SoftLimiter**، ومحلّل الطيف **Spectrum FFT**، و **Blender/Phrase Crossfade** بدون نقرات، ومقياس الجهارة **ITU-R BS.1770 Loudness**.
   - مجموعة اختبارات **Fuzz** ضد الملفات المشوّهة وقنابل جداول MP4 (`stsz = 0xFFFF_FFFF`) وطفرات `NaN/Inf/1e30/1e-40` داخل DSP، ومعيار أداء **DSP 10ms Callback** (`480 frames @ 48 kHz stereo`).
3. **تحصين صوت أندرويد واختبارات تكامل المشغّل:**
   - تحديث `AudioFocusController.kt` لاستخدام `ContextCompat.registerReceiver(..., ContextCompat.RECEIVER_NOT_EXPORTED)` المتوافق مع Android 14+ (`targetSdk 35`) مع استخراج `AudioFocusPolicy` وإضافة `AudioFocusControllerTest.kt`.
   - إصلاح `ducked_volume()` في `crates/mystify/src/media.rs` لحماية القيم غير المحدودة والصامتة (`<= 0.0`) بدون حد أدنى `0.05`.
   - معالجة تحذير Rust deprecation في `crates/mystify/src/extensions/engine.rs:311` (`fetch_update` ← `try_update`).
   - إضافة `crates/mystify-player/src/b1_tests.rs` لتغطية ترتيب جودة الصوت (`AudioQuality::Lossless` FLAC 24-bit)، وأنماط الخلط (`Balanced` / `Fresh` / ذاكرة كل قائمة)، والحفاظ الذكي على انتقالات الألبوم وتجاهل الحلقات الصوتية، وآلة حالة **A-B Repeat**، وحفظ/استعادة الجلسات و **Undo** والتعافي من JSON التالف.
4. **الربط مع أندرويد وبوابات الأمان وإصلاحات CI أثناء المرحلة:**
   - رفع `ANDROID_STAGE` إلى `"beta-b1"` ووسوم التتبع إلى `MYSTIFY_B1_*` ودمج فحوصات `audio_b1` + `player_b1` + كتابة جلسة ذرية مؤقتة في `android_jni::run_self_test()`.
   - إضافة `tests/security/check_b1.{sh,ps1}` (اجتياز **42/42** محلياً وعلى CI) و `tests/android/emulator_smoke_b1.sh`.
   - `c043ac3` → `42dcb17`: تحديث `blender.from`/`blender.to` إلى `copy_from_slice` (بدون أي تخصيص ذاكرة).
   - `42dcb17` → `e50cea9`: استخدام الواجهة العامة لـ `QueueModel` داخل فحص `android_jni.rs`.

### نتائج الاختبارات والأداء والأمان (Beta — B1 / `v0.2.0-beta.1`)
- **الاختبارات الوظيفية وأداء المضيف (`Functional Tests & Performance Baseline` — `5m 0s`):** ✅ نجحت بالكامل:
  - نواة Mystify + `mystify-audio` (`diagnostics.rs` + `fuzz`) + `mystify-player` (`b1_tests.rs`) + `mystify-android`: ✅ (`CORE_TESTS_SECONDS=153s`)
  - `rust-glass --lib`: ✅ (`RUST_GLASS_TESTS_SECONDS=4s`)
  - `mystify --lib` + `mystify --bin Mystify`: ✅ (`MYSTIFY_TESTS_SECONDS=42s`)
  - `PlayPlay --release`: **`38s`** | `Keystore AEAD (100 roundtrips)`: **`0ms`**
  - **معيار DSP 10ms Callback (12-band EQ + Reverb + Spectrum + Limiter + Blender):** **`dsp_10ms_callback_avg_us=143`** (**`1.43%` CPU** من ميزانية `10,000 µs`؛ وفي Run #19 سجل **`79 µs / 0.79%`**)
- **التصريف العابر والـ APK (`Android Cross-Compile (.so) & Debug APK` — `5m 6s`):** ✅ نجح:
  - `NDK_BUILD_SECONDS`: **`154s`** | `GRADLE_BUILD_SECONDS`: **`82s`** (`Gradle 8.11.1`, `testDebugUnitTest assembleDebug` شاملة `AudioFocusControllerTest`)
  - ELF `NEEDED` (`arm64-v8a`): `[libdl.so, libandroid.so, libaaudio.so, liblog.so, libm.so, libc.so]` (نظيف بدون `libc++_shared.so`)
  - حجم `libmystify_android.so`: **`50M`** (`arm64-v8a`) و **`51M`** (`x86_64`)
  - حجم APK المزدوج (`app-debug.apk`): **`104M`** (`108,582,513 bytes`)
- **اختبار المحاكي الحقيقي (`Android Emulator Smoke & Lifecycle Test` — `1m 37s`, API 34 x86_64 SwiftShader):** ✅ نجح بالكامل:
  - **الإقلاع البارد (`am start -W`):** `TotalTime: 1955 ms` (`WaitTime: 1978 ms`)
  - **أول إطار GPU + فحص الصوت الكامل على الجهاز (`MYSTIFY_B1_FRAME`):**
    `frame=1 backend=SwiftShader Device (Subzero), Cpu, Vulkan, driver SwiftShader driver self_test={"ok":true,"stage":"beta-b1","storage_ok":true,"keystore_ok":true,"tls_ok":true,"playplay_ok":true,"audio_host":"AAudio","audio_b1_ok":true,"flac24_ok":true,"ogg_ok":true,"eq12_ok":true,"spectrum_ok":true,"crossfade_ok":true,"loudness_ok":true,"fuzz_ok":true,"player_b1_ok":true,"dsp_10ms_us":118}`
  - **معيار DSP 10ms على المحاكي (`x86_64`):** **`118 us`** (من ميزانية `10,000 us` — **1.18% CPU**)
  - **توقيت الإطار الثاني (`MYSTIFY_B1_PERF`):** `frame=2 ui_ms=5.37 encode_ms=4.24`
  - **اختبار اللمس واللقطات:** النقر عند `(160, 243)` على `320x640` — `mystify_b1_launch.png` (`132,667 bytes`) ← `mystify_b1_after_tap.png` (`63,458 bytes`)
  - **دورة الحياة (`Suspend → Resume`):** `MYSTIFY_B1_SUSPENDED` → `LaunchState: HOT` (`TotalTime: 29 ms`, `WaitTime: 30 ms`) → `MYSTIFY_B1_RESUMED_FRAME frame=62 ui_ms=48.92 encode_ms=125.07`
  - **الذاكرة (`dumpsys meminfo`, PID `1909`):** **`TOTAL PSS: 77.9 MB` (`77,944 KB`)** | `TOTAL RSS: 183.2 MB` (`183,188 KB`) | `Native Heap: 20.7 MB` (`20,732 KB`) | `SWAP: 0 KB`
  - **الاستقرار والأمان أثناء التشغيل:** **0 انهيارات، 0 ANR، 0 تسريب توكنات في `logcat`** ✅
- **نتائج الأمان (`Security Gate & Dependency Audit` — `14s`):** ✅ اجتياز بوابة الأمان (**0 ثغرات High/Critical**):
  - `check_b1.ps1` محلياً: **42/42 ✅** | `check_b1.sh` على CI: ✅
  - `cargo tree`: **`0 openssl-sys / 0 native-tls`** ✅
  - `gitleaks 8.24.2`: **0 أسرار مسرّبة** ✅
  - `cargo-audit` (519 حزمة / 1695 نشرة): **0 ثغرات High/Critical** — سُجّلت **ثغرة متوسطة جديدة خاصة بلينكس فقط** (لا تدخل بناء أندرويد): `zbus 5.19.0` (`RUSTSEC-2026-0724`, تاريخ `2026-12-26`, الخطورة `5.5 medium`, الحل `>=6.9.0` — للمتابعة في S2 أو B2) + **4 تحذيرات `unmaintained` مسموحة سابقاً** (`ttf-parser 0.25.1`, `zbus_names 4.3.5`, `zvariant 5.15.1`, `zvariant_derive 5.15.1`).
  - صلاحيات APK (`aapt2`): الصلاحيات الأربع الأساسية فقط + `DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION` ✅

### أين توقفنا بالضبط
- اكتملت المرحلة **Beta — B1 (`0.2.0-beta.1`)** بالكامل بنسبة **100% GREEN** على GitHub Actions CI وعلى محاكي **Android 14**، مع تأكيد حي بأن كامل مسار الصوت (`FLAC 24-bit`, `Ogg Vorbis`, `12-band EQ + 8 effects`, `Spectrum FFT`, `Crossfade`, `Loudness BS.1770`, `Fuzz safety`, `AAudio`, `AudioFocus RECEIVER_NOT_EXPORTED`, `A-B Repeat`, `Shuffle`, `Sessions/Undo`) يعمل بأمان وبكفاءة **`118 µs`** لكل callback `10ms`.
- **آخر Commit تم اختباره على CI:** `e50cea91b143065204ef8d5df6e767405a10b900` (يليه commit توثيق `PROGRESS.md`).

### الخطوة التالية
- **Beta — B2:** اختبار وتفعيل الكلمات المتزامنة والرومنة (`lyrics` + `romanization`)، والتنزيلات الأوفلاين (مع وضع الطيران)، ومنتقي الملفات المحلية عبر **Android SAF**، والاستكشاف السريع (`Quick Discover`)، وإحصائيات الاستماع، ونشاط الأصدقاء (`Friend Activity`)، و **DJ**، و **H.264 Canvas** مع اختبارات الأداء والأمان (بما فيها حماية path traversal).

---

## سجل المرحلة: Alpha — A2 (تكييف `vendor/rust-glass` على أندرويد واختبار المحاكي)

- **Tested Commit SHA:** `4f7707b3b099c4329ec1f23b58aaf67a10cb8cba`
- **CI Run URL:** https://github.com/ahmedjamalzaki/Mystify-Android/actions/runs/52014474312 (النتيجة: **Success** — المدة الإجمالية `4m 31s` — **4/4 وظائف خضراء**)
- **APK Artifact:** `mystify-android-alpha-a2-debug-apk` (`39 MB` zip — `sha256:757523bd24b62b219a99bb6c1f1083578dd5d0db50ae07df6599800037f940f1`)
- **Screenshot Artifact:** `mystify-android-alpha-a2-screenshot` (`100 KB` PNG — `sha256:b0a13f98fe178cbdcbff15ccd69729b3380f8809ecbe98ef35d3a76ddbf1b2f7`)

### ما تم تنفيذه في Alpha — A2
1. **تكييف `vendor/rust-glass` لأندرويد:**
   - تحديث `vendor/rust-glass/Cargo.toml` لتفعيل `wgpu/gles` و `winit/android-game-activity` و `android-activity/game-activity` وعزل `accesskit_winit` و `arboard` عن أندرويد.
   - إنشاء `vendor/rust-glass/src/android_hooks.rs` (الحافظة، فتح الروابط، IME، SafeInsets) مع اختبارات وحدة معزولة.
   - تحديث `clipboard.rs` و `context.rs` (`safe_insets: [f32; 4]`) و `gpu/mod.rs` (حدود GLES الآمنة، بديل صيغة `Rgba8Unorm`، و `stats_pipe` اختياري حسب دعم `COMPUTE_SHADERS`).
   - تحديث `app.rs` بإضافة `run_android()`، وأولوية `Vulkan → GLES3 → fallback`، ودورة حياة `suspended()/resumed()` لإعادة بناء `Surface` مع الحفاظ على `Gpu` و `Renderer`، وربط `GoBack/BrowserBack → Escape`.
2. **دمج `GameActivity` و الجسور الأصلية:**
   - تحديث `crates/mystify-android` بربط `rust-glass` و `android-activity`، وإزالة التهيئة المزدوجة لـ `ndk_context`، وإضافة `JniAndroidPlatformHooks` و `__android_log_write`، وشاشة Liquid Glass الحقيقية في `android_ui.rs` مع خطوط `SpotifyMixUI-*.ttf`.
   - ترقية `android/` إلى `GameActivity` (`androidx.games:games-activity:3.0.5`) و `Theme.Mystify` (`shortEdges` cutout) و `AndroidPlatformBridge.kt` (`Chrome Custom Tabs` مع قائمة سماح صارمة `https://`/`http://`، الحافظة، IME، `WindowInsets`)، ورفع الإصدار إلى `0.1.0-alpha.2` (`versionCode = 3`).
3. **إصلاحات CI واكتشافات المحاكي أثناء المرحلة:**
   - `3929d30` → `73bfc3e`: جعل `mainHandler` في `AndroidPlatformBridge.kt` تهيئة كسولة (`by lazy`) لاجتياز اختبارات JVM على المضيف.
   - `73bfc3e` → `0073d1a`: نقل اختبار المحاكي إلى `tests/android/emulator_smoke_a2.sh` لتجاوز تقسيم أسطر `sh -c` في `android-emulator-runner` وإضافة التقاط لقطة الشاشة.
   - `0073d1a` → `9b94e76` → `4f7707b`: **إصلاح حرج كشفه المحاكي الحقيقي** — تخزين `GlobalRef` لكلاسي `KeystoreBridge` و `AndroidPlatformBridge` داخل `nativeInit` لأن خيوط ART الأصلية لا تستطيع استدعاء `FindClass` مباشرة على كلاسات التطبيق (`<&JClass>::from(cls_ref.as_obj())`).
4. **بوابات الأمان وترقية CI:** إضافة `tests/security/check_a2.{sh,ps1}`، وترقية `actions/setup-java` إلى `@v5`، وفحص `llvm-readelf -d`، وإضافة وظيفة `android-emulator-smoke` (`API 34 x86_64 SwiftShader`).

### نتائج الاختبارات والأداء والأمان (Alpha — A2)
- **الاختبارات الوظيفية (`Functional Tests & Performance Baseline` — `4m 13s`):** ✅ نجحت بالكامل:
  - نواة Mystify + `rustls` + storage + Keystore + `mystify-android`: ✅ (`120s`)
  - `rust-glass --lib` (يشمل `android_hooks`): ✅ (`4s`)
  - `mystify` (headless): ✅ (`29s`)
  - `PlayPlay --release`: **`39s`** | `Keystore AEAD 100 roundtrips`: **`0ms`**
- **التصريف العابر والـ APK (`Android Cross-Compile (.so) & Debug APK` — `2m 54s`):** ✅ نجح:
  - `NDK_BUILD_SECONDS`: **`55s`** | `GRADLE_BUILD_SECONDS`: **`68s`**
  - ELF `NEEDED` (`arm64-v8a`): `[libdl.so, libandroid.so, liblog.so, libm.so, libc.so]` (نظيف تماماً بدون `libc++_shared.so`)
  - حجم `libmystify_android.so`: **`29 MB`** (`arm64-v8a`) و **`29 MB`** (`x86_64`)
  - حجم APK المزدوج (`app-debug.apk`): **`60 MB`** (`62,837,460 bytes`)
- **اختبار المحاكي الحقيقي (`Android Emulator Smoke & Lifecycle Test` — `1m 23s`, API 34 x86_64 SwiftShader):** ✅ نجح بالكامل:
  - **الإقلاع البارد (`am start -W`):** `TotalTime: 1104 ms` (`WaitTime: 1124 ms`)
  - **أول إطار GPU (`rust-glass` / Vulkan):**
    `MYSTIFY_A2_FRAME frame=1 backend=SwiftShader Device (Subzero), Cpu, Vulkan, driver SwiftShader driver`
    `self_test={"ok":true,"stage":"alpha-a2","storage_ok":true,"keystore_ok":true,"tls_ok":true,"playplay_ok":true,"audio_host":"AAudio"}`
  - **دورة الحياة `Suspend` (`KEYCODE_HOME`):** `MYSTIFY_A2_SUSPENDED` ✅
  - **دورة الحياة `Resume`:** `MYSTIFY_A2_RESUMED_FRAME frame=6 ui_ms=101.07 encode_ms=4.93` ✅
  - **الذاكرة (`dumpsys meminfo`, PID `2116`):** **`TOTAL PSS: 67.5 MB` (`67,501 KB`)** | `TOTAL RSS: 171.6 MB` | `Native Heap: 19.5 MB`
  - **الاستقرار والأمان أثناء التشغيل:** **0 انهيارات، 0 ANR، 0 تسريب توكنات في `logcat`** ✅
- **نتائج الأمان (`Security Gate & Dependency Audit` — `10s`):** ✅ نجح بالكامل:
  - `check_a2.ps1` محلياً: **29/29 ✅** | `check_a2.sh` على CI: ✅
  - `cargo tree`: **`0 openssl-sys / 0 native-tls`** ✅
  - `gitleaks 8.24.2`: **0 أسرار مسرّبة** ✅
  - `cargo-audit` (519 حزمة / 1691 نشرة): **0 ثغرات / 0 CVEs** (4 تحذيرات `unmaintained` قديمة فقط) ✅
  - صلاحيات APK (`aapt2`): الصلاحيات الأربع الأساسية فقط + `DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION` ✅

### أين توقفنا بالضبط
- اكتملت المرحلة **Alpha — A2** بالكامل بنسبة **100% GREEN** (4/4 وظائف CI، وتأكيد حي على Android 14 Emulator بأن واجهة `rust-glass` Liquid Glass + Vulkan + Keystore + `rustls` + PlayPlay VM + AAudio + `Suspend/Resume` تعمل معاً بدون أي انهيار وبـ `67.5 MB PSS` فقط).
- **آخر Commit تم اختباره على CI:** `4f7707b3b099c4329ec1f23b58aaf67a10cb8cba` (يليه commit توثيق `PROGRESS.md`).

### الخطوة التالية
- **Alpha — A3 (تتويج إصدار `v0.1.0-alpha.1`):** دمج كامل واجهة `crates/mystify` الحقيقية داخل APK (اكتملت أعلاه ✅).

---

## سجل المرحلة: Alpha — A1 (تهيئة نواة Rust لأندرويد وبناء أول APK)

- **Tested Commit SHA:** `701d3c1bba479e303688d159d77110c7a7fffba3`
- **CI Run URL:** https://github.com/ahmedjamalzaki/Mystify-Android/actions/runs/52008764823 (النتيجة: **Success** — المدة الإجمالية `5m 40s`)
- **APK Artifact:** `mystify-android-alpha-a1-debug-apk` (`30.8 MB` zip — `sha256:1bf6ace828dea0d12059b11b16aa18b9481702fd7f3376836b22760ef2be8ecd`)

### ما تم تنفيذه في Alpha — A1
1. **TLS نقي بلغة Rust (`rustls`):** تبديل `reqwest` في `Cargo.toml` إلى `default-features = false` مع `rustls-tls`, `http2`, `charset`, `system-proxy`, `json`, `socks` (إزالة OpenSSL و `native-tls` بالكامل من شجرة أندرويد، وإزالة `libssl-dev` من CI).
2. **مسارات تخزين أندرويد (`crates/mystify-core/src/user_data.rs`):** إضافة `set_storage_dirs(data_dir, cache_dir)` و `cache_dir()` مع اختبارات معزولة آمنة للتوازي.
3. **تشفير الجلسة عبر Android Keystore:**
   - إنشاء `crates/mystify-core/src/login/keystore.rs` (AES-256-GCM عبر مزود `KeystoreProvider`، تصفير الذاكرة عبر `Zeroizing`، فشل مغلق fail-closed عند غياب المزود، و `self_test_roundtrip()` لا يلمس `session.json` الحقيقي).
   - ربط `keystore` داخل `crates/mystify-core/src/login.rs` لمعمارية `target_os = "android"`.
   - إنشاء `KeystoreBridge.kt` بـ `AndroidKeyStore` + `AES/GCM/NoPadding` + مفتاح 256-bit + `setRandomizedEncryptionRequired(true)` + AAD، واختبارات Kotlin JVM (`KeystoreFormatTest.kt`).
4. **جسر الصوت و JNI:**
   - إضافة `audio_host_name()` في `crates/mystify-audio/src/playback.rs` للتحقق من `cpal`/AAudio.
   - إنشاء `crates/mystify-android/src/android_jni.rs` (`jni 0.21` + `ndk-context 0.1`) لتهيئة سياق أندرويد ومسارات التخزين ومزود Keystore وفحص `PlayPlayEngine`.
   - إنشاء `NativeBridge.kt` و `AudioFocusController.kt` وتحديث `MainActivity.kt` (إصدار `0.1.0-alpha.1` / `versionCode = 2`).
5. **بوابات الأمان و CI/CD:** إضافة `tests/security/check_a1.{sh,ps1}` وترقية `.github/workflows/android-ci.yml` إلى `actions/checkout@v7`، وبناء `libmystify_android.so` لمعماريتي `arm64-v8a` و `x86_64` عبر `cargo-ndk --platform 26` + تجميع `app-debug.apk` عبر JDK 17 و Gradle 8.11.1.
6. **إصلاحات CI أثناء المرحلة:**
   - `80e2391` → `c8cecc4`: استبدال `taiki-e/install-action@cargo-ndk` بـ `cargo install cargo-ndk --locked`، وإضافة `# gitleaks:allow` لسطر التحقق النصي `AES/GCM/NoPadding` داخل `check_a1.{sh,ps1}`.
   - `c8cecc4` → `701d3c1`: استخدام العلم الصريح `--platform 26` مع `cargo-ndk v4.1.2`.

### نتائج الاختبارات والأداء والأمان (Alpha — A1)
- **الاختبارات الوظيفية (`Functional Tests & Performance Baseline` — `3m 35s`):** ✅ نجحت بالكامل:
  - `mystify-proto`, `mystify-core`, `mystify-audio`, `mystify-player`, `mystify-android` (incl. `rustls`, storage, Keystore): ✅ (`90s`)
  - `rust-glass` (`--lib`): ✅ (`6s`)
  - `mystify` (`--bin Mystify` headless): ✅ (`23s`)
  - `gradle testDebugUnitTest assembleDebug`: ✅ (`104s`)
- **نتائج الأداء والحجم:**
  - `PlayPlay --release`: **`29s`** (انخفض من `68s` في البناء البارد)
  - `Keystore AEAD` (100 عملية تشفير + فك تشفير): **`0ms`** (`< 1ms`)
  - زمن التصريف العابر `cargo ndk` (`arm64-v8a` + `x86_64` `--release`): **`148s`**
  - حجم `libmystify_android.so` (`arm64-v8a`): **`17 MB`** | (`x86_64`): **`17 MB`**
  - حجم **APK المزدوج (`app-debug.apk`)**: **`37 MB`** (`38,768,917 bytes`)
- **نتائج الأمان (`Security Gate & Dependency Audit` — `13s`):** ✅ نجح بالكامل:
  - فحص الأمان المحلي (`check_a1.ps1`): **23/23 ✅** | على CI (`check_a1.sh`): ✅
  - فحص شجرة اعتماديات أندرويد (`cargo tree`): **`0 openssl-sys / 0 native-tls`** ✅
  - `gitleaks 8.24.2`: **0 أسرار مسرّبة** ✅
  - `cargo-audit` (519 حزمة / 1691 نشرة): **0 ثغرات / 0 CVEs** (4 تحذيرات `unmaintained` قديمة فقط) ✅
  - صلاحيات APK (`aapt2 dump permissions`): الصلاحيات الأربع الأساسية فقط (`INTERNET`, `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_MEDIA_PLAYBACK`, `POST_NOTIFICATIONS`) + صلاحية AndroidX الداخلية `DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION` ✅

### أين توقفنا بالضبط
- اكتملت المرحلة **Alpha — A1** بالكامل، وتم بناء أول ملف APK حقيقي يضم نواة Mystify الكاملة ومكتبات `.so` للمعماريتين (`arm64-v8a` و `x86_64`) مع اجتياز جميع اختبارات الأداء والأمان.
- ملاحظة غير معيقة للتحسين في A2: GitHub نبّه أن `actions/setup-java@v4` قديم ويفضّل الترقية إلى `v5`.
- **آخر Commit تم اختباره على CI:** `701d3c1bba479e303688d159d77110c7a7fffba3` (يليه commit توثيق `PROGRESS.md`).
