<div dir="rtl">

<div align="center">

# Pakua

**مدير تحميل لويندوز وأندرويد، بمحرك مكتوب بلغة Rust**

[⬇️ تحميل أحدث إصدار](https://github.com/iomais/pakua-download/releases/latest) · [▶️ يوتيوب](https://www.youtube.com/@Pakua-Tech) · [فيسبوك](https://www.facebook.com/profile.php?id=61558130707674)

</div>

---

## 📖 نبذة

يقسّم Pakua الملف على عدة اتصالات لتسريع التحميل، ويستأنف من حيث توقف إذا انقطع الاتصال، ويتعامل مع الملفات المباشرة وصفحات الفيديو والتورنت من مكان واحد.

## ✨ المميزات

### التحميل
- تحميل متعدد الاتصالات مع تقسيم ديناميكي، واستئناف وإعادة محاولة.
- روابط HTTP وHTTPS وFTP وFTPS.
- ملفات `.torrent` وروابط Magnet.
- بث HLS ‏(`.m3u8`) بما فيه المشفّر بـ AES-128. المحتوى المحمي بـ DRM غير مدعوم.

### الفيديو
- اختيار الجودة حتى 4K حسب المتاح في المصدر.
- تحميل الصوت فقط (MP3 أو M4A).
- تحميل قوائم التشغيل كلها أو فيديوهات مختارة منها.
- تحميل **جزء محدد** من فيديو بتحديد البداية والنهاية.
- تحميل الترجمات باللغات التي تختارها.

### التنظيم والأتمتة
- قوائم انتظار وجدولة للتحميلات.
- تصنيف تلقائي: مضغوطة، مستندات، موسيقى، برامج، فيديو، صور، وعام.
- تحميل دفعات من الروابط.
- مستكشف المواقع (Site Grabber) لجمع الملفات من موقع.
- محدد للسرعة.
- بعد انتهاء التحميل: إغلاق البرنامج، أو السكون، أو الإسبات، أو إيقاف الجهاز.
- التحقق من الملف بـ SHA-256، وفحصه ببرنامج مكافحة فيروسات تختاره.

## 📱 تطبيق أندرويد

- متصفح داخلي بحجب للإعلانات، وعدة صفحات، وتصفح خفي، وسجل ومفضلة.
- نافذة عائمة للتحميل عند مشاركة رابط من أي تطبيق.
- خيار التحميل عبر Wi-Fi فقط.
- تحميل منشورات الصور.
- ثيمات ووضع داكن.

## 💻 المتطلبات

| النظام | الملف |
|---|---|
| Windows 10 / 11 ‏(64-bit) | `Pakua-Setup.exe` |
| Windows 7 SP1 / 8 / 8.1 | `Pakua-Setup-Windows-7-8-8.1.exe` |
| Android 7.0 فأحدث (ARM) | `Pakua-Android.apk` |

## 🚀 التثبيت

1. افتح [صفحة الإصدارات الرسمية](https://github.com/iomais/pakua-download/releases/latest).
2. حمّل الملف المناسب لنظامك من الجدول.
3. شغّله واتبع الخطوات.

> ⚠️ حمّل Pakua من صفحته الرسمية فقط. يمكنك مطابقة الملف مع `SHA256SUMS.txt` المرفق مع الإصدار.

## 🧩 إضافة المتصفح

تدعم Chrome وEdge وFirefox وOpera وBrave، وترسل التحميلات من المتصفح إلى Pakua.

من داخل البرنامج اختر **Add Pakua to my browser**، ثم اضغط على متصفحك واتبع التعليمات الظاهرة.

## ⌨️ سطر الأوامر

<div dir="ltr">

```text
Pakua.exe /d <address> [/p <folder>] [/f <file name>] [/a] [/n] [/s]
```

</div>

| الخيار | الوظيفة |
|---|---|
| `/d` | رابط التحميل |
| `/p` | مجلد الحفظ |
| `/f` | اسم الملف |
| `/a` | إضافة إلى قائمة الانتظار دون بدء |
| `/n` | إضافة مباشرة دون نافذة |
| `/s` | بدء قائمة الانتظار |

## 🌍 اللغات

العربية، الإنجليزية، الفرنسية، الألمانية، الإسبانية، البرتغالية، التركية، الروسية.

## 🛠️ البناء من المصدر

> هذا القسم للمطورين المصرح لهم. راجع [الرخصة](LICENSE).

**ويندوز:** شغّل `BUILD.bat`. يثبّت أدوات C++ وRust إن لم تكن موجودة، وينتج `dist\Pakua-Setup.exe`.

**أندرويد:** يحتاج Android NDK و`cargo-ndk` وJDK 17 وGradle:

<div dir="ltr">

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi
android/build-rust.sh
gradle -p android assembleDebug
```

</div>

> يضيف سير العمل `.github/workflows/android.yml` برنامج FFmpeg إلى التطبيق قبل البناء. راجعه للحصول على نسخة كاملة.

## 📁 هيكل المشروع

<div dir="ltr">

```text
Pakua/
├── crates/
│   ├── engine/      # Download engine (Rust)
│   ├── app/         # Windows desktop app (Slint)
│   ├── host/        # Browser native messaging helper
│   ├── android/     # JNI bridge to the engine
│   └── egui-app/    # Alternative egui interface (prototype)
├── android/         # Android app (Kotlin, Jetpack Compose)
├── extension/       # Browser extension
├── installer/       # Windows installer (Inno Setup)
└── tools/           # FFmpeg and legacy Windows build scripts
```

</div>

## ❤️ دعم المشروع

[PayPal](https://www.paypal.com/paypalme/pakua) · [InstaPay](https://ipn.eg/S/pakua/instapay/1pmCQ7)

## 📄 الرخصة

**جميع الحقوق محفوظة © 2026 Pakua.** الاستخدام مجاني على أجهزتك، ولا يجوز نسخ الكود أو إعادة توزيع البرنامج أو تعديله ونشره دون إذن كتابي. التفاصيل في [LICENSE](LICENSE)، ومكونات الطرف الثالث في [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt).

---

<div align="center">

برمجة **أحمد عزت**

</div>

</div>
