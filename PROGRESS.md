# سجل تقدم مشروع Mystify-Android (Progress Tracker)

> هذا الملف يُحدَّث إلزامياً بعد إتمام كل مرحلة ويُزامَن فوراً مع مستودع GitHub (`origin/main`).
> الهدف: نقل واجهة **`vendor/rust-glass`** ومنطق **`mystify-core` / `mystify-audio` / `mystify-player`** كما هما إلى تطبيق **Android APK** مثالي عبر ثلاث نسخ: **Alpha → Beta → Stable**.

## خريطة المراحل والحالة الحالية

| النسخة | المرحلة | الوصف | الحالة |
| --- | --- | --- | --- |
| Foundation | **Phase 0** | تأسيس مستودع GitHub، استيراد Mystify `v0.6.11`، هيكل `android/` و `mystify-android`، بوابات الأمان، وخط CI/CD | ✅ مكتمل ومُتحقق (CI Green) |
| Alpha (`v0.1.0-alpha`) | **A1** | تهيئة نواة Rust لأندرويد (`rustls`، `filesDir`/`cacheDir`، Android Keystore، صوت Oboe/AAudio) | ✅ مكتمل ومُتحقق (APK Built + CI Green) |
| Alpha (`v0.1.0-alpha`) | **A2** | تكييف محرك الواجهة `vendor/rust-glass` لأندرويد (`GameActivity`، Lifecycle، Vulkan/GLES3، IME، Clipboard، Insets) | ✅ مكتمل ومُتحقق (Emulator + CI Green) |
| Alpha (`v0.1.0-alpha`) | **A3** | دمج `crates/mystify` في APK مع تخطيط مدمج للهاتف، Chrome Custom Tabs، و `MediaSessionService` | 🔄 قيد التنفيذ والتحقق |
| Beta (`v0.2.0-beta`) | **B1** | اختبار وتفعيل منظومة الصوت الكاملة (FLAC 24-bit، EQ 6/12، Crossfade، Loudness، Shuffle، Undo، Sessions) | ⏳ قيد الانتظار |
| Beta (`v0.2.0-beta`) | **B2** | الكلمات المتزامنة، الأوفلاين، الملفات المحلية (SAF)، الاستكشاف، التاريخ، Friends، DJ، Canvas | ⏳ قيد الانتظار |
| Beta (`v0.2.0-beta`) | **B3** | Spotify Connect (`SMARTPHONE`)، الثيمات و CSS، الإضافات (`rquickjs`) وعزل Sandbox، اللغات | ⏳ قيد الانتظار |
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
- **Alpha — A3 (تتويج إصدار `v0.1.0-alpha.1`):** دمج كامل واجهة **`crates/mystify`** الحقيقية داخل الـ APK مع إزالة قيد `MIN_SIZE` على أندرويد وإضافة التخطيط الاستجابي للهاتف (`< 680pt`: نفس بطاقات وعناصر Liquid Glass مع شريط تنقل سفلي/قائمة منزلقة ومشغل مصغر عائم يفتح `stage.rs`)، وربط زر الرجوع بـ `Desk::escape()`، وإضافة **`MystifyMediaService`** (`MediaSessionService` Foreground Service للتشغيل بالخلفية وإشعار الوسائط وشاشة القفل و `AudioFocusController`)، وفتح تسجيل الدخول Spotify Device Auth في **Chrome Custom Tabs**، مع اختبار رحلة كاملة على المحاكي.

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
