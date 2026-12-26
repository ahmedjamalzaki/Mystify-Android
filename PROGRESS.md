# سجل تقدم مشروع Mystify-Android (Progress Tracker)

> هذا الملف يُحدَّث إلزامياً بعد إتمام كل مرحلة ويُزامَن فوراً مع مستودع GitHub (`origin/main`).
> الهدف: نقل واجهة **`vendor/rust-glass`** ومنطق **`mystify-core` / `mystify-audio` / `mystify-player`** كما هما إلى تطبيق **Android APK** مثالي عبر ثلاث نسخ: **Alpha → Beta → Stable**.

## خريطة المراحل والحالة الحالية

| النسخة | المرحلة | الوصف | الحالة |
| --- | --- | --- | --- |
| Foundation | **Phase 0** | تأسيس مستودع GitHub، استيراد Mystify `v0.6.11`، هيكل `android/` و `mystify-android`، بوابات الأمان، وخط CI/CD | ✅ مكتمل ومُتحقق (CI Green) |
| Alpha (`v0.1.0-alpha`) | **A1** | تهيئة نواة Rust لأندرويد (`rustls`، `filesDir`/`cacheDir`، Android Keystore، صوت Oboe/AAudio) | ✅ مكتمل ومُتحقق (APK Built + CI Green) |
| Alpha (`v0.1.0-alpha`) | **A2** | تكييف محرك الواجهة `vendor/rust-glass` لأندرويد (`GameActivity`، Lifecycle، Vulkan/GLES3، IME، Clipboard، Insets) | 🔄 قيد التنفيذ والتحقق |
| Alpha (`v0.1.0-alpha`) | **A3** | دمج `crates/mystify` في APK مع تخطيط مدمج للهاتف، Chrome Custom Tabs، و `MediaSessionService` | ⏳ قيد الانتظار |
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
- **Alpha — A2:** تكييف محرك الواجهة `vendor/rust-glass` للعمل على أندرويد (`GameActivity` + `winit` + `wgpu` مع Vulkan→GLES3 fallback، إدارة `Resumed`/`Suspended` لـ Surface، جسر الحافظة JNI بدل `arboard`، تعطيل `accesskit_winit` على أندرويد، وتمرير IME و `WindowInsets`) مع ترقية `actions/setup-java@v4` إلى `@v5` وتجربة التشغيل على محاكي أندرويد.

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
