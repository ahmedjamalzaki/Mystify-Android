# سجل تقدم مشروع Mystify-Android (Progress Tracker)

> هذا الملف يُحدَّث إلزامياً بعد إتمام كل مرحلة ويُزامَن فوراً مع مستودع GitHub (`origin/main`).
> الهدف: نقل واجهة **`vendor/rust-glass`** ومنطق **`mystify-core` / `mystify-audio` / `mystify-player`** كما هما إلى تطبيق **Android APK** مثالي عبر ثلاث نسخ: **Alpha → Beta → Stable**.

## خريطة المراحل والحالة الحالية

| النسخة | المرحلة | الوصف | الحالة |
| --- | --- | --- | --- |
| Foundation | **Phase 0** | تأسيس مستودع GitHub، استيراد Mystify `v0.6.11`، هيكل `android/` و `mystify-android`، بوابات الأمان، وخط CI/CD | 🔄 جاري التحقق النهائي |
| Alpha (`v0.1.0-alpha`) | **A1** | تهيئة نواة Rust لأندرويد (`rustls`، `filesDir`/`cacheDir`، Android Keystore، صوت Oboe/AAudio) | ⏳ قيد الانتظار |
| Alpha (`v0.1.0-alpha`) | **A2** | تكييف محرك الواجهة `vendor/rust-glass` لأندرويد (`GameActivity`، Lifecycle، Vulkan/GLES3، IME، Clipboard، Insets) | ⏳ قيد الانتظار |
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
- **Commit SHA:** *(سيتم تحديثه بعد الدفع والتحقق من CI)*
- **CI Run URL:** *(سيتم تحديثه بعد اكتمال التشغيل)*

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
- **الاختبارات الوظيفية على CI:** *(قيد الانتظار)*
- **نتائج الأداء (Baseline):** *(قيد الانتظار)*
- **نتائج `cargo-audit` و `gitleaks`:** *(قيد الانتظار)*

### أين توقفنا بالضبط
- تم إنشاء ملفات البنية الأساسية للمرحلة Phase 0 محلياً؛ التالي هو التحقق المحلي، المزامنة مع GitHub، وتشغيل والتحقق من خط أنابيب CI.

### الخطوة التالية
- **Alpha — A1:** تبديل `reqwest` من OpenSSL/native-tls إلى `rustls`، وإضافة مسارات تخزين أندرويد وتشفير الجلسة بـ Android Keystore، وتهيئة إخراج الصوت عبر `cpal`/Oboe مع نجاح cross-compile لـ `aarch64-linux-android` و `x86_64-linux-android`.
