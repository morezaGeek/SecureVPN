> وضعیت فعلی 2026-12-31: نسخهٔ **Windows `v2.1.2`** (مخزن `morezaGeek/SecureVPN`، [ریلیز v2.1.2](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.1.2)) با افزودن **تنظیم لاگ عیب‌یابی جامع هات‌اسپات (`Hotspot Diagnostic Logging`) و دکمه خروجی یک‌کلیکی `.txt`** (ثبت زنده تغییر BSSID/چنل وای‌فای شرکت، وضعیت SoftAP و `icssvc`، سطح NCSI، جدول ARP، روتینگ، کدهای دلیل قطع 802.11 از `WLAN-AutoConfig/Operational` و لاگ `System`/`NCSI` با سانسور خودکار رمز وای‌فای) منتشر شد.

> وضعیت تاریخی 2026-12-31: نسخهٔ **Windows `v2.1.1`** (مخزن `morezaGeek/SecureVPN`، [ریلیز v2.1.1](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.1.1)) با رفع ریشه‌ای مشکلات هات‌اسپات وای‌فای ویندوز روی لپ‌تاپ‌ها (حذف قطعی ۵ دقیقه‌ای `icssvc` با override رجیستری `PeerlessTimeoutEnabled`/`PublicConnectionTimeout` + جلوگیری از Sleep سیستم، تحمل نوسان‌های `InTransition` + ریست/ریکاوری خودکار `icssvc`، حذف کامل هنگ برنامه با ۴ تا ۸ کاربر از طریق تایم‌اوت روی تمام فراخوانی‌های WinRT و جایگزینی `/connections` با استریم O(1) `/traffic`) به‌همراه ارتقای هسته **`sing-box-lx 1.14.12-lx.65`** و ۱۸ فایل GEO ایران **`202612301220`** منتشر شد.

> وضعیت تاریخی 2026-12-29: نسخهٔ یکپارچهٔ **Windows & Linux `v2.1.0`** (مخزن `morezaGeek/SecureVPN`، [ریلیز v2.1.0](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.1.0)) با پشتیبانی کامل از **OpenVPN 2.7.10** (موتور بومی + سانیتایزر امنیتی + Management Interface v3 + Kill Switch + Hotspot) و **انتشار کامل لینوکس برای Debian/Ubuntu (`.deb`) و RedHat/RHEL/Rocky/Alma/Fedora (`.rpm`) روی هر دو معماری `amd64/x86_64` و `arm64/aarch64`** (نسخه Headless با دیمن `secure-vpnd`، CLI و TUI تعاملی `ratatui` بدون هیچ وابستگی گرافیکی + نسخه Desktop GUI مبتنی بر Tauri v2 + آپدیت خودکار درون‌برنامه‌ای `.deb`/`.rpm` با تأیید SHA-256 + اسکریپت نصب تک‌خطی `install-linux.sh`) ساخته، به‌صورت خودکار روی کانتینرهای واقعی `debian:12-slim`، `rockylinux:9`، `ubuntu:24.04` و `fedora:41` تست و منتشر شد.

> وضعیت تاریخی 2026-12-28: نسخه‌های **Windows `v2.0.63`** و **`v2.0.64`** با نصاب مدرن بدون فریم تاریک (`installer-ui` با تأیید SHA-256 `SVPNSET1`)، آپدیت بی‌صدا درون‌برنامه‌ای، گزینه `Minimize in System Tray only`، تب `Changelog` و بازیابی خودکار کرش WebView2 (`ICoreWebView2::add_ProcessFailed` برای رفع صفحه سفید ناشی از RTSS/Afterburner) منتشر شدند.

> وضعیت تاریخی 2026-12-26: نسخهٔ **Windows `v2.0.61`** (مخزن `morezaGeek/SecureVPN`، کامیت `82c1828`، [ریلیز v2.0.61](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.61)) با پیاده‌سازی واقعی **Start with Windows** از طریق **Windows Task Scheduler** (`\SecureVPN-AutoStart` با `RunLevel=HighestAvailable` و بدون بلاک UAC) و تلاش مجدد هوشمند برای **Auto-Connect** پس از ساین‌این/ریبوت منتشر شد. نسخهٔ **Android `1.1.27` (`versionCode 32`)** (مخزن `morezaGeek/SecureVPN-Android`، کامیت `78b89af`، [ریلیز v1.1.27](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.27)) آخرین نسخه اندروید روی GitHub است.

> وضعیت تاریخی 2026-12-26: **بازطراحی کامل Smart Auto-Failover (ثابت‌ماندن روی سرور انتخابی کاربر + تغییر خودکار فقط پس از ~۱۰ ثانیه تایم‌اوت پیاپی + نمایش شفاف بنر و دکمهٔ بازگشت)** به‌همراه آپدیت ۱۸ رول‌ست GEO به **`202612261118`** روی هر دو پلتفرم کامل، تست و روی GitHub منتشر شدند: نسخهٔ **Windows `v2.0.60`** (مخزن `morezaGeek/SecureVPN`، کامیت `cbd73c6`، [ریلیز v2.0.60](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.60)) و نسخهٔ **Android `1.1.27` (`versionCode 32`)** (مخزن `morezaGeek/SecureVPN-Android`، کامیت `78b89af`، [ریلیز v1.1.27](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.27)).

> وضعیت تاریخی 2026-12-26: نسخهٔ **Windows `v2.0.59`** (مخزن `morezaGeek/SecureVPN`، کامیت `ea8e5bc`، [ریلیز v2.0.59](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.59)) با اصلاح دائمی نصاب NSIS (بستن خودکار هسته‌های یتیم Secure VPN پیش از استخراج/حذف فایل‌ها و رفع خطای `Error opening file for writing: sing-box.exe`) به‌علاوه تمام اصلاحات `v2.0.58` منتشر شد. نسخهٔ **Android `1.1.26` (`versionCode 31`)** (مخزن `morezaGeek/SecureVPN-Android`، کامیت `8df7e1c`، [ریلیز v1.1.26](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.26)) نیز با `sing-box 1.14.11-lx.61` منتشر شده بود.

> وضعیت تاریخی 2026-12-26: نسخهٔ **Windows `v2.0.58`** (مخزن `morezaGeek/SecureVPN`، کامیت `58bea08`، [ریلیز v2.0.58](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.58)) با رفع ریشه‌ای خطای `FATAL start service: initialize cache-file: timeout` (Job Object ویندوز + پاک‌سازی هسته‌های یتیم + انتقال `singbox-cache.db` به `%LOCALAPPDATA%\SecureVPN\`)، بهینه‌سازی Relay+Failover و مقاوم‌سازی آپدیتر درون‌برنامه‌ای منتشر شد.

> وضعیت تاریخی 2026-12-26: **رفع کامل باگ قطع اتصال طولانی/گیرکردن روی `DISCONNECTING...` و به‌روزرسانی هسته‌ها و GEO روی هر دو پلتفرم** انجام و روی GitHub منتشر شدند: نسخهٔ **Windows `v2.0.57`** (مخزن `morezaGeek/SecureVPN`، کامیت `7869731`، [ریلیز v2.0.57](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.57)) و نسخهٔ **Android `1.1.26` (`versionCode 31`)** (مخزن `morezaGeek/SecureVPN-Android`، کامیت `8df7e1c`، [ریلیز v1.1.26](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.26) — بدون آپلود گوگل‌پلی بنا به درخواست کاربر). همچنین قانون دائمی `.agent/rules/2-fresh-cores-and-geo.md` برای بررسی و باندل خودکار آخرین نسخه هسته‌های `sing-box-lx`، `Xray-core` و ۱۸ فایل GEO `.srs` در هر ریلیز ثبت شد.

> وضعیت تاریخی 2026-12-26: **تمامی فازهای ۱ تا ۶ نقشه راه جامع به‌همراه کلاینت بومی IKEv2** روی هر دو پلتفرم کامل، تست و روی GitHub منتشر شدند: نسخهٔ **Windows `v2.0.56`** (مخزن `morezaGeek/SecureVPN`، کامیت `cb4b1fe`، [ریلیز v2.0.56](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.56)) و نسخهٔ **Android `1.1.25` (`versionCode 30`)** (مخزن `morezaGeek/SecureVPN-Android`، کامیت `81f5f56`، [ریلیز v1.1.25](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.25) — بدون آپلود گوگل‌پلی بنا به درخواست کاربر).

> وضعیت تاریخی 2026-12-25: **فاز ۱ نقشه راه جامع** روی هر دو پلتفرم کامل و منتشر شد: نسخهٔ **Windows `v2.0.55`** (مخزن `morezaGeek/SecureVPN`، کامیت `d568549`، [ریلیز v2.0.55](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.55)؛ شامل قابلیت‌های فاز ۱ از `v2.0.54` به‌علاوه قفل‌شدن انتخابگر VPN/Proxy در زمان اتصال) و نسخهٔ **Android `1.1.24` (`versionCode 29`)** (مخزن `morezaGeek/SecureVPN-Android`، کامیت `e036853`، [ریلیز v1.1.24](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.24) + باندل آماده گوگل‌پلی `SecureVPN-Play-1.1.24/SecureVPN-1.1.24-play.aab`).

> وضعیت تاریخی 2026-12-25 (پیش از فاز ۱): نسخهٔ **Windows `v2.0.53`** (مخزن `morezaGeek/SecureVPN`، کامیت `d893513`، [ریلیز v2.0.53](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.53)) با انتخابگر هماهنگ **VPN / Proxy** در سایدبار و صفحه اصلی و مدیریت کامل System Proxy ویندوز منتشر شد؛ نسخهٔ **Android `1.1.23` (`versionCode 28`)** نیز روی GitHub و Google Play Internal Testing منتشر شد.

> وضعیت تاریخی 2026-12-24: هر دو نسخهٔ **Windows `v2.0.52`** (مخزن `morezaGeek/SecureVPN`، کامیت `9c18564`، [ریلیز v2.0.52](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.52)) و **Android `1.1.23` (`versionCode 28`)** (مخزن `morezaGeek/SecureVPN-Android`، کامیت `75d1844`، [ریلیز v1.1.23](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.23) + **منتشرشده در Google Play Internal Testing** در [لینک اینترنال تست](https://play.google.com/apps/internaltest/4700834480954648397)) با روتینگ دقیق ۳ لایه ایران (`sing-box 1.14` با ۱۲ فایل باینری `.srs` و آپدیت درون‌برنامه‌ای قوانین)، پینگ زنده خودکار هر ۵ ثانیه به‌صورت پیش‌فرض و انتقال تنظیمات بایپس ایران به بخش بالایی Settings ساخته، تست و منتشر شدند.

> وضعیت تاریخی 2026-12-23: هر دو نسخهٔ **Windows `v2.0.51`** (مخزن `morezaGeek/SecureVPN`، کامیت `ac018da`، [ریلیز v2.0.51](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.51)) و **Android `1.1.22` (`versionCode 27`)** (مخزن `morezaGeek/SecureVPN-Android`، کامیت `3663431`، [ریلیز v1.1.22](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.22)) با آخرین هسته‌های **`sing-box 1.14.10-lx.60`** + **`Xray-core 26.12.22`** (قالب جدید flat `settings` و هم‌ترازی 16KB در اندروید)، بررسی آپدیت هسته‌ها در Settings، دکمه اتصال کشویی با لوپ پیوسته و بدون پرش انیمیشن ستاره دنباله‌دار و پرچم‌های دایره‌ای + مفسر هوشمند کشور ساخته، تست و منتشر شدند.

> وضعیت تاریخی 2026-12-13: نسخهٔ **Windows `v2.0.47`** (کامیت `3c34973`، [ریلیز v2.0.47](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.47)) با دکمه اتصال سریع سایدبار منتشر شد.

> وضعیت تاریخی 2026-12-13: نسخهٔ **Android `1.1.18` (`versionCode 23`)** (کامیت `7329978`، [ریلیز v1.1.18](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.18)) با اصلاحات اولیه Android TV منتشر شد و بلافاصله پس از ممیزی Compose و تست زنده روی شبیه‌ساز Android TV به `1.1.19` ارتقا یافت.

> وضعیت تاریخی 2026-11-28: هر دو نسخهٔ **Windows `v2.0.46`** (مخزن `morezaGeek/SecureVPN`، کامیت `709c483`، [ریلیز v2.0.46](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.46)) و **Android `1.1.15` (`versionCode 20`)** (مخزن `morezaGeek/SecureVPN-Android`، کامیت `864438d`، [ریلیز v1.1.15](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.15)) ساخته، تست و روی GitHub منتشر شدند. قابلیت انتخاب گروه احراز هویت OpenConnect در ابتدای اتصال به هر دو پلتفرم اضافه شد و اشتراک‌گذاری VPN روی LAN/Hotspot در اندروید عیب‌یابی، بازنویسی و ساده‌سازی گردید.

> وضعیت تاریخی 2026-11-14: سورس انتشار Android Play در `scratch/SecureVPN-Android-source/` به نسخهٔ `1.1.10` (`versionCode 15`) بدون AdMob/UMP/AD_ID ارتقا یافت و در Play Console بارگذاری و برای بررسی ارسال شد: نسخهٔ `15 (1.1.10)` هم‌اکنون در `Internal testing` منتشر شده، و ۵ تغییر شامل انتشار `15 (1.1.10)` در `Closed testing - Alpha`، اصلاح Short/Full description، اظهارنامهٔ `Ads = No` و `Data safety` (همراه با `Advertising ID = No`) در `Publishing overview` به حالت `Changes in review` ارسال شدند، و فرم `Apply for production` نیز در ساعت `2:40 PM` ثبت شد (`Application submitted`). اخطار تاریخی تغییر از Personal به Organization (`VpnService`، تیکت بسته‌شده `8-1623000041778`) همچنان ریسک اصلی این بررسی باقی است. بخش‌های قدیمی‌تر زیر جنبهٔ تاریخی دارند.

> وضعیت تاریخی 2026-10-10: سورس انتشار Android Play در `scratch/SecureVPN-Android-source/` (checkout مستقل مخزن خصوصی) است؛ ریشهٔ `app/` نسخهٔ قدیمی sideload است. آخرین بیلدها Windows 2.0.38 و Android Play 1.0.1/code 2 در `SecureVPN-Updates-2026-10-10/` هستند. اصلاح ECH/Gecko و import ساب Dami، scope پینگ Android، DNS مستقل تونل و ماندگاری انتخاب/زمان ویندوز انجام شده است. برای جزئیات تست‌ها و محدودیت Telegram/YouTube، بخش 2026-10-10 در `ChatGPT ChangeLOG.md` را بخوانید. Windows 2.0.38 روی GitHub منتشر شده؛ Android AAB 1.0.1 هنوز در Play بارگذاری/منتشر نشده است. بخش‌های تاریخی زیر لزوماً وضعیت فعلی نیستند.

# راهنمای جامع معماری، توسعه و چنج‌لاگ SecureVPN (ویندوز و اندروید)

> [!IMPORTANT]
> **دستورالعمل الزامی برای توسعه‌دهندگان و مدل‌های هوش مصنوعی (AI Directive):**
> ۱. هرگونه تغییر در سورس‌کد، رفع باگ، یا افزودن قابلیت جدید **باید** بلافاصله در بخش **«تاریخچه نسخه‌ها و تغییرات (Changelog)»** همین فایل ثبت شود.
> ۲. طبق قوانین پروژه، با هر تغییر در برنامه باید شماره نسخه در فایل‌های مربوطه و در رابط کاربری (UI) افزایش یابد.
> ۳. این مستند به عنوان **منبع مرجع (Single Source of Truth)** برای سشن‌های جدید چت طراحی شده تا دید فنی و عمیقی از ساختار پروژه ارائه دهد.
> ۴. **درخواست کاربر برای نسخهٔ بعد Windows، 2026-10-04:** ابتدا سورس و ریلیز نسخهٔ جدید را روی GitHub منتشر کن؛ سپس از داخل نسخهٔ نصب‌شده (اکنون2.0.36) نشان Update و مسیر دانلود/نصب را تست کن. پیش از این آزمون نسخهٔ جدید را دستی نصب نکن. ترتیب و معیارهای تأیید در GITHUB_PUBLISH.md ثبت شده‌اند.

> **دسترسی GitHub، به‌روزرسانی2026-10-03:** توکن معتبر جدید فقط در فایل محلی `scratch/github-token.private.txt` است؛ برای Antigravity، مسیر و روش انتشار در [GITHUB_PUBLISH.md](GITHUB_PUBLISH.md) ثبت شده‌اند. مقدار توکن وارد Git نشود؛ از توکن‌های قدیمی یا credential store استفاده نشود.

## Windows v2.1.2 — لاگ عیب‌یابی جامع هات‌اسپات (WLAN BSSID/Channel + 802.11 Reason Codes + NCSI + icssvc + خروجی یک‌کلیکی)، 2026-12-31
- **ماژول بومی لاگ عیب‌یابی هات‌اسپات ([`hotspot_diag.rs`](windows-app-tauri/src-tauri/src/hotspot_diag.rs)، [`hotspot.rs`](windows-app-tauri/src-tauri/src/hotspot.rs)، [`HotspotScreen.tsx`](windows-app-tauri/src/screens/HotspotScreen.tsx)):**
  - افزودن کلید اختیاری **Hotspot Diagnostic Logging** در صفحه هات‌اسپات (پیش‌فرض خاموش با صفر سربار) که هنگام فعال‌سازی یک فایل چرخشی در `%LOCALAPPDATA%\SecureVPN\logs\hotspot-diag-*.log` ایجاد کرده و به‌صورت زنده تغییر چنل/BSSID/باند وای‌فای شرکت، وضعیت `TetheringOperationalState`، سطح `NCSI` آداپتور TUN، اتصال/قطع کلاینت‌ها، جدول `ARP` ساب‌نت `192.168.137.*`، روتینگ، رجیستری `icssvc` و خطاهای WinRT را ثبت می‌کند.
  - افزودن دکمه‌های **Export Hotspot Log (.txt)** و **Open Logs Folder** که تایم‌لاین جلسه + اسنپ‌شات کامل درایور وای‌فای/تنظیمات پاور/روتینگ + لاگ ۲۰ دقیقه اخیر **`Microsoft-Windows-WLAN-AutoConfig/Operational`** (کدهای دلیل قطع 802.11)، **`NCSI/Operational`**، **`NetworkProfile/Operational`** و **`System`** (`icssvc`/`SharedAccess`/`Wlan`/درایور وای‌فای/DHCP) را با **سانسور خودکار رمز هات‌اسپات و باینری رجیستری** در یک فایل متنی آماده ارسال ذخیره می‌کند.

## Windows & Linux v2.1.1 — رفع ریشه‌ای قطعی ۵ دقیقه‌ای و هنگ هات‌اسپات وای‌فای با چند دستگاه + `sing-box 1.14.12-lx.65` و GEO `202612301220`، 2026-12-31
- **رفع کامل قطعی ~۵ دقیقه‌ای و قطعی فوری هنگام اتصال مجدد هات‌اسپات روی لپ‌تاپ‌ها ([`hotspot.rs`](windows-app-tauri/src-tauri/src/hotspot.rs)، [`HotspotScreen.tsx`](windows-app-tauri/src/screens/HotspotScreen.tsx)):**
  - افزودن `IcssvcTimeoutGuard` برای غیرفعال‌سازی مستقیم تایمرهای رجیستری ویندوز `PeerlessTimeoutEnabled = 0` و `PublicConnectionTimeout = 1440` در `HKLM\SYSTEM\CurrentControlSet\Services\icssvc\Settings` حین اشتراک‌گذاری (و بازگردانی تمیز مقادیر قبلی در خروج/توقف) به‌علاوه `SystemAwakeGuard` (`SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED)`) جهت جلوگیری از خواب رفتن سیستم/وای‌فای لپ‌تاپ (بدون جلوگیری از خاموش‌شدن صفحه نمایش).
  - افزودن ماشین حالت `HotspotHealthTracker` با debounce روی حالت‌های موقت `InTransition`/`Unknown` (تا ~۱۸ ثانیه)، debounce روی نوسان لحظه‌ای آداپتور و `icssvc` RPC، و **ریست خودکار سرویس `icssvc` (`reset_icssvc_service_bounded`) + ریکاوری خودکار** در صورت قطع ناگهانی هات‌اسپات توسط ویندوز یا گیرکردن استارت مجدد.
- **حذف ۱۰۰٪ هنگ و فریز برنامه هنگام اتصال هم‌زمان ۴ تا ۸ دستگاه ([`hotspot.rs`](windows-app-tauri/src-tauri/src/hotspot.rs)، [`commands.rs`](windows-app-tauri/src-tauri/src/commands.rs)):**
  - جایگزینی تمامی `.get()`های بی‌تایم‌اوت WinRT (`StartTetheringAsync`, `StopTetheringAsync`, `ConfigureAccessPointAsync`) با `await_winrt_op`/`await_winrt_action` تایم‌اوت‌دار (با `.Cancel()` هنگام انقضا)، حذف `join.join()` مسدودکننده پس از تایم‌اوت در `Worker::stop()` و افزودن `stop_sync_for_exit` (`2.5s`) در `shutdown_cleanup_sync` جهت تضمین عدم فریز ترد UI.
  - اجرای `GetTetheringClients()` به‌صورت single-flight با تایم‌اوت `2.5s` صرفاً هنگام تغییر `ClientCount` یا هر ۱۵ ثانیه (به جای فشار ۲ ثانیه‌ای روی `icssvc` RPC).
  - جایگزینی فراخوانی سنگین ۱ ثانیه‌ای `GET /connections` (پارس مگابایتی آرایه اتصالات) در [`commands.rs`](windows-app-tauri/src-tauri/src/commands.rs) با استریم غیرهمگام و فوق‌سبک O(1) **`GET /traffic`** (~۲۵ بایت در ثانیه، صفر JSON array، صفر `netstat -e` در حالت `sing-box`).
- **باندل جدیدترین هسته‌ها و رول‌های GEO (ویندوز و لینوکس):** `sing-box-lx 1.14.12-lx.65`، `Xray-core 26.12.22`، `OpenVPN 2.7.10` و ۱۸ رول‌ست ایران `.srs` (`202612301220`، کامیت `88a0b89556b2`).

## Windows & Linux v2.1.0 — پشتیبانی کامل OpenVPN 2.7 + انتشار جامع لینوکس Debian/RedHat (Headless CLI/TUI/systemd و Desktop GUI، amd64 & arm64)، 2026-12-29
- **هسته مشترک چندسکویی Rust ([`crates/securevpn-core/`](crates/securevpn-core/)):**
  - پیاده‌سازی ماژول‌های مشترک مدل داده، مفسر تمام ۱۱ پروتکل (VLESS, VMess, Trojan, Shadowsocks, Hysteria2, TUIC v5, AnyTLS, WireGuard, OpenVPN, OpenConnect, IKEv2)، بکاپ رمزنگاری‌شده `.svpn` (PBKDF2-SHA256 + AES-256-GCM)، سازنده کانفیگ `sing-box 1.14` و `Xray-core 26`، موتور **OpenVPN Management Interface v3**، شبکه لینوکس (`nftables`/`iptables` Kill Switch، System Proxy، strongSwan IKEv2) و سیستم آپدیت خودکار `.deb`/`.rpm` + هسته‌ها + قوانین GEO.
- **پشتیبانی کامل OpenVPN 2.7.10 (ویندوز و لینوکس):**
  - ورود مستقیم فایل `.ovpn` (شامل گواهی‌های inline `<ca>/<cert>/<key>/<tls-auth>/<tls-crypt>`)، پیست متن و لینک `openvpn://`.
  - سانیتایزر امنیتی سخت‌گیرانه (حذف خودکار دستورهای خطرناک `up`/`down`/`plugin`/`script-security 2|3` و enforce کردن `script-security 1` و `auth-nocache`).
  - کنترل زنده از طریق Management Interface (`>STATE`, `>BYTECOUNT`, `>PASSWORD`, `signal SIGTERM`) همراه با پشتیبانی کامل Kill Switch، هات‌اسپات ویندوز (`SecureVPN-OVPN`)، Job Object و پاک‌سازی NSIS.
  - باندل رسمی **OpenVPN 2.7.10** (تأیید SHA-256 رسمی MSI: `77b20c83628280422ca04d8979ff61e5871592283231b258eec63afd1e8f3bc3`) + OpenSSL 3.6.5 + `wintun.dll` امضاشده رسمی WireGuard LLC در نصاب ویندوز.
- **نسخه جامع لینوکس Debian/Ubuntu (`.deb`) و RedHat/RHEL/Rocky/Alma/Fedora (`.rpm`) روی `amd64` و `arm64`:**
  - **پکیج Headless (`secure-vpn-cli`):** کامپایل استاتیک با `musl` (صفر وابستگی گرافیکی GTK/WebKit/X11 و سازگار با تمام نسخه‌های glibc)، شامل دیمن `secure-vpnd` (`systemd` با `ExecStopPost --cleanup-only`)، ابزار اسکریپت‌پذیر `secure-vpn`، داشبورد ترمینالی تعاملی `ratatui` (`secure-vpn tui`)، هسته‌های باندل‌شده `sing-box 1.14.11-lx.62` + `Xray-core 26.12.22` + ۱۸ رول‌ست ایران `.srs` (`202612271128`) و آپدیت خودکار درون‌برنامه‌ای (`secure-vpn update check/install`).
  - **پکیج Desktop GUI (`secure-vpn-desktop`):** کلاینت دسکتاپ Tauri v2 (همان رابط کاربری کامل ویندوز با System Tray، انتخابگر VPN/Proxy، Changelog و آپدیت درون‌برنامه‌ای `.deb`/`.rpm` از طریق `pkexec`).
  - **اسکریپت نصب یک‌خطی ([`scripts/install-linux.sh`](scripts/install-linux.sh)):** تشخیص خودکار Debian vs RedHat، معماری `amd64`/`arm64`، محیط Headless vs Desktop و تأیید خودکار `SHA256SUMS.txt`.
- **تست‌های جامع محلی و کانتینری خودکار (GitHub Actions Run `52407979719` — ۹ از ۹ جاب سبز):**
  - محلی ویندوز: `crates/securevpn-core` (10/10 PASS)، `linux-cli` PASS، `tsc --noEmit` PASS، `npm run test:workflows` PASS، `src-tauri cargo test --lib` (62/62 PASS)، `installer-ui cargo test` (9/9 PASS)، `test-installer-maintenance.ps1` (6/6 PASS) و تست زنده سابسکریپشن واقعی (۲۸ پروفایل VLESS + بکاپ رمزنگاری‌شده `.svpn`).
  - کانتینری واقعی لینوکس ([`scripts/test-linux-container.sh`](scripts/test-linux-container.sh)): روی **`debian:12-slim`** (`.deb`) و **`rockylinux:9`** (`.rpm`) با `/dev/net/tun` و `CAP_NET_ADMIN` — هر ۸ آزمون پاس شدند: صفر وابستگی GUI (`statically linked`)، `sing-box check` واقعی با ۱۸ فایل `.srs` ایران، بکاپ رمزنگاری‌شده `.svpn`، **تونل زنده OpenVPN loopback + احراز هویت + تست مسدودشدن اسکریپت `up` + پینگ واقعی `10.88.0.1` + آمار زنده `>BYTECOUNT` + قطع تمیز**، **Kill Switch واقعی `nftables` + `--cleanup-only`**، **تست PTY داشبورد `ratatui` TUI** و **آپدیت خودکار واقعی `.deb`/`.rpm` به `2.1.1` + رد فایل دستکاری‌شده SHA-256**؛ به‌علاوه نصب و اجرای واقعی GUI روی **`ubuntu:24.04`** و **`fedora:41`** زیر `xvfb-run`.

## Windows v2.0.61 — پیاده‌سازی واقعی Start with Windows (Task Scheduler با دسترسی ادمین بدون UAC) و تلاش مجدد Auto-Connect پس از ساین‌این، 2026-12-26
- **رفع کامل مشکل اجرا نشدن برنامه پس از Sign-Out / Sign-In یا ریستارت ویندوز ([`autostart.rs`](windows-app-tauri/src-tauri/src/autostart.rs)، [`lib.rs`](windows-app-tauri/src-tauri/src/lib.rs)، [`VpnContext.tsx`](windows-app-tauri/src/context/VpnContext.tsx)، [`SettingsScreen.tsx`](windows-app-tauri/src/screens/SettingsScreen.tsx)):**
  - افزودن ماژول بومی [`autostart.rs`](windows-app-tauri/src-tauri/src/autostart.rs) با ثبت تسک زمان‌بندی‌شده **Windows Task Scheduler** (`\SecureVPN-AutoStart`، XML استاندارد UTF-16LE با BOM، `LogonTrigger` مختص SID کاربر، `Delay=PT3S`، `RunLevel=HighestAvailable`، بدون محدودیت باتری لپ‌تاپ `DisallowStartIfOnBatteries=false`/`StopIfGoingOnBatteries=false` و بدون محدودیت زمان اجرا `ExecutionTimeLimit=PT0S`)؛ زیرا ویندوز اجرای برنامه‌های `requireAdministrator` را در رجیستری `HKCU\...\Run` به‌دلیل UAC مسدود می‌کند.
  - همگام‌سازی خودکار در اولین اجرای `v2.0.61` برای کاربرانی که پیش‌تر **Start with Windows** را روشن کرده بودند + پاک‌سازی خودکار تسک `\SecureVPN-AutoStart` هنگام Uninstall در [`installer.nsi`](windows-app-tauri/src-tauri/installer/installer.nsi).
  - افزودن تلاش مجدد هوشمند برای **Auto-Connect on Startup** (تا ۳ بار پس از ۴، ۷ و ۱۰ ثانیه، قابل لغو فوری توسط کاربر) تا در صورت تاخیر DHCP/Wi-Fi بلافاصله پس از ساین‌این ویندوز نیز اتصال برقرار شود.
- **هسته‌ها و GEO (آخرین نسخه‌های رسمی):** `sing-box 1.14.11-lx.61`، `Xray-core 26.12.22` و ۱۸ رول‌ست GEO `.srs` (`202612261118`).
- **تست‌ها و انتشار GitHub:** `tsc --noEmit` PASS، `npm run test:workflows` PASS، `cargo test --lib` **58 passed, 0 failed** (شامل تست‌های SID، XML و کدگذاری UTF-16LE BOM در `autostart.rs`)؛ کامیت `82c1828`، تگ `v2.0.61`، [ریلیز v2.0.61](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.61)، `SecureVPN-v2.0.61-Setup.exe` (`49,670,790` بایت، SHA-256: `7c36dc0aca67a7e7018b96126abc86432c3e4e1af89fabee98ad722be3be7447`).

## Windows v2.0.60 & Android 1.1.27 (versionCode 32) — بازطراحی Smart Auto-Failover (ثابت‌ماندن روی سرور انتخابی + تغییر فقط پس از تایم‌اوت و اطلاع‌رسانی شفاف) + GEO جدید `202612261118`، 2026-12-26
- **حذف پرش بی‌دلیل و بی‌سروصدای کشور (`urltest`) در شروع اتصال و زمان سلامت سرور (هر دو پلتفرم):**
  - اتصال همیشه مستقیماً روی سرور انتخاب‌شده توسط کاربر برقرار می‌شود و حتی با روشن‌بودن **Smart Auto-Failover** نیز در ابتدای اتصال یا به‌خاطر اختلاف پینگ جزئی به کشور دیگری نمی‌رود؛ همچنین پشتیبانی کامل از هستهٔ **Xray-core** در زمان فعال‌بودن Smart Auto-Failover حفظ شد.
  - روشن/خاموش‌کردن کلید **Smart Auto-Failover** در حالت متصل بدون قطع یا ریکانکت کردن VPN اعمال می‌شود (`vpn_set_smart_failover` در ویندوز و `ACTION_UPDATE_FAILOVER` در اندروید).
- **واچ‌داگ سلامت واقعی مبتنی بر تایم‌اوت (~۱۰ ثانیه) و تست سرورهای پشتیبان (هر دو پلتفرم):**
  - **ویندوز ([`latency.rs`](windows-app-tauri/src-tauri/src/latency.rs)، [`commands.rs`](windows-app-tauri/src-tauri/src/commands.rs)، [`VpnContext.tsx`](windows-app-tauri/src/context/VpnContext.tsx)):** واچ‌داگ بومی Rust (بدون توقف هنگام مینیمایز در Tray) دو اندپوینت مستقل `gstatic` و `cloudflare` را موازی چک می‌کند و تنها پس از **۳ تایم‌اوت پیاپی (~۱۰ تا ۱۳ ثانیه)** سرورهای پشتیبان هم‌اشتراک (به‌جز سرور فعلی و سرور Relay) را با `vpn_probe_failover_candidates` تست کرده (با حفظ Kill Switch در حالت TUN) و سریع‌ترین سرور سالم را انتخاب می‌کند. در صورت قطعی کامل اینترنت محلی، به سرور مردهٔ دیگری پرش نمی‌کند.
  - **اندروید ([`SmartFailoverPolicy.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/SmartFailoverPolicy.kt)، [`VpnConnectionService.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/VpnConnectionService.kt)، [`SingBoxDelayTester.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/singbox/SingBoxDelayTester.kt)، [`SingBoxEngine.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/singbox/SingBoxEngine.kt)):** واچ‌داگ داخل سرویس پس‌زمینه (۶ ثانیه در صفحه روشن، ۳۰ ثانیه در صفحه خاموش) پس از ۳ تایم‌اوت پیاپی سرورهای پشتیبان را با `VpnService.protect(fd)` بدون بستن `tun0` تست کرده و با `switchProfileAndReload` بدون افتادن VPN روی سرور سالم سوییچ می‌کند.
- **شفافیت کامل UI، اعلان و دکمهٔ بازگشت تک‌کلیکی (هر دو پلتفرم):**
  - به‌روزرسانی فوری سرور فعال، پرچم دایره‌ای، IP عمومی، پینگ زنده، نوتیفیکیشن اندروید (`Failover from ...`) و نمایش بنر مشخص **`Smart Failover: <Old> → <New> (<ms>)`** به‌همراه دکمهٔ **`Switch back`** در [`HomeScreen.tsx`](windows-app-tauri/src/screens/HomeScreen.tsx)، [`SidebarConnectButton.tsx`](windows-app-tauri/src/components/SidebarConnectButton.tsx) و [`HomeScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/HomeScreen.kt) (گوشی و Android TV).
- **باندل آخرین رول‌ست‌های GEO و هسته‌ها:** به‌روزرسانی هر ۱۸ رول‌ست `.srs` به اسنپ‌شات امروز **`202612261118`** (`f44553c67634`) همراه با `sing-box 1.14.11-lx.61` و `Xray-core 26.12.22`.
- **تست‌ها و انتشارها:**
  - **Windows `v2.0.60`:** `tsc --noEmit` PASS، `npm run test:workflows` PASS (شامل تست کامل تریگر تایم‌اوت → بنر Failover → `Switch back`)، `cargo test --lib` **55 passed, 0 failed**؛ کامیت `cbd73c6`، تگ `v2.0.60`، [ریلیز v2.0.60](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.60)، `SecureVPN-v2.0.60-Setup.exe` (`49,661,387` بایت، SHA-256: `922376b7658d24882099ebf01146a43add09cf24b3db0ae8ba9164b03058e3f2`).
  - **Android `1.1.27` (`versionCode 32`) — GitHub:** `:app:testDebugUnitTest`، `:app:testReleaseUnitTest` (شامل `SmartFailoverPolicyTest`)، `:app:lintVitalRelease`، `apksigner verify` و ممیزی 16KB (`all_64bit_load_and_relro_aligned_16kb: true`) پاس شدند؛ کامیت `78b89af`، تگ `v1.1.27`، [ریلیز v1.1.27](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.27):
    - `SecureVPN-1.1.27-arm64-v8a.apk` (`42,236,201` بایت، SHA-256: `d28def0c501783f08ed1f30e09d325b5082860411ed229d51e30815a892644c1`)
    - `SecureVPN-1.1.27-armeabi-v7a.apk` (`43,308,677` بایت، SHA-256: `7f3022eb9409346e5f19ebb41565577a43d0b08c7556741bdb52a638e94b13dd`)
    - `SecureVPN-1.1.27-x86.apk` (`46,410,929` بایت، SHA-256: `38c9d383ca22addb4235d7069065172c462dcd1b4faff774b5dad4e0f5dfc6aa`)
    - `SecureVPN-1.1.27-x86_64.apk` (`45,127,729` بایت، SHA-256: `e165b58a3eaf134212e2e762a8bbccf0a02e83c260ea44b6fdeb70221417850b`)
    - `SHA256SUMS.txt` (`381` بایت، SHA-256: `80015aadfe1a855ffc618d6700b6c69fa8d77c747840aa8ac49125d4b90845f8`)

## Windows v2.0.59 — بستن خودکار هسته‌های یتیم درون نصاب NSIS پیش از جایگزینی فایل‌ها، 2026-12-26
- **رفع خطای `Error opening file for writing: ...\sing-box.exe` حین آپدیت/حذف ([`installer.nsi`](windows-app-tauri/src-tauri/installer/installer.nsi)):**
  - افزودن ماکرو `StopBundledCoreProcesses` در هر دو بخش `Section Install` و `Section Uninstall` بلافاصله پس از `CheckIfAppIsRunning`؛ با استفاده از `nsExec::ExecToStack` و بررسی `ExecutablePath`، صرفاً پردازش‌های یتیم `sing-box.exe`، `xray.exe` و `openconnect.exe` متعلق به مسیر نصب یا پوشه آپدیت هسته Secure VPN پیش از استخراج فایل‌ها متوقف می‌شوند (بدون هیچ تداخلی با برنامه‌های دیگر مثل v2rayN).
- **تست‌ها و انتشار GitHub:** `tsc --noEmit`، `npm run test:workflows`، `cargo test --lib` (**54 passed, 0 failed**) و `tauri build --bundles nsis` پاس شدند؛ کامیت `ea8e5bc`، تگ `v2.0.59`، [ریلیز v2.0.59](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.59)، `SecureVPN-v2.0.59-Setup.exe` (`49,609,573` بایت، SHA-256: `eff4e384e8b393626448e2cf796460ec4b1d4d588d55ab73ff904418cbabd0e5`).

## Windows v2.0.58 — رفع ریشه‌ای خطای `initialize cache-file: timeout` (هسته‌های یتیم + Job Object)، بهینه‌سازی Relay+Failover و مقاوم‌سازی آپدیتر، 2026-12-26
- **رفع ریشه‌ای قطع اتصال خودکار پس از ۱۰ ثانیه (`FATAL start service: initialize cache-file: timeout`):**
  - افزودن ماژول بومی مدیریت چرخه حیات هسته [`core_process.rs`](windows-app-tauri/src-tauri/src/core_process.rs) با **Windows Job Object (`JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`)**؛ تمامی پردازش‌های فرزند `sing-box.exe`، `xray.exe` و `openconnect.exe` عضو این Job شده و در صورت خروج ناگهانی، کرش یا بسته شدن برنامه توسط نصاب NSIS، به‌طور آنی توسط کرنل ویندوز متوقف می‌شوند.
  - پاک‌سازی هدفمند هسته‌های یتیم Secure VPN (`cleanup_orphaned_core_processes`) هنگام اجرای برنامه ([`lib.rs`](windows-app-tauri/src-tauri/src/lib.rs)) و پیش از هر اتصال ([`commands.rs`](windows-app-tauri/src-tauri/src/commands.rs)) با بررسی مسیر کامل باینری (`QueryFullProcessImageNameW`) و صبر روی `WaitForSingleObject` تا آزادشدن کامل قفل فایل‌ها، بدون هیچ‌گونه تداخل با برنامه‌های دیگر مانند v2rayN یا تست پینگ دسته‌ای (`BatchTestPidGuard`).
  - انتقال مسیر `experimental.cache_file.path` در [`singbox.rs`](windows-app-tauri/src-tauri/src/singbox.rs) از مسیر جاری (`C:\Program Files\Secure VPN\cache.db`) به مسیر همیشه قابل نوشتن `%LOCALAPPDATA%\SecureVPN\singbox-cache.db` (و پاک‌سازی `cache.db` قدیمی در پوشه نصب هنگام اجرا).
- **بهینه‌سازی Proxy Chaining / Relay در کنار Auto-Failover:**
  - حذف خودکار سرور ورودی Relay (`chainEntryProfile`) از لیست کاندیداهای `urltest` در [`singbox.rs`](windows-app-tauri/src-tauri/src/singbox.rs) برای جلوگیری از زنجیره‌شدن سرور روی خودش، حذف تکرار IP/دامنه سرورها در قوانین DNS/Route و ثبت لاگ شفاف `Proxy Chaining / Relay active: entry via ... -> ...` در [`commands.rs`](windows-app-tauri/src-tauri/src/commands.rs).
- **مقاوم‌سازی آپدیتر ویندوز ([`updater.rs`](windows-app-tauri/src-tauri/src/updater.rs)، [`UpdateButton.tsx`](windows-app-tauri/src/components/UpdateButton.tsx)):**
  - استفاده مجدد از فایل نصاب از پیش دانلود و تأییدشده (با بررسی اندازه و SHA-256) بدون دانلود مجدد یا برخورد با خطای قفل فایل (`Access is denied`).
  - جلوآوردن پنجره باز `Secure VPN Setup` در صورت وجود، و اجرای نصاب با `ShellExecuteW` (`SW_SHOWNORMAL` + `AllowSetForegroundWindow`) جهت نمایش تضمینی در پیش‌زمینه و نمایش صحیح UAC حتی در اجرای غیرادمین.
- **هسته‌ها و قوانین GEO (تأیید جدیدترین نسخه‌ها):** `sing-box 1.14.11-lx.61`، `Xray-core 26.12.22` و ۱۸ رول‌ست GEO `.srs` (`202612251149`).
- **تست‌ها و انتشار GitHub:** `tsc --noEmit` PASS، `npm run test:workflows` PASS، `cargo test --lib` **54 passed, 0 failed** (شامل تست‌های جدید `core_process`، `cache_file` + Relay/Failover `sing-box check` و استفاده مجدد از نصاب تأییدشده)؛ کامیت `58bea08`، تگ `v2.0.58`، [ریلیز v2.0.58](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.58)، `SecureVPN-v2.0.58-Setup.exe` (`49,597,903` بایت، SHA-256: `0c765bbbc534ade3cdc145afae3186c3c3b8be06ed011efadb55b22df6d45664`).

## Windows v2.0.57 & Android 1.1.26 (versionCode 31) — رفع ریشه‌ای کندی/گیرکردن Disconnect، اصلاح Relay XHTTP و آخرین هسته‌ها/GEO، 2026-12-26
- **رفع ریشه‌ای باگ قطع اتصال طولانی و گیرکردن روی `DISCONNECTING...` (ویندوز):**
  - حذف نگه‌داری قفل `vpn_state.lock().await` در طول حل DNS، اجرای `sing-box check`/`xray -test` و بالاآوردن هسته در [`commands.rs`](windows-app-tauri/src-tauri/src/commands.rs)؛ پس از هر مرحلهٔ غیرهمگام، تغییر `session` بررسی شده و در صورت لغو توسط کاربر، پردازش‌های میانی فوراً متوقف می‌شوند.
  - محدودکردن پاک‌سازی مسیرها و پردازش‌های OpenConnect (`route`/`netsh`/`taskkill openconnect.exe`) به زمانی که واقعاً OpenConnect فعال بوده باشد (`openconnect_active` و IP کش‌شده `openconnect_server_ip` در [`lib.rs`](windows-app-tauri/src-tauri/src/lib.rs)) و حذف کامل حل DNS همگام (`resolve_host_to_ip`) در مسیر `vpn_disconnect` — کاهش زمان قطع اتصال در پروفایل‌های V2Ray/sing-box/Xray از ۱۵–۴۵ ثانیه به زیر ۲۰۰ میلی‌ثانیه.
  - ایمن‌سازی `disconnect()` و اعمال زنده تنظیمات در [`VpnContext.tsx`](windows-app-tauri/src/context/VpnContext.tsx) با پاک‌سازی `pendingRouting` و `applyingRouting`، بلوک `finally` تضمینی برای خروج از وضعیت `disconnecting` و لغو فوری `applyingRouting` در صورت تغییر `connectFlowIdRef`؛ کاهش تایم‌اوت `resolve_hostname_to_ip` به `2500ms` در [`singbox.rs`](windows-app-tauri/src-tauri/src/singbox.rs) و افزودن تست رگرسیون Disconnect حین تغییر Relay در [`ping-workflow.test.tsx`](windows-app-tauri/tests/ping-workflow.test.tsx).
- **اصلاح Proxy Chaining / WARP Relay برای پروفایل‌های XHTTP (هر دو پلتفرم):**
  - انتقال `sockopt.dialerProxy = "chain-entry"` به داخل `xhttpSettings.extra.downloadSettings` در [`xray.rs`](windows-app-tauri/src-tauri/src/xray.rs) و [`XrayConfigGenerator.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/xray/XrayConfigGenerator.kt) و بررسی `extra_download_host` در برابر سرور ورودی زنجیره (`chainEntryProfile`) در [`commands.rs`](windows-app-tauri/src-tauri/src/commands.rs).
- **باندل جدیدترین هسته‌ها و رول‌های GEO (هر دو پلتفرم) + قانون دائمی پروژه:**
  - ارتقای **`sing-box-lx`** به آخرین نسخه رسمی **`1.14.11-lx.61`**:
    - ویندوز: [`sing-box.exe`](windows-app-tauri/resources/singbox/sing-box.exe) (تطبیق SHA-256 رسمی).
    - اندروید: بازسازی از سورس `v1.14.11-lx.61` با NDK r30 (`-R 16384`) در [`libbox.aar`](scratch/SecureVPN-Android-source/app/libs/libbox.aar) و [`libbox-provenance.json`](scratch/SecureVPN-Android-source/app/libs/libbox-provenance.json) با تأیید کامل هم‌ترازی 16KB روی هر ۴ ABI (`all_64bit_load_and_relro_aligned_16kb: true`).
  - تأیید جدیدترین نسخه **`Xray-core 26.12.22`** و ۱۸ رول‌ست باینری GEO/امنیتی **`.srs` (`202612251149`)** روی هر دو پلتفرم.
  - ایجاد قانون دائمی [`.agent/rules/2-fresh-cores-and-geo.md`](.agent/rules/2-fresh-cores-and-geo.md) جهت الزام بررسی و باندل آخرین هسته‌ها و GEO در تمام ریلیزهای آینده.
- **تست‌ها و انتشارها:**
  - **Windows `v2.0.57`:** `tsc --noEmit` PASS، `npm run test:workflows` PASS، `cargo test --lib` **51 passed, 0 failed** (روی `sing-box 1.14.11-lx.61`)؛ کامیت `7869731`، تگ `v2.0.57`، [ریلیز v2.0.57](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.57)، `SecureVPN-v2.0.57-Setup.exe` (`49,601,942` بایت، SHA-256: `040447ac550a294756310f7e77873fc0840831ead14b953ed78b0763d7b45dd1`).
  - **Android `1.1.26` (`versionCode 31`) — GitHub:** `:app:testDebugUnitTest`، `:app:testReleaseUnitTest`، `:app:lintVitalRelease`، `apksigner verify` و ممیزی 16KB (`all_64bit_load_and_relro_aligned_16kb: true`) پاس شدند؛ کامیت `8df7e1c`، تگ `v1.1.26`، [ریلیز v1.1.26](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.26):
    - `SecureVPN-1.1.26-arm64-v8a.apk` (`42,224,893` بایت، SHA-256: `8c995341866c27bb5947877011f06d7a3dceb20de6613401c5936599c5674062`)
    - `SecureVPN-1.1.26-armeabi-v7a.apk` (`43,297,369` بایت، SHA-256: `e62b82f3353c5da734e20c8f57ed60fd1a07fa68870fd05ce68650df208f4772`)
    - `SecureVPN-1.1.26-x86.apk` (`46,399,621` بایت، SHA-256: `a109a6c513834a285d31e35b080c3d175b9e6f3afac3c215e5085127aa6ecf93`)
    - `SecureVPN-1.1.26-x86_64.apk` (`45,116,425` بایت، SHA-256: `6b706f168b42c0bc4b53a6aca09b604efeb934fbc44d5be7bde20c9cef98b0e4`)
    - `SHA256SUMS.txt` (`381` بایت، SHA-256: `d0f65df711d0e32b5e3a952a5180223b670efbca884a5f2aab753a509ee82f82`)

## Windows v2.0.56 & Android 1.1.25 (versionCode 30) — تکمیل کامل فازهای ۲ تا ۶ + کلاینت بومی IKEv2، 2026-12-26
- **فاز ۲ — Failover هوشمند (`urltest`) و اتصال خودکار (هر دو پلتفرم):**
  - ساخت خودکار گروه `urltest` با تگ `proxy` روی حداکثر ۱۶ سرور هم‌اشتراک (`sing-box 1.14`، `interval: "3m"`، `tolerance: 50`، `interrupt_exist_connections: false`، با پشتیبانی از ترکیب WireGuard endpoints و سایر پروتکل‌ها و exclude کامل IP تمام سرورها) در [`singbox.rs`](windows-app-tauri/src-tauri/src/singbox.rs) و [`SingBoxConfigGenerator.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/singbox/SingBoxConfigGenerator.kt).
  - اتصال خودکار هنگام اجرا (`Auto-Connect`) در هر دو پلتفرم + اتصال خودکار پس از بوت دستگاه در اندروید ([`BootConnectReceiver.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/BootConnectReceiver.kt)).
- **فاز ۳ — ضدسانسور TLS Fragment و زنجیره‌سازی پروکسی / WARP Relay (هر دو پلتفرم):**
  - پیاده‌سازی بومی `tls.fragment` (`fragment_fallback_delay: "500ms"`، `record_fragment`) در `sing-box 1.14` و `streamSettings.finalmask.tcp` (`type: "fragment"`) در `Xray-core 26.12` ([`xray.rs`](windows-app-tauri/src-tauri/src/xray.rs)، [`XrayConfigGenerator.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/xray/XrayConfigGenerator.kt)).
  - زنجیره‌سازی چندمرحله‌ای (`detour: "chain-entry"` در sing-box و `sockopt.dialerProxy: "chain-entry"` در Xray) برای عبور خروج WARP/WireGuard یا سرور دوم از سرور ورودی.
- **فاز ۴ — هم‌ترازی شبکه پلتفرم‌ها + کلاینت بومی IKEv2 / IPsec:**
  - **ویندوز:**
    - **Dynamic WFP Kill Switch** ([`kill_switch.rs`](windows-app-tauri/src-tauri/src/kill_switch.rs)) با `FWPM_SESSION_FLAG_DYNAMIC` (مسدودسازی ترافیک غیر-VPN در سطح کرنل ویندوز، بازشدن خودکار اینترنت هنگام خروج یا کرش برنامه).
    - **Allow LAN (`0.0.0.0:<port>`)** با مدیریت خودکار قانون فایروال Private و نمایش IP شبکه محلی (`get_local_lan_ips`).
    - **Per-App Split Tunneling** در حالت‌های `Exclude` و `Include-only` (`process_name` / `process_path` با نگه‌داشتن `mixed-in` / `lan-in` روی `proxy`) + انتخابگر زنده برنامه‌های در حال اجرا (`list_running_apps`).
    - **کلاینت بومی Windows RAS IKEv2** ([`ikev2.rs`](windows-app-tauri/src-tauri/src/ikev2.rs)) با `Add-VpnConnection -TunnelType Ikev2 -AuthenticationMethod Eap`، تنظیمات رمزنگاری مدرن `AES256/SHA256/Group14/PFS2048`، `rasdial.exe`، مانیتور زنده ترافیک/وضعیت و پارسر/اشتراک‌گذاری `ikev2://`.
  - **اندروید:**
    - **دامنه‌ها و IPهای بایپس سفارشی** ([`BypassRouting.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/singbox/BypassRouting.kt)، [`SettingsScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/SettingsScreen.kt)) با اعمال زنده در لایه DNS و Route.
    - **کلاینت بومی Android 11+ IKEv2 / IPsec** ([`Ikev2Engine.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/ikev2/Ikev2Engine.kt)) مبتنی بر `android.net.VpnManager` و `Ikev2VpnProfile` با پشتیبانی از هر دو حالت **EAP-MSCHAPv2** و **PSK** و لینک `ikev2://`.
- **فاز ۵ — تاریخچه مصرف، QR آفلاین، Quick Settings Tile و بکاپ رمزنگاری‌شده `.svpn`:**
  - **تاریخچه مصرف حجم ویندوز** ([`usage_history.rs`](windows-app-tauri/src-tauri/src/usage_history.rs)، [`UsageScreen.tsx`](windows-app-tauri/src/screens/UsageScreen.tsx)) با نمودار ۱۴روزه و جمع امروز/۷روز/۳۰روز/کل.
  - **تولید آفلاین QR کد SVG** ([`qrCode.ts`](windows-app-tauri/src/utils/qrCode.ts)، [`QrModal.tsx`](windows-app-tauri/src/components/QrModal.tsx) با `<dialog>` بومی) و اسکن محلی تصویر QR (`BarcodeDetector`).
  - **Quick Settings Tile اندروید** ([`SecureVpnTileService.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/SecureVpnTileService.kt)) برای قطع و وصل تک‌ضربه‌ای از نوار اعلان.
  - **پشتیبان‌گیری رمزنگاری‌شده مشترک `.svpn` (`svpn-v1`)** با رمزنگاری `AES-256-GCM` + `PBKDF2-HMAC-SHA256` (۶۰۰٬۰۰۰ تکرار) کاملاً سازگار بین ویندوز ([`svpnBackup.ts`](windows-app-tauri/src/utils/svpnBackup.ts)) و اندروید ([`SvpnBackupCodec.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/data/SvpnBackupCodec.kt)).
- **فاز ۶ — دوزبانه کامل انگلیسی / فارسی + RTL:**
  - ویندوز: [`LanguageContext.tsx`](windows-app-tauri/src/context/LanguageContext.tsx) + [`translations.ts`](windows-app-tauri/src/i18n/translations.ts) با تغییر آنی `dir="rtl"` و استایل‌های RTL.
  - اندروید: [`AppStrings.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/i18n/AppStrings.kt) (`ProvideAppLanguage` + `LocalLayoutDirection.Rtl`) و فایل‌های منابع `values/strings.xml` + `values-fa/strings.xml`.
- **تست‌ها و انتشارها:**
  - **Windows `v2.0.56`:** `tsc --noEmit` PASS، `npm run test:workflows` PASS (فازهای ۱ تا ۶)، `cargo test --lib` **51 passed, 0 failed** (شامل تست زنده `sing-box.exe check` و `xray.exe run -test`)؛ کامیت `cb4b1fe`، تگ `v2.0.56`، [ریلیز v2.0.56](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.56)، `SecureVPN-v2.0.56-Setup.exe` (`49,566,305` بایت، SHA-256: `7a97afeb8faf1f4bf30a59e9b028c4c3b7548f9e724bf984adc8374543135a8a`).
  - **Android `1.1.25` (`versionCode 30`) — GitHub:** `:app:testDebugUnitTest`، `:app:testReleaseUnitTest` (شامل `Phase1ParserAndConfigTest`، `SvpnBackupCodecTest` و `XrayConfigGeneratorTest`)، `:app:lintVitalRelease`، `apksigner verify` و ممیزی 16KB (`all_64bit_load_and_relro_aligned_16kb: true`) پاس شدند؛ کامیت `81f5f56`، تگ `v1.1.25`، [ریلیز v1.1.25](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.25):
    - `SecureVPN-1.1.25-arm64-v8a.apk` (`43,491,801` بایت، SHA-256: `d708a0341bee7e5f1eeb23b4ffa1f640df705651ed42529c60ede41b6216295f`)
    - `SecureVPN-1.1.25-armeabi-v7a.apk` (`44,624,717` بایت، SHA-256: `c28b4afa13365efd0c37bf87e0d73be0b36ed17a5e40043fce0538c9cccc88af`)
    - `SecureVPN-1.1.25-x86.apk` (`47,722,405` بایت، SHA-256: `c21248129d1f0c874e04808732722c9d1ccd395275e62cd76784cf9f0dc0a5cf`)
    - `SecureVPN-1.1.25-x86_64.apk` (`46,434,281` بایت، SHA-256: `f3c6d77024fc361e39d393c0907e582553cfd08fd39e7b918d95be18cfdb5e2c`)
    - `SHA256SUMS.txt` (SHA-256: `0dc5d715c1c7ff2c41540d62c3be58120891adea0d592e1758e5d459aeeea820`)

## Windows v2.0.55 — قفل‌کردن انتخابگر VPN/Proxy هنگام اتصال و ایمن‌سازی Disconnect، 2026-12-25
- **قفل کامل تغییر حالت VPN / System Proxy در زمان اتصال ([`ConnectionModeSwitcher.tsx`](windows-app-tauri/src/components/ConnectionModeSwitcher.tsx)، [`VpnContext.tsx`](windows-app-tauri/src/context/VpnContext.tsx)، [`theme.css`](windows-app-tauri/src/styles/theme.css)):**
  - دکمه‌های `VPN` و `Proxy` در هر دو محل (سایدبار چپ و صفحه اصلی) هنگام `connected`، `connecting` و `disconnecting` به‌طور کامل غیرفعال (`disabled`) می‌شوند و تنها پس از `disconnected` قابل تغییر هستند؛ همچنین در `updateSettings` تغییر `connectionMode` هنگام متصل‌بودن مسدود شده و از `routingKeys` حذف گردید تا هرگز hot-swap زنده باعث خطای قطع اتصال نشود.
- **حذف Race Condition در قطع اتصال ([`commands.rs`](windows-app-tauri/src-tauri/src/commands.rs)):**
  - افزایش `state.session` به ابتدای `vpn_disconnect` (پیش از `kill_active_pids`) منتقل شد تا مانیتور خروج هسته هرگز با قطع عمدی کاربر تداخل نکند.
- **تست‌ها و انتشار GitHub:** `tsc --noEmit`، `npm run test:workflows` (شامل تست قفل‌بودن انتخابگر در حالت متصل و بازشدن پس از قطع)، `cargo test --lib` (**45 passed, 0 failed**) و `tauri build --bundles nsis` پاس شدند؛ کامیت `d5685492d8147efccd7fba047b26949fb6e1f32a` با تگ `v2.0.55` پوش شد و نصاب `SecureVPN-v2.0.55-Setup.exe` (`49,430,585` بایت، SHA-256: `6a85afa0379b5123a94cab2193a5315a6228508ab8f5e84d8c804ba0b26b98ca`) در [ریلیز v2.0.55](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.55) منتشر شد.

## Windows v2.0.54 & Android 1.1.24 (versionCode 29) — فاز ۱: پروتکل‌های مدرن (Hysteria2 mport، TUIC v5، AnyTLS، WireGuard)، پارسر چندفرمته سابسکریپشن و مسدودسازی تبلیغات/بدافزار، 2026-12-25
- **پروتکل‌های مدرن و استانداردهای رسمی روی هر دو پلتفرم (`sing-box 1.14.10-lx.60` و `Xray-core 26.12.22`):**
  - **Hysteria 2 پیشرفته:** پشتیبانی از هر دو پیشوند `hy2://` و `hysteria2://`، پرش پورت UDP (`mport` -> `server_ports` + `hop_interval: "30s"`)، `pinSHA256` (`certificate_public_key_sha256`)، `obfs` (`salamander` / `gecko`) و `ech`.
  - **TUIC v5 (`tuic://`):** `uuid` + `password`، `congestion_control` (`bbr`/`cubic`/`new_reno`)، `udp_relay_mode` (`native`/`quic`)، `zero_rtt_handshake`، `heartbeat` و `alpn: ["h3"]` (بدون uTLS).
  - **AnyTLS (`anytls://`):** `password`، `idle_session_check_interval`، `idle_session_timeout`، `min_idle_session` و TLS + uTLS.
  - **WireGuard / Cloudflare WARP:** پشتیبانی از URIهای `wireguard://` و `wg://` و ایمپورت مستقیم فایل استاندارد `.conf` (`[Interface]`/`[Peer]`) با فیلد ۳بایتی `reserved` برای WARP؛ تولید در `endpoints` سطح اول `sing-box 1.14` (`system: false`) و `protocol: "wireguard"` (`noKernelTun: true`) در `Xray-core 26.12` (با حل DNS در `app-probe` اندروید برای L3 endpointها و تست پینگ `SingBoxDelayTester`).
- **پارسر چندفرمته سابسکریپشن و کلیپ‌بورد (بدون وابستگی خارجی):**
  - تشخیص و پارس خودکار لیست URI ساده/Base64، کانفیگ JSON `sing-box` (`outbounds` + `endpoints`)، اشتراک YAML کلش/میهومو (`proxies:` در هر دو قالب flow و block) و فایل WireGuard `.conf` در [`linkParser.ts`](windows-app-tauri/src/utils/linkParser.ts) و [`V2RayLinkParser.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/data/V2RayLinkParser.kt).
- **مسدودسازی بومی تبلیغات و بدافزار/فیشینگ با ۱۸ رول‌ست باینری `.srs` (اسنپ‌شات `202612251149`):**
  - افزودن ۶ رول‌ست جدید از `chocolate4u/Iran-sing-box-rules` (`geosite-category-ads-all`، `geosite-category-ads-ir`، `geoip-ad`، `geosite-cryptominers`، `geoip-malware`، `geoip-phishing`) در کنار ۱۲ رول‌ست ایران در هر دو پلتفرم ([`rules_updater.rs`](windows-app-tauri/src-tauri/src/rules_updater.rs) و [`IranRulesManager.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/singbox/IranRulesManager.kt)).
  - کلیدهای **Block Ads & Trackers** و **Block Malware & Phishing** در Settings هر دو پلتفرم با استفاده از `action: "reject"` در هر دو لایه `dns.rules` و `route.rules`، اعمال زنده بدون نیاز به قطع اتصال، و بارگذاری انتخابی رول‌ست‌ها در حافظه (RAM) تنها برای دسته‌های فعال.
- **تست‌ها و انتشارها:**
  - **Windows `v2.0.54`:** کامیت `8621849`، تگ `v2.0.54`، [ریلیز v2.0.54](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.54)، `SecureVPN-v2.0.54-Setup.exe` (`49,418,845` بایت، SHA-256: `45ebfae62071a06e12e687965d10d454d20c45112a1b550b6c9e39a4be9d8370`). تمام تست‌های `sing-box.exe check` و `xray.exe run -test` روی پروتکل‌های جدید و AdBlock بدون هشدار پاس شدند.
  - **Android `1.1.24` (`versionCode 29`) — GitHub:** `:app:testDebugUnitTest`، `:app:testReleaseUnitTest` (شامل `Phase1ParserAndConfigTest`، `BypassRoutingTest`، `IranRulesManagerTest` و `XrayConfigGeneratorTest`)، `:app:lintVitalRelease`، `apksigner verify` و ممیزی 16KB (`all_64bit_load_and_relro_aligned_16kb: true`) پاس شدند؛ کامیت `e0368532615b188135569ea5ff30ddcda635f243` با تگ `v1.1.24` در [ریلیز v1.1.24](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.24) منتشر شد:
    - `SecureVPN-1.1.24-arm64-v8a.apk` (`43,458,401` بایت، SHA-256: `17537b27e90147dfcdfd804507666a9e6685c8fc1a8e629569f607b360530b2f`)
    - `SecureVPN-1.1.24-armeabi-v7a.apk` (`44,591,317` بایت، SHA-256: `9da02c58269a433a50e7458283b5d16975455880b3f29876f4109601f98c8c2d`)
    - `SecureVPN-1.1.24-x86.apk` (`47,689,005` بایت، SHA-256: `3d91492dc2fe56e0ee5ad2d6183344a5c6e747e9fec08dfa70fcbcaf8582b006`)
    - `SecureVPN-1.1.24-x86_64.apk` (`46,400,881` بایت، SHA-256: `d04ba7540c984112f67f696de1d25c9df5ca571eb5c20c231b6116248f6321dc`)
    - `SHA256SUMS.txt` (`381` بایت، SHA-256: `f9adef3af187279dd77c27548313c155cbedc1ff7e4bdbf57b6461f4abc6b368`)
  - **Android `1.1.24` (`versionCode 29`) — Google Play Internal Testing AAB:** باندل `SecureVPN-Play-1.1.24/SecureVPN-1.1.24-play.aab` (`164,193,938` بایت، SHA-256: `3b1462916f1fb9a77e134c9ff8deca2bf64d7b8ee99b7fee1c02d405e1f5dd78`، ساخته‌شده با `-PplayInternalBuild=true` و تأییدشده با `jarsigner -verify` و ممیزی 16KB) آماده آپلود در ترک Internal Testing گوگل‌پلی است.

## Windows v2.0.53 — انتخابگر هماهنگ حالت VPN / System Proxy (سبک v2rayN) با بازگردانی خودکار تنظیمات ویندوز و بهبود شفافیت آپدیتر، 2026-12-25
- **مدیریت System Proxy ویندوز با پشتیبان‌گیری و بازگردانی تضمینی ([`system_proxy.rs`](windows-app-tauri/src-tauri/src/system_proxy.rs)، [`lib.rs`](windows-app-tauri/src-tauri/src/lib.rs)، [`commands.rs`](windows-app-tauri/src-tauri/src/commands.rs)):**
  - پیش از فعال‌سازی `127.0.0.1:2080` روی WinINet (`INTERNET_OPTION_PER_CONNECTION_OPTION`)، تنظیمات دقیق قبلی ویندوز (`flags`، `ProxyServer`، `ProxyOverride` و `AutoConfigUrl`) هم در حافظه و هم روی دیسک (`%LOCALAPPDATA%\SecureVPN\system-proxy-backup.json`) ذخیره می‌شود و سپس با فلاش فوری `[95, 39, 37]` اعمال می‌گردد.
  - در تمامی مسیرهای قطع/خروج — شامل **Disconnect**، زدن **ضربدر پنجره (X)**، **Alt+F4**، **Tray Quit**، کرش هسته، تغییر حالت به VPN و حتی بازیابی پس از کرش در اجرای بعدی — تنظیمات قبلی ویندوز عیناً بازگردانده شده و هسته‌های فعال نیز هم‌زمان متوقف می‌شوند.
- **پشتیبانی کامل حالت System Proxy در هر دو هسته ([`singbox.rs`](windows-app-tauri/src-tauri/src/singbox.rs)، [`commands.rs`](windows-app-tauri/src-tauri/src/commands.rs)، [`state.rs`](windows-app-tauri/src-tauri/src/state.rs)):**
  - در حالت `connectionMode = "proxy"`، ورودی `tun-in` و فایروال IPv6 حذف شده و تنها `mixed-in` (HTTP+SOCKS5 روی `127.0.0.1:2080`) بالا می‌آید؛ پشتیبانی از هر دو هسته `sing-box` و `Xray-core`، روتینگ دقیق ۳ لایه ایران و دامنه‌ها/IPهای سفارشی، آمار زنده Clash API، پینگ ۵ ثانیه‌ای و تشخیص Public IP/پرچم کشور (از طریق پروکسی `127.0.0.1:2080`) کامل حفظ شده است. پروفایل‌های OpenConnect به‌طور خودکار در حالت VPN (TUN) متصل می‌شوند.
- **انتخابگر هماهنگ VPN / Proxy در سایدبار و صفحه اصلی ([`ConnectionModeSwitcher.tsx`](windows-app-tauri/src/components/ConnectionModeSwitcher.tsx)، [`SidebarConnectButton.tsx`](windows-app-tauri/src/components/SidebarConnectButton.tsx)، [`HomeScreen.tsx`](windows-app-tauri/src/screens/HomeScreen.tsx)، [`VpnContext.tsx`](windows-app-tauri/src/context/VpnContext.tsx)، [`theme.css`](windows-app-tauri/src/styles/theme.css)):**
  - کلید دوحالته **VPN | Proxy** در هر دو بخش سایدبار چپ (بالای دکمه اتصال سریع) و صفحه اصلی با همگام‌سازی آنی، تغییر زنده هنگام متصل‌بودن و نمایش آدرس `System Proxy: 127.0.0.1:2080` در ردیف وضعیت.
- **بهبود شفافیت آپدیتر ([`UpdateButton.tsx`](windows-app-tauri/src/components/UpdateButton.tsx)، [`updater.rs`](windows-app-tauri/src-tauri/src/updater.rs)):**
  - نمایش دقیق شماره نسخه روی دکمه آپدیت سایدبار (`Update vX.Y.Z`)، ارسال `Cache-Control: no-cache` در درخواست GitHub و پاک‌سازی نصاب‌های قدیمی از `%TEMP%\SecureVPN-updates\`.
- **تست‌ها و انتشار GitHub:** `npx tsc --noEmit`، `npm run test:workflows` (شامل تست همگام‌سازی انتخابگر VPN/Proxy و تغییر زنده)، `cargo test --lib` (**44 passed, 0 failed** شامل تست زنده `sing-box check` برای حالت System Proxy در هر دو هسته و تست‌های پشتیبان‌گیری/بازگردانی `system_proxy`) و `tauri build --bundles nsis` پاس شدند؛ کامیت `d893513977fc7782497a24526e8f64d528053020` با تگ `v2.0.53` پوش شد و نصاب `SecureVPN-v2.0.53-Setup.exe` (`48,492,032` بایت، SHA-256: `431a9baa3c25752c597574531c9e504ff7794c15a449b0a16d7e2c7163db66cf`) در [ریلیز v2.0.53](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.53) منتشر شد.

## Windows v2.0.52 & Android 1.1.23 (versionCode 28) — روتینگ دقیق ۳ لایه ایران با قوانین قابل آپدیت `.srs`، پینگ خودکار ۵ ثانیه‌ای و چیدمان جدید تنظیمات، 2026-12-24
- **روتینگ دقیق ۳ لایه ایران (`sing-box 1.14.10-lx.60`) بدون بایپس کور `.ir`:**
  - جایگزینی بایپس سراسری `.ir` با معماری ۳ لایه در هر دو پلتفرم ([`singbox.rs`](windows-app-tauri/src-tauri/src/singbox.rs)، [`BypassRouting.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/singbox/BypassRouting.kt)، [`SingBoxConfigGenerator.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/singbox/SingBoxConfigGenerator.kt)):
    - **لایه ۱ (سایت‌های حیاتی دولتی، بانکی، پرداخت، بورس و بیمه):** `geosite-category-gov-ir`، `bank-ir`، `payment-ir`، `bourse-ir`، `insurance-ir` به‌علاوه `.gov.ir` و `.shaparak.ir` همیشه مستقیم (Real IP از `direct-dns` و route به `direct`).
    - **لایه ۲ (ارزیابی هوشمند DNS برای `.ir` و دامنهٔ ایران):** استفاده از `action: "evaluate"` روی `geosite-category-ir` با `direct-dns` (تایم‌اوت ۲ ثانیه) و `action: "respond"` با `match_response: true` تنها زمانی که IP پاسخ در رنج عمومی ایران یا CDNهای داخلی (ArvanCloud، DerakCloud، ParsPack، IranServer) باشد و IP خصوصی یا تزریقی سانسور (`10.10.34.x` از `geoip-irgfw-other-injected-ips`) نباشد؛ در غیر این صورت (دامنه‌های `.ir` با میزبانی خارج یا DNS مسموم) به‌طور خودکار از `proxy-dns` / `fakeip` و تونل VPN عبور می‌کند.
    - **لایه ۳ (مسیریابی مبتنی بر IP تأییدشده):** پس از `resolve`، تنها ترافیک دارای IP ایران/CDN داخلی به `direct` می‌رود و هیچ قانون `domain_suffix: [".ir"] -> direct` یا `geosite-category-ir -> direct` وجود ندارد.
- **باندل و آپدیت درون‌برنامه‌ای ۱۲ فایل باینری `.srs` (`chocolate4u/Iran-sing-box-rules`، اسنپ‌شات `202612231152`):**
  - بک‌اند ویندوز در [`rules_updater.rs`](windows-app-tauri/src-tauri/src/rules_updater.rs) و کارت UI در [`IranRulesPanel.tsx`](windows-app-tauri/src/components/IranRulesPanel.tsx) (بررسی خودکار/دستی، دانلود با fallback آینه `cdn.jsdelivr.net`، اعتبارسنجی هدر `SRS` و `sing-box check`، جایگزینی اتمیک در `%LOCALAPPDATA%\SecureVPN\rules\`).
  - مدیریت اندروید در [`IranRulesManager.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/singbox/IranRulesManager.kt) و کارت `IranRoutingRulesInlineCard` در [`SettingsScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/SettingsScreen.kt) (استخراج ۱۲ فایل از `assets/rules/` به `files/rules/`، دانلود از GitHub/jsDelivr، اعتبارسنجی `SRS`، جایگزینی اتمیک و ریلود زندهٔ روتینگ در صورت فعال‌بودن VPN).
- **پینگ زنده خودکار هر ۵ ثانیه به‌صورت پیش‌فرض و جابه‌جایی تنظیمات بایپس ایران:**
  - **ویندوز:** پیش‌فرض `latencyTestMode` در [`HomeScreen.tsx`](windows-app-tauri/src/screens/HomeScreen.tsx) به `'5s'` تغییر یافت (با ذخیره‌سازی در `localStorage` و باز بودن دکمه دستی `Test`) و **Bypass Iranian Websites & Local LAN** + `<IranRulesPanel />` در [`SettingsScreen.tsx`](windows-app-tauri/src/screens/SettingsScreen.tsx) دقیقاً بالای **TCP No Delay** قرار گرفت.
  - **اندروید:** حلقهٔ پینگ زنده ۵ ثانیه‌ای foreground-aware در [`VpnViewModel.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/viewmodel/VpnViewModel.kt) (در پس‌زمینه/خاموشی صفحه متوقف می‌شود تا مصرف باتری صفر باشد) با برچسب `Live Ping` در [`HomeScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/HomeScreen.kt)، و انتقال **Bypass Iran Routes** + **Iran Routing Rules** + **Bypass LAN** به ابتدای بخش **Connection** (بالاتر از Split Tunneling و TCP No Delay).
- **تست‌ها و انتشارها:**
  - **Windows `v2.0.52`:** `tsc --noEmit`، `npm run test:workflows`، `cargo test --lib` (`41 passed, 0 failed`) و `tauri build --bundles nsis` پاس شدند؛ کامیت `9c18564` با تگ `v2.0.52` پوش شد و `SecureVPN-v2.0.52-Setup.exe` (`48,465,053` بایت، SHA-256: `e204e4edf35f176a97a85e1559ac748cfaa5db7f6dcbcd4a91c3fadd0f8d22be`) در [ریلیز v2.0.52](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.52) منتشر شد.
  - **Android `1.1.23` (`versionCode 28`) — GitHub:** `:app:testDebugUnitTest`، `:app:testReleaseUnitTest` (شامل `BypassRoutingTest` و `IranRulesManagerTest`)، `:app:lintVitalRelease`، تست زنده `sing-box 1.14.10-lx.60 check` در هر دو حالت Real-IP و FakeIP، `apksigner verify` و `audit-bundle-native.py` (`all_64bit_load_and_relro_aligned_16kb: true`) پاس شدند؛ کامیت `75d1844238a7bea00abf047c657ccb33097532ee` با تگ `v1.1.23` پوش و در [ریلیز v1.1.23](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.23) منتشر شد:
    - `SecureVPN-1.1.23-arm64-v8a.apk` (`42,505,597` بایت، SHA-256: `7731dfe19981a79145744eed8c97cf5f10188a1cee997c982b587bc4c4c7975a`)
    - `SecureVPN-1.1.23-armeabi-v7a.apk` (`43,638,513` بایت، SHA-256: `d32adbb1b0bc966c268cd5d1fc9db152ed25598dfaec45750cc470765ea59dfd`)
    - `SecureVPN-1.1.23-x86.apk` (`46,736,201` بایت، SHA-256: `010479a11a6e78695d5ac1cd447aaec0761b419275234e49f16e8abe5c3faf6c`)
    - `SecureVPN-1.1.23-x86_64.apk` (`45,448,077` بایت، SHA-256: `9bad3111e0ad8adda37e8162d9f798edb298d51bf2bedce76cdc189be91bb5bd`)
    - `SHA256SUMS.txt` (`381` بایت، SHA-256: `9943e6d99f1b4fbfd42a27e4f8f47f50584877762c93efe28cde579b42aae801`)
  - **Android `1.1.23` (`versionCode 28`) — Google Play Internal Testing:** باندل `SecureVPN-Play-1.1.23/SecureVPN-1.1.23-play.aab` (`163,195,150` بایت، SHA-256: `70e5ff21756cb9dea96d5c1303c6bb32cba86789745e50ccdc0e070e3583ed03`، ساخته‌شده با `-PplayInternalBuild=true` و تأییدشده با `jarsigner -verify` و ممیزی 16KB) روی ترک **Internal testing** (`4700834480954648397`) آپلود و منتشر شد (`28 (1.1.23) · Available to internal testers`، لینک: `https://play.google.com/apps/internaltest/4700834480954648397`).

## Android 1.1.22 (versionCode 27) — اصلاح لوپ پیوستهٔ انیمیشن حالت متصل بدون پرش، 2026-12-23
- بازطراحی `ConnectedCometSparkles` در [`ConnectionButton.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/components/ConnectionButton.kt) به‌طوری که هر ذرهٔ ستاره دنباله‌دار روی چرخهٔ مستقل `infiniteRepeatable` با `StartOffsetType.FastForward` و محوشدن نرم smoothstep در ابتدا و انتها حرکت کند و پرش ~۳ ثانیه‌ای ناشی از ریست ساعت سراسری کاملاً حذف شود.
- `:app:testDebugUnitTest`، `:app:testReleaseUnitTest`، `:app:lintVitalRelease`، `apksigner verify` و `audit-bundle-native.py` (`all_64bit_load_and_relro_aligned_16kb: true`) روی هر ۴ APK پاس شدند. کامیت `3663431149f47b02a0d0c3cd40a82e235196caf4` با تگ `v1.1.22` پوش و [ریلیز عمومی v1.1.22](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.22) منتشر شد:
  - `SecureVPN-1.1.22-arm64-v8a.apk` (`42,247,913` بایت، SHA-256: `069c372174bc2acbdc254c719e4d92aaba738ef0fcf570b385c7ec143db2da07`)
  - `SecureVPN-1.1.22-armeabi-v7a.apk` (`43,380,829` بایت، SHA-256: `1fd5fc14a0f419470a1ba2a9564121ce1203dd389e6a9d80f05991240621afd4`)
  - `SecureVPN-1.1.22-x86.apk` (`46,478,517` بایت، SHA-256: `46aff6ca5cc28f4ee3a21809ace1da37c17d4d35436f6d00fdd7d50e98806590`)
  - `SecureVPN-1.1.22-x86_64.apk` (`45,190,393` بایت، SHA-256: `e330f366db8266195c2b30b1b3ad910f9ade0f4a73ddf5644cc29be67cfb4a1f`)
  - `SHA256SUMS.txt` (`381` بایت، SHA-256: `66c9b7a941aaced18f7ccd589e4889324ff9d46949c0f3dc407e42253eb351f9`)

## Android 1.1.21 (versionCode 26) — آخرین هسته‌های دوگانه (`sing-box 1.14.10-lx.60` + `Xray-core 26.12.22`)، بخش `Core Updates`، دکمه اتصال کشویی و پرچم‌های دایره‌ای، 2026-12-23
- **ارتقای هر دو هسته بومی با هم‌ترازی کامل 16KB در هر ۴ ABI (`arm64-v8a`، `armeabi-v7a`، `x86`، `x86_64`):**
  - بازساخت **`libbox.aar`** از سورس **`Leadaxe/sing-box-lx v1.14.10-lx.60`** (با هر ۵ ساب‌ماژول و NDK r30، `101,534,047` بایت، SHA-256: `1822aacb663ef1f85696cf592b6a9ef2e374c66361707de2f7124a97fee86924`، [`libbox-provenance.json`](scratch/SecureVPN-Android-source/app/libs/libbox-provenance.json)).
  - بازساخت **`libxray.so`** از سورس **`XTLS/Xray-core v26.12.22`** همراه با `xray-android-protect.go` (`SCM_RIGHTS` برای `VpnService.protect`) در هر ۴ ABI ([`xray-provenance.json`](scratch/SecureVPN-Android-source/app/libs/xray-provenance.json)) و مهاجرت [`XrayConfigGenerator.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/xray/XrayConfigGenerator.kt) (`VLESS`، `VMess`، `Trojan`، `Shadowsocks`) به قالب جدید flat `settings` موردنیاز Xray `26.12+`.
- **بخش `Core Updates` در Settings ([`CoreUpdateChecker.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/update/CoreUpdateChecker.kt)، [`SettingsScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/SettingsScreen.kt)):**
  - بررسی خودکار و دستی (`Check Core Updates`) آخرین نسخه‌های رسمی `Leadaxe/sing-box-lx` و `XTLS/Xray-core`، مقایسه دقیق نسخه‌های SemVer+suffix و CalVer، بررسی هم‌زمان ریلیز جدید اپ و ارائه دکمه نصب مستقیم APK امضاشده (با توجه به محدودیت امنیتی W^X اندروید 10+ و `targetSdk 36` که اجرای باینری بومی دانلودشده خارج از APK را مسدود می‌کند).
- **UI اتصال کشویی و پرچم‌های دایره‌ای ([`ConnectionButton.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/components/ConnectionButton.kt)، [`CountryFlag.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/components/CountryFlag.kt)، [`ProfileCard.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/components/ProfileCard.kt)، [`HomeScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/HomeScreen.kt)):**
  - جایگزینی دکمه اتصال با سوییچ کپسولی کشویی (پشتیبانی از لمس، کشیدن افقی و D-Pad تلویزیون اندروید) همراه با گرادینت آبی-بنفش، گوی سفید نورانی و افکت ذرات ستاره دنباله‌دار در حالت متصل.
  - افزودن پرچم‌های دایره‌ای وکتوری (بیش از ۴۵ کشور) و `CountryFlagParser` هوشمند (`DE2`، `FR2`، `NL2`، `Frankfurt`، `United-Kingdom`، نام‌های فارسی) با حذف ایموجی پرچم تکراری کنار پرچم دایره‌ای.
- **تست‌ها، ممیزی 16KB و انتشار GitHub:** `:app:testDebugUnitTest`، `:app:testReleaseUnitTest` (شامل [`CoreUpdateAndFlagTest.kt`](scratch/SecureVPN-Android-source/app/src/test/java/com/vpnapp/update/CoreUpdateAndFlagTest.kt) و [`XrayConfigGeneratorTest.kt`](scratch/SecureVPN-Android-source/app/src/test/java/com/vpnapp/vpn/xray/XrayConfigGeneratorTest.kt))، `:app:lintVitalRelease`، `apksigner verify` و `audit-bundle-native.py` (`all_64bit_load_and_relro_aligned_16kb: true`) روی هر ۴ APK پاس شدند. کامیت `7020724cb1e55381e14d75f751ebec5dd757f6c7` با تگ `v1.1.21` روی `morezaGeek/SecureVPN-Android` پوش و [ریلیز عمومی v1.1.21](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.21) منتشر شد:
  - `SecureVPN-1.1.21-arm64-v8a.apk` (`42,247,333` بایت، SHA-256: `e74ea1cb7a9d576878a0e12e56e01028548f0e6e8c7b1eaaf91e0deb84bd1878`)
  - `SecureVPN-1.1.21-armeabi-v7a.apk` (`43,380,249` بایت، SHA-256: `b8ee3930f1ba0a051f48de11b004789bb81db886dec6ff1aba84e57150e7441b`)
  - `SecureVPN-1.1.21-x86.apk` (`46,477,937` بایت، SHA-256: `b536af844a11fe0cd76f2d3d857bfa5b12e81d8d80a2f5bbf6cefae75be8150b`)
  - `SecureVPN-1.1.21-x86_64.apk` (`45,189,813` بایت، SHA-256: `569d528c5108d0b8694e3039f3b8f19cd1066ad0edcc0ce34463fca50b1de0c4`)
  - `SHA256SUMS.txt` (`381` بایت، SHA-256: `fcfe7ba0603caf160a7c61ee448d27e27b92f81527b9ba5c64039eb78cbdb04c`)

## Windows v2.0.51 — پرچم‌های دایره‌ای و مفسر هوشمند کشور، دکمه اتصال کشویی با افکت متصل، و ارتقای هسته‌ها به `sing-box 1.14.10-lx.60` و `Xray-core 26.12.22`، 2026-12-23
- **پرچم‌های دایره‌ای بزرگ و مفسر هوشمند نام کشور ([`flags.ts`](windows-app-tauri/src/utils/flags.ts)، [`Flags.tsx`](windows-app-tauri/src/components/Flags.tsx)، [`ProfileListCard.tsx`](windows-app-tauri/src/components/ProfileListCard.tsx)، [`ProfilePicker.tsx`](windows-app-tauri/src/components/ProfilePicker.tsx)، [`HomeScreen.tsx`](windows-app-tauri/src/screens/HomeScreen.tsx)، [`SidebarConnectButton.tsx`](windows-app-tauri/src/components/SidebarConnectButton.tsx)):**
  - پیاده‌سازی `detectCountryCode` و `stripFlagEmojis` برای تشخیص خودکار کد کشور از ایموجی پرچم (`🇩🇪 DE2`)، کدهای شماره‌دار (`DE2`، `FR2`، `NL2`، `UK-1`)، نام کشور/شهر/منطقه (`Frankfurt am Main, Hesse, DE`، `United-Kingdom`، `Netherlands` و نام‌های فارسی) و پیشوند دامنه، همراه با حذف ایموجی تکراری کنار پرچم SVG در ویندوز.
  - ارتقای تمامی پرچم‌ها به بج‌های دایره‌ای بزرگ SVG (بیش از ۵۵ کشور) در لیست پروفایل‌ها (`34px` با حفظ پرچم در حالت انتخاب‌شده و نمایش تیک گوشه)، منوی انتخاب پروفایل (`24px`)، کارت Location و جزئیات صفحه اصلی (`34px` و `20px`) و سایدبار (`16px`).
- **دکمه اتصال کشویی (Sliding Pill Toggle) با افکت شهاب‌سنگ/ستاره دنباله‌دار ([`HomeScreen.tsx`](windows-app-tauri/src/screens/HomeScreen.tsx)، [`theme.css`](windows-app-tauri/src/styles/theme.css)):**
  - جایگزینی دکمه پاور صفحه اصلی با سوییچ کپسولی کشویی با پشتیبانی از کلیک، درگ افقی با ماوس/تاچ و کیبورد، همگام با دکمه اتصال سریع سایدبار.
  - حالت متصل با گرادینت آبی-بنفش درخشان، دستگیره دایره‌ای سفید نورانی و ذرات ستاره دنباله‌دار متحرک روی GPU (با رعایت `prefers-reduced-motion`).
- **باندل آخرین نسخه هر دو هسته و سازگاری کامل با Xray `26.12.22` ([`xray.rs`](windows-app-tauri/src-tauri/src/xray.rs)، [`CoreUpdatesPanel.tsx`](windows-app-tauri/src/components/CoreUpdatesPanel.tsx)، [`SettingsScreen.tsx`](windows-app-tauri/src/screens/SettingsScreen.tsx)):**
  - **`sing-box v1.14.10-lx.60`** (`Leadaxe/sing-box-lx`، Windows amd64، SHA-256: `9b1f56877db5c05b67687180cd06b13c91e1545176fe4e4e2f1445468f1e9fcc`).
  - **`Xray-core v26.12.22`** (`XTLS/Xray-core`، Windows amd64، SHA-256: `ae822a90c80378365c4656b6606b3f226d36aa7cd4c1255c37fb8f031fcab3eb`) و مهاجرت کانفیگ‌های outbound پروتکل‌های `VLESS`، `VMess`، `Trojan` و `Shadowsocks` از `vnext`/`servers` حذف‌شده در Xray 26.12 به قالب جدید flat `settings` (تأییدشده با تست زنده `xray.exe run -test`).
- **تست‌ها و انتشار GitHub:** `npx tsc --noEmit`، `npm run test:workflows` (شامل تست‌های جدید مفسر کشور، پرچم دایره‌ای و سوییچ کشویی)، `cargo test --lib` (`37 passed, 0 failed`) و `tauri build --bundles nsis` پاس شدند؛ کامیت `ac018dae847a121e290b7d6384573b95eae41564` با تگ `v2.0.51` پوش شد و نصاب `SecureVPN-v2.0.51-Setup.exe` (`48,177,680` بایت، SHA-256: `fedddd0c9c1430a9449e5dff163baa1be1688b371b432cfe2100f5279c07aaf5`) در [ریلیز عمومی v2.0.51](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.51) منتشر شد.

## Windows v2.0.50 — رفع تکرار کارت `Core Updates` در Settings، 2026-12-21
- حذف `<CoreUpdatesPanel />` تکراری زیر `Buffer Size` در [`SettingsScreen.tsx`](windows-app-tauri/src/screens/SettingsScreen.tsx) و افزودن assertion رگرسیون (`length === 1`) در [`ping-workflow.test.tsx`](windows-app-tauri/tests/ping-workflow.test.tsx).
- `cargo test --lib` (`37 passed`)، `tsc --noEmit`، `npm run test:workflows` و `tauri build --bundles nsis` پاس شدند؛ کامیت `5d211e57268786b86b4ae5a9756de10b0f4308a2` با تگ `v2.0.50` پوش شد و نصاب `SecureVPN-v2.0.50-Setup.exe` (`47,740,225` بایت، SHA-256: `214d7421db13b2859479fd902cab301928abf93e160f7443df2105ab20758c0e`) در [ریلیز عمومی v2.0.50](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.50) منتشر شد.

## Windows v2.0.49 — به‌روزرسان مستقل هسته‌های `sing-box` و `Xray-core` با بررسی خودکار و دستی، 2026-12-21
- **بک‌اند Rust ([`core_updater.rs`](windows-app-tauri/src-tauri/src/core_updater.rs)، [`lib.rs`](windows-app-tauri/src-tauri/src/lib.rs)، [`commands.rs`](windows-app-tauri/src-tauri/src/commands.rs)، [`Cargo.toml`](windows-app-tauri/src-tauri/Cargo.toml)):**
  - افزودن دستورهای `core_check_updates` و `core_install_update` برای بررسی موازی آخرین ریلیز رسمی `Leadaxe/sing-box-lx` (`sing-box-<ver>-windows-amd64.zip`) و `XTLS/Xray-core` (`Xray-windows-64.zip`) با نادیده‌گرفتن draft/prerelease/alpha/beta/rc و مقایسه دقیق نسخه‌های SemVer+suffix (`1.14.9-lx.55` vs `1.14.10-lx.59`) و CalVer (`26.02.06` vs `26.11.9`).
  - دانلود موازی ۴‌رشته‌ای از طریق `update_transfer::download` حتی هنگام متصل‌بودن VPN (با محدودیت سخت‌گیرانهٔ ریدایرکت روی هاست‌های رسمی GitHub)، تأیید دقیق حجم و SHA-256 (از فیلد `digest` گیتهاب با fallback روی فایل‌های رسمی `SHA256SUMS` و `Xray-windows-64.zip.dgst`)، استخراج امن تنها فایل اجرایی هدف (`sing-box.exe` / `xray.exe`) با crate `zip`، اجرای تست سلامت `<core> version` پیش از دست‌زدن به هستهٔ فعلی، توقف پینگ‌ها و قطع تمیز VPN در صورت اتصال، و جایگزینی اتمیک فایل (بدون UI رول‌بک طبق درخواست کاربر).
- **رابط کاربری و بررسی خودکار ([`UpdateContext.tsx`](windows-app-tauri/src/context/UpdateContext.tsx)، [`CoreUpdatesPanel.tsx`](windows-app-tauri/src/components/CoreUpdatesPanel.tsx)، [`SettingsScreen.tsx`](windows-app-tauri/src/screens/SettingsScreen.tsx)، [`App.tsx`](windows-app-tauri/src/App.tsx)، [`theme.css`](windows-app-tauri/src/styles/theme.css)):**
  - بررسی خودکار نسخهٔ هسته‌ها در استارت برنامه، هر ۶ ساعت یک‌بار و هنگام بازگشت فوکوس (بعد از ۱ ساعت)، با نمایش نقطهٔ اعلان سبز روی تب **Settings** در سایدبار هنگام وجود آپدیت هسته.
  - افزودن کارت **Core Updates** در Settings → Connection شامل دکمهٔ **Check Core Updates**، نمایش نسخهٔ فعلی هر هسته، دکمهٔ **Update to …** برای هر هسته، نوار پیشرفت مرحله‌ای (`Downloading %` → `Verifying SHA-256` → `Extracting` → `Installing`) و به‌روزرسانی آنی نسخه‌ها در Settings و About پس از نصب.
- **تست‌ها و انتشار GitHub:** `cargo test --lib` (**37 passed, 0 failed, 5 ignored** شامل ۴ تست واحد جدید در `core_updater`), `npx tsc --noEmit`, `npm run test:workflows` (شامل جریان کامل بررسی خودکار، نشانگر سایدبار، بررسی دستی، پیشرفت دانلود و نصب هسته بدون رول‌بک) و `tauri build --bundles nsis` پاس شدند. کامیت `29c0497266b88ab657b280469a018ac1c6cd322c` با تگ `v2.0.49` پوش شد و نصاب `SecureVPN-v2.0.49-Setup.exe` (`47,756,350` بایت، SHA-256: `627b93ec2ce0f7f517c11d9061d24e9ab5f73764f08a6362af787631a847dc75`) در [ریلیز عمومی v2.0.49](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.49) منتشر شد.

## Android 1.1.20 (versionCode 25) — رفع ریشه‌ای اشتراک‌گذاری پروکسی LAN/Hotspot، دوهسته‌ای (`sing-box 1.14.9-lx.55` + `Xray-core 26.11.9`) و برجسته‌سازی مصرف حجم، 2026-12-13
- **رفع ریشه‌ای عدم انتقال اینترنت در اشتراک‌گذاری پروکسی LAN / Hotspot:**
  - **اصلاح ترتیب قوانین مسیریابی در [`SingBoxConfigGenerator.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/singbox/SingBoxConfigGenerator.kt):** قرار دادن قانون `{ "inbound": ["app-probe"], "outbound": "proxy" }` **پیش از** `action: "sniff"` و `action: "resolve"` تا درخواست‌های کلاینت‌های پروکسی LAN مستقیماً از طریق outbound پروکسی به سرور VPN برسند و در صورت کندی/مسدودیت DoH محلی یا پروتکل‌های غیر HTTP/TLS گیر نکنند (و برای OpenConnect نیز با `resolve` روی `proxy-dns` پیش از `sniff` عمل کند).
  - **بازسازی آنی مسیرهای `tun0` هنگام فعال‌سازی اشتراک‌گذاری پس از اتصال و حفاظت از سوکت شنونده ([`VpnConnectionService.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/VpnConnectionService.kt)، [`VpnPrivateRouteExcluder.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/VpnPrivateRouteExcluder.kt)):** ردیابی واقعی `tunExcludedLan`، اجرای `singBoxEngine.reloadRouting()` در `ACTION_LAN_SHARE_CONFIG` وقتی کاربر پس از اتصال (با `Bypass LAN = OFF`) اشتراک‌گذاری را روشن می‌کند، افزودن مستثناسازی IPv6 خصوصی (`::1/128`، `fc00::/7`، `fe80::/10`) روی اندروید 13+، و حفاظت پیش از `bind()` روی `ServerSocket` تا بسته‌های `SYN-ACK` هرگز به `tun0` برنگردند.
  - **اصلاح رله دوطرفه و پارسر [`LanProxyServer.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/LanProxyServer.kt)، [`ProbeEndpoint.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/singbox/ProbeEndpoint.kt)، [`LanAddressSelection.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/data/LanAddressSelection.kt) و [`NetworkToolsScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/NetworkToolsScreen.kt):** غیرفعال‌کردن `soTimeout` پس از برقراری تونل برای جلوگیری از قطع دانلودهای طولانی، اصلاح TCP half-close تا EOF آپلود دانلود در حال اجرا را نبندد، جایگزینی `java.net.URI` در `CONNECT` برای پشتیبانی دامنه‌های دارای `_` و IPv6، کدگذاری صحیح `ATYP` (IPv4/IPv6/Domain) در `ProbeEndpoint`، شناسایی اینترفیس‌های هات‌اسپات/تترینگ (`softap`/`ncm`/`tether`/`p2p`) و نظرسنجی خودکار وضعیت هر ۲.۵ ثانیه در حالت فعال.
- **معماری دوهسته‌ای با آخرین نسخه هر دو هسته (هم‌تراز 16KB در هر ۴ ABI):**
  - ارتقای **`libbox.aar` (`libbox.so`)** به **`Leadaxe/sing-box-lx v1.14.9-lx.55`** (`app/libs/libbox-provenance.json`، SHA-256: `876dd9cd4a4c9520165938328845de05000616d6e7e4e3a5c89fd31c83a15598`).
  - افزودن **`libxray.so`** ساخته‌شده از **`XTLS/Xray-core v26.11.9`** (`scripts/build-xray-16kb.ps1`، `scripts/xray-android-protect.go`، `app/libs/xray-provenance.json`) با حفاظت سوکت `SCM_RIGHTS` از طریق [`SocketProtectServer.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/xray/SocketProtectServer.kt)، تولید کانفیگ نیتیو در [`XrayConfigGenerator.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/xray/XrayConfigGenerator.kt) (سازگار با حذف `allowInsecure` در Xray v26+)، مدیریت پروسه در [`XrayEngine.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/xray/XrayEngine.kt)، تست پینگ دوهسته‌ای در [`SingBoxDelayTester.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/singbox/SingBoxDelayTester.kt)، انتخابگر **VPN Core Engine (Dual-Core)** در [`SettingsScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/SettingsScreen.kt) و نمایش هسته فعال در [`HomeScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/HomeScreen.kt).
- **برجسته‌سازی مصرف حجم در صفحه اصلی ([`StatusIndicator.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/components/StatusIndicator.kt)):** نمایش مصرف کل در یک قرص پررنگ و متمایز روی همان تک‌ردیف `CompactTrafficRow` با حفظ کامل قید `CompactHomeTest` (بدون برش متن در عرض `360dp` با مقیاس فونت `1.2x` در هر دو تم تیره و روشن) و دیالوگ جزئیات رنگی دانلود/آپلود/کل.
- **تست‌ها و خروجی‌ها:** `:app:testDebugUnitTest`، `:app:testReleaseUnitTest` (شامل [`XrayConfigGeneratorTest.kt`](scratch/SecureVPN-Android-source/app/src/test/java/com/vpnapp/vpn/xray/XrayConfigGeneratorTest.kt) و تست‌های جدید `LanProxyServerTest`/`LanAddressSelectionTest`)، `:app:lintVitalRelease`، `audit-bundle-native.py` (`all_64bit_load_and_relro_aligned_16kb: true`)، `apksigner verify` و تست زنده روی شبیه‌ساز Android 14 (اجرای `libxray.so version` -> `Xray 26.11.9` و پاس‌شدن `CompactHomeTest` همراه با بررسی اسکرین‌شات تیره و روشن) تأیید شدند.
  - [ریلیز GitHub v1.1.20](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.20) (`SecureVPN-GitHub-1.1.20/`، بدون آپلود Play Store بنا به درخواست کاربر):
    - `SecureVPN-1.1.20-arm64-v8a.apk` (`40,918,917` بایت، SHA-256: `b12d92b3c44bea29d67534b9f76357382ac98f7174ffdaa0099dac13266f15b1`)
    - `SecureVPN-1.1.20-armeabi-v7a.apk` (`41,922,909` بایت، SHA-256: `894580ce4558880c1c67a223cac8b683936c2d4a177b38fbf1a14e309d334b63`)
    - `SecureVPN-1.1.20-x86.apk` (`45,031,997` بایت، SHA-256: `0b53f6ab51e796925020bd197c563de82de2a29380692cf889606a5551cb7998`)
    - `SecureVPN-1.1.20-x86_64.apk` (`43,745,165` بایت، SHA-256: `1f0206db680ab25d690c5e1c9061154873f551dab57808d00f1a7c769f85c00d`)
    - `SHA256SUMS.txt` (`381` بایت، SHA-256: `7de082562606f5b7ddc30554e9f3ede5290f0bfdd3c2e80f08b8bf1fc43ed59f`)

## Windows v2.0.48 — معماری دوهسته‌ای (sing-box + Xray-core)، تم دارک ذغالی، کارت مصرف حجم و رفع Original IP، 2026-12-13
- **ارتقای هر دو هسته به آخرین نسخه رسمی (تأییدشده با SHA-256):**
  - **sing-box:** ارتقا از `1.14.4-lx.35` به **`Leadaxe/sing-box-lx v1.14.9-lx.55`** (`sing-box.exe`، `70,804,992` بایت، SHA-256: `e879df1f757eca97d8967bc4d54a0bee6142adef81f8ac476f98efae65b5c33b`).
  - **Xray-core:** افزودن **`XTLS/Xray-core v26.11.9`** در `windows-app-tauri/resources/xray/` (`xray.exe`، `34,864,640` بایت، SHA-256: `1ca7a2cf61ba2c5d20b21a80d405b57933939751081cb289f07bd8ddf7cc3185`).
- **بک‌اند دوهسته‌ای Rust (`xray.rs`، `singbox.rs`، `commands.rs`، `state.rs`، `lib.rs`):**
  - افزودن [`xray.rs`](windows-app-tauri/src-tauri/src/xray.rs) با تولید کانفیگ نیتیو Xray (پشتیبانی کامل از `VLESS`/`VMess`/`Trojan`/`Shadowsocks`، `XHTTP` همراه با `extra`/`xmux`/`xPaddingBytes`/`downloadSettings`، `REALITY` + `flow`/`spiderX`، `WS`/`HTTPUpgrade`/`gRPC`) و تست خودکار با `xray.exe run -test`.
  - پل دوهسته‌ای TUN در [`singbox.rs`](windows-app-tauri/src-tauri/src/singbox.rs) (`build_singbox_config_with_upstream`): هنگام انتخاب Xray، `xray.exe` روی SOCKS5 لوکال (TCP+UDP) بالا می‌آید و `sing-box.exe` لایه WinTun، DNS (DoH/FakeIP)، Bypass ایران/LAN/دامنه/IP و آمار Clash API را مدیریت می‌کند و `127.0.0.1/32` و IP سرور (و host دانلود XHTTP) را از TUN مستثنا می‌کند تا حلقه مسیریابی ایجاد نشود.
  - مدیریت همزمان هر دو PID (`active_pids`) برای قطع تمیز در `vpn_disconnect`، `app_close` و کرش یکی از دو هسته؛ همچنین پشتیبانی دوهسته‌ای در **Batch Real Delay (`Test all`)** برای مقایسه مستقیم پینگ واقعی بین دو هسته.
- **رابط کاربری (`SettingsScreen.tsx`، `HomeScreen.tsx`، `VpnContext.tsx`، `linkParser.ts`، `theme.css`، `profiles.css`، `index.html`):**
  - افزودن انتخابگر **VPN Core Engine (Dual-Core)** در Settings با سه حالت `Auto (Xray برای XHTTP، sing-box برای بقیه)`، `sing-box` و `Xray-core + sing-box TUN`، نمایش نسخه هر دو هسته در Settings/About و نمایش هسته فعال (`activeCore`) در صفحه اصلی و Logs.
  - **تم دارک ذغالی لایه‌بندی‌شده (Charcoal Dark):** جایگزینی مشکی خالص OLED (`#000000`) با پالت دارک ذغالی چندلایه (`#111318` سایدبار/تایتل‌بار، `#161920` پس‌زمینه اصلی، `#1e222c` کارت‌ها، `#252a36` فیلدها و سطوح داخلی) در [`theme.css`](windows-app-tauri/src/styles/theme.css)، [`profiles.css`](windows-app-tauri/src/styles/profiles.css) و [`SettingsScreen.tsx`](windows-app-tauri/src/screens/SettingsScreen.tsx) همراه با `<meta name="color-scheme" content="dark light">`, `color-scheme` روی `:root`/`[data-theme="light"]`، `scrollbar-color` استاندارد با fallback مشروط `@supports not` و کنتراست WCAG AA در هر دو تم تیره و روشن و حالت `forced-colors`.
  - **یکپارچه‌سازی فونت صفحه اصلی:** حذف اجبار `var(--font-mono)` از `.home-screen` تا صفحه اتصال از فونت اصلی **`Plus Jakarta Sans`** پیروی کند و اعمال `font-variant-numeric: tabular-nums` روی اعداد زنده (سرعت، زمان، پینگ، IP و حجم مصرفی) برای جلوگیری از لرزش افقی ارقام.
  - **کارت برجسته مصرف حجم (`Session Data Usage`):** جایگزینی خط کوچک `.traffic-stats` در [`HomeScreen.tsx`](windows-app-tauri/src/screens/HomeScreen.tsx) با کارت شاخص تمام‌عرض در بالای بخش آمار شامل سه شاخص پررنگ **`Total`**، **`Downloaded`** و **`Uploaded`** (فونت `20px` ضخیم با آیکون و رنگ متمایز، بدون نوار نسبت/لودینگ اضافه) و حذف نقطهٔ اضافه (`•`) هنگام نبود `publicIp`.
  - **دریافت و ماندگاری `Original IP`:** پیش‌بارگذاری موازی ۶ سرویس IP مستقیم (`ip-api.com`، `checkip.amazonaws.com`، `cloudflare.com/cdn-cgi/trace`، `api.ipify.org`، `ipv4.icanhazip.com`، `ipinfo.io/ip`) در استارت برنامه با اعتبارسنجی دقیق `IpAddr` و کش در `AppState` ([`commands.rs`](windows-app-tauri/src-tauri/src/commands.rs) و [`lib.rs`](windows-app-tauri/src-tauri/src/lib.rs)) و نگهداری `originalIp` در [`VpnContext.tsx`](windows-app-tauri/src/context/VpnContext.tsx) تا با تعویض تب‌ها یا اتصال سریع هرگز پاک نشود.
- **تست‌ها و انتشار GitHub:** `npx tsc --noEmit`، `npm run test:workflows` (شامل تست کارت `Session Data Usage`، نبود نوار اضافه و ماندگاری `Original IP` پس از تعویض تب)، `vite build` و `cargo test --lib` (**33 passed, 0 failed, 5 ignored** شامل تست `original_ip_tests` و اعتبارسنجی مستقیم کانفیگ‌ها توسط هر دو باینری `xray.exe` و `sing-box.exe`) پاس شدند. کامیت `e4d8b099eab68f774fe9ce86ace41ccb98afb637` با تگ `v2.0.48` پوش شد و نصاب `SecureVPN-v2.0.48-Setup.exe` (`47,642,340` بایت، SHA-256: `6e3f108ce705009400a9659af5e449babc1f1ac2ea6d2cef79b5e7f458388cad`) پس از دانلود مجدد و تأیید digest در حالت draft، در [ریلیز عمومی v2.0.48](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.48) منتشر گردید.

## Android 1.1.19 (versionCode 24) — تکمیل و تأیید عملی تمام جریان‌های Android TV روی شبیه‌ساز (تیره و روشن)، 2026-12-13
- **رفع پوشش رینگ فوکوس روی دکمه‌های پر (`TvSupport.kt`):** بازنویسی `Modifier.tvFocusHighlight()` با `drawWithContent` تا حاشیه فوکوس `3.dp` روی پس‌زمینه دکمه‌های پر (`Add Profile`، `Import from Clipboard`، `Import`، `Continue`، `Add`، `V2ray`) رسم شود و در هر دو تم تیره و روشن کاملاً مشخص باشد.
- **حذف تلهٔ باز شدن خودکار Gboard TV هنگام اسکرول D-pad (`TvTextFieldEditState`):** افزودن `rememberTvTextFieldEditState()` روی همه `OutlinedTextField`ها در [`SettingsScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/SettingsScreen.kt) (`Tunnel DNS` و `Tunnel MTU`)، [`SplitTunnelScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/SplitTunnelScreen.kt)، [`UsageHistoryScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/UsageHistoryScreen.kt)، [`MainActivity.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/MainActivity.kt) و [`HomeScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/HomeScreen.kt). روی TV فیلدها هنگام عبور با D-pad در حالت `readOnly` می‌مانند تا کیبورد بی‌موقع باز نشود و تنها با زدن `OK` (`DirectionCenter`) یا کلیک وارد حالت تایپ می‌شوند.
- **فوکوس خودکار دقیق داخل دیالوگ‌ها، زمان‌بندی Paste-to-Submit و نوار عملیات پروفایل:** انتقال `LaunchedEffect` فوکوس خودکار به درون پنجره `AlertDialog` با تأخیر `100ms` و مخفی‌سازی کیبورد، رفع باگ انتقال فوکوس دکمه‌های Paste قبل از فعال‌شدن `Continue`/`Add` با `LaunchedEffect` پس از recomposition، و فوکوس خودکار روی `Edit` هنگام باز شدن `ProfileActionsBar` در TV.
- **اصلاح کنتراست تم روشن:** جایگزینی `unfocusedBorderColor` فیلدها با `CurrentTextMuted`، اصلاح رنگ متن `Add Profile` روی پس‌زمینه teal، اصلاح رنگ `OpenConnect` و `V2ray` در `Select Protocol`، و اصلاح تم و فوکوس در [`LinkShareDialog.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/components/LinkShareDialog.kt)، [`ProtocolSelector.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/components/ProtocolSelector.kt) و [`LogsScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/LogsScreen.kt).
- **تأیید روی شبیه‌ساز Android TV (1080p، API 36):** تست سرتاسری با کلیدهای D-pad در هر دو تم تیره و روشن انجام و با اسکرین‌شات تأیید شد (`Select Protocol` بدون `Scan QR`، تایپ و `Enter` در `Paste / Enter Link`، فوکوس خودکار `Import`، اسکرول کامل Settings از روی DNS و MTU بدون باز شدن کیبورد، `Paste URL from Clipboard` -> انتقال فوکوس روی `Add`، باز شدن کیبورد با `OK`، و فوکوس خودکار `Edit` در `ProfileActionsBar`).
- **تست‌ها و خروجی‌ها:** `:app:testDebugUnitTest`، `:app:testReleaseUnitTest`، `:app:lintVitalRelease`، `bundletool validate`، `jarsigner -verify` و `audit-bundle-native.py` (`all_64bit_load_and_relro_aligned_16kb: true`) پاس شدند.
  - باندل Play: `SecureVPN-Play-1.1.19/SecureVPN-1.1.19-play.aab` (`105,598,794` بایت، SHA-256: `6b4b2b73f951864e23f3ced12039958b386b562cfef0dd6a2d8500cb7448f0b3`).
  - [ریلیز GitHub v1.1.19](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.19) (`SecureVPN-GitHub-1.1.19/`):
    - `SecureVPN-1.1.19-arm64-v8a.apk` (`28,809,739` بایت، SHA-256: `c54ce31020b6d45cc68cfd8bee8a187ae85066fca0089322b24f029dd1bc353f`)
    - `SecureVPN-1.1.19-armeabi-v7a.apk` (`29,199,649` بایت، SHA-256: `f8ec112eafda44427f9e034486a32efc512c74f2d8b84184d31dbfcf4a05bb24`)
    - `SecureVPN-1.1.19-x86.apk` (`31,330,393` بایت، SHA-256: `190e494aef0b009563f12b5200105795524e606b68aa243bae7a23eb55a9b534`)
    - `SecureVPN-1.1.19-x86_64.apk` (`30,574,510` بایت، SHA-256: `a5d9c7dac7e614d7e2631fc8e168ef27f89a399ddff2a7b60bdf0acbc27136a7`)
    - `SHA256SUMS.txt` (SHA-256: `6320fb43faa0d5edddd31d69a6cf5dae866800921f8184274f5ca539967ba18f`)

## Android 1.1.18 (versionCode 23) — رفع کامل ایرادهای ناوبری D-pad، دیالوگ‌ها و تم روشن در Android TV، 2026-12-13
- **رفع گیر افتادن فوکوس D-pad در فیلدهای متنی (`TvSupport.kt` و تمام صفحات/دیالوگ‌ها):** افزودن `Modifier.tvTextFieldNavigation()` (مدیریت `DirectionDown`، `DirectionUp`، `Enter`/`NumPadEnter` و `DirectionCenter`) همراه با `singleLine = true` و `KeyboardOptions`/`KeyboardActions` روی همه `OutlinedTextField`ها در `MainActivity.kt`، `HomeScreen.kt`، `AddEditProfileScreen.kt`، `SettingsScreen.kt`، `SplitTunnelScreen.kt` و `NetworkToolsScreen.kt`.
- **بهبود جریان ایمپورت لینک و ساب روی TV:** فوکوس خودکار روی دکمه **`Import`** در دیالوگ تأیید `Import from Clipboard` (جلوگیری از بازشدن کیبورد روی فیلد اختیاری Name)، افزودن دکمه مستقیم **Paste from Clipboard** درون دیالوگ‌های `Paste / Enter Link` و `Add Subscription`، و قرار دادن فیلد اجباری `URL` پیش از `Name (Optional)`.
- **نمایش واضح فوکوس و رفع باگ تم روشن:** افزودن `Modifier.tvFocusHighlight()` با رینگ پرکنتراست و بزرگ‌نمایی ملایم روی تمام دکمه‌ها، آیکون‌ها، چیپ‌ها و دیالوگ‌ها، فوکوس هوشمند اولیه روی `Add Profile` هنگام خالی‌بودن لیست پروفایل، جایگزینی `DarkCard`/`TextPrimary`/`TextSecondary` ثابت در همه دیالوگ‌ها با `CurrentCard`/`CurrentTextPrimary`/`CurrentTextSecondary`، و مخفی‌سازی کامل `Scan QR` روی TV (`supportsQrScanner`).
- **تست‌ها و خروجی‌ها:** `:app:testDebugUnitTest`، `:app:testReleaseUnitTest` (شامل تست‌های جدید `TvSupportTest.kt`)، `:app:lintVitalRelease`، `bundletool validate`، `jarsigner -verify` و `audit-bundle-native.py` (`all_64bit_load_and_relro_aligned_16kb: true`) پاس شدند.
  - باندل Play: `SecureVPN-Play-1.1.18/SecureVPN-1.1.18-play.aab` (`105,576,947` بایت، SHA-256: `64b3f15619d329fa3a079fe7c9979b3e821be8b56bd10710ef16c76cc1fcb9fb`).
  - [ریلیز GitHub v1.1.18](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.18) (`SecureVPN-GitHub-1.1.18/`):
    - `SecureVPN-1.1.18-arm64-v8a.apk` (`28,804,363` بایت، SHA-256: `4a12503b3d78e7ead3794560faf2efa5e0dc9ba062c20485c55f9d94a67dbf32`)
    - `SecureVPN-1.1.18-armeabi-v7a.apk` (`29,194,277` بایت، SHA-256: `cc4ba6912bb44db5916f3b3a13a2157f095b2ea312b6155332acfbccd3d8b47e`)
    - `SecureVPN-1.1.18-x86.apk` (`31,325,021` بایت، SHA-256: `b1279f743d365470993f4d2b2cdeab94f57998c4995d9b78554ab0945aae6e4e`)
    - `SecureVPN-1.1.18-x86_64.apk` (`30,569,138` بایت، SHA-256: `140a91ac1fbb5f782e8f504fea0a143b97be69b0c1da33cd603c2499f88d09b3`)
    - `SHA256SUMS.txt` (SHA-256: `774ab342cc685e74e57416fcbdaf4ff677bf21cb744621c3d1ed94e3b8d2cdc4`)

## Android 1.1.17 (versionCode 22) — رفع قطع/کندی VPN پس از خاموشی صفحه و Doze، 2026-12-02
- **بازیابی آنی بدون WakeLock دائمی:**
  - افزودن [`SleepRecoveryPolicy.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/SleepRecoveryPolicy.kt) و ثبت گیرنده رویدادهای `ACTION_SCREEN_OFF`، `ACTION_SCREEN_ON`، `ACTION_USER_PRESENT` و `ACTION_DEVICE_IDLE_MODE_CHANGED` در [`VpnConnectionService.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/VpnConnectionService.kt).
  - اتصال به متدهای نیتیو `sing-box-lx` در [`SingBoxEngine.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/singbox/SingBoxEngine.kt): `recordScreenState()`، `pause()` هنگام ورود به Doze، و `wake()` + `wakeNow()` + `rebindStaleEndpoints()` + `resetNetwork()` + همگام‌سازی اینترفیس پس از خواب طولانی (≥۴۵ ثانیه یا خروج از Doze) بدون قطع‌کردن `tun0`.
- **Keep-Alive و تایم‌اوت‌ها در [`SingBoxConfigGenerator.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/singbox/SingBoxConfigGenerator.kt):** افزودن `tcp_keep_alive: "30s"` و `tcp_keep_alive_interval: "15s"` روی outboundهای V2Ray/Shadowsocks، تنظیم `idle_timeout: "15s"` و `ping_timeout: "10s"` برای gRPC/HTTP2، و افزایش `reconnect_timeout` OpenConnect به `"300s"`.
- **تنظیمات باتری در [`SettingsScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/SettingsScreen.kt):** افزودن ردیف Play-safe **Background Battery Usage** با نمایش وضعیت زنده `Unrestricted` / `Optimized`.
- **تست‌ها و خروجی‌ها:** `:app:testDebugUnitTest`، `:app:testReleaseUnitTest` (شامل [`SleepRecoveryPolicyTest.kt`](scratch/SecureVPN-Android-source/app/src/test/java/com/vpnapp/vpn/SleepRecoveryPolicyTest.kt))، `:app:lintVitalRelease`، `bundletool validate`، `jarsigner -verify` و `audit-bundle-native.py` (`all_64bit_load_and_relro_aligned_16kb: true`) پاس شدند.
  - باندل Play: `SecureVPN-Play-1.1.17/SecureVPN-1.1.17-play.aab` (`105,555,733` بایت، SHA-256: `1c719af9dfa9d34966f560c96c417d7cdb2854ca29bdbcb37e3c56cb500f8016`).
  - [ریلیز GitHub v1.1.17](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.17) (`SecureVPN-GitHub-1.1.17/`):
    - `SecureVPN-1.1.17-arm64-v8a.apk` (`28,797,103` بایت، SHA-256: `2f52abe66a3b2883616556a4ff16f9cde8fd37f789da819243fe46f1ef602761`)
    - `SecureVPN-1.1.17-armeabi-v7a.apk` (`29,187,017` بایت، SHA-256: `e10f861d602b13e7636d4b93d7f4c5df76a2489c4784db2d662f044c39ce6ecf`)
    - `SecureVPN-1.1.17-x86.apk` (`31,317,761` بایت، SHA-256: `d86d0e897c69a888eaae831493f232f70aa04e708cdfc2cc3c26990588591631`)
    - `SecureVPN-1.1.17-x86_64.apk` (`30,561,878` بایت، SHA-256: `77eddda78d93488e0b2a13b9c63e7a6221a381513426565b88006efb98f9b762`)
    - `SHA256SUMS.txt` (SHA-256: `f69205490d0b1cfb68d5ac29aafb2ccfab620352ba9c0454d2109115c7286450`)

## Windows v2.0.47 و Android 1.1.16 (versionCode 21) — دکمه اتصال سریع سایدبار ویندوز و پشتیبانی Google TV اندروید، 2026-12-02

### ۱. دکمه اتصال سریع سایدبار در ویندوز (`v2.0.47`)
- افزودن کامپوننت [`SidebarConnectButton.tsx`](windows-app-tauri/src/components/SidebarConnectButton.tsx) در سایدبار چپ [`App.tsx`](windows-app-tauri/src/App.tsx) متصل به همان `useVpn()` مشترک با [`HomeScreen.tsx`](windows-app-tauri/src/screens/HomeScreen.tsx) (وضعیت زنده Connect / Connecting / Connected / Disconnecting / Groups / Retry، نمایش نام پروفایل فعال، حلقهٔ انیمیشنی اتصال و نور سبز در حالت متصل، `aria-pressed`، `:focus-visible` و `prefers-reduced-motion`).
- افزودن تست workflow همگام‌سازی دکمه سایدبار با تب Connection در [`ping-workflow.test.tsx`](windows-app-tauri/tests/ping-workflow.test.tsx).
- تست‌ها و بیلد: `npx tsc --noEmit`، `npm run test:workflows`، `vite build` و `cargo test --lib` (**29 passed, 0 failed, 5 ignored**) پاس شدند؛ نصاب `SecureVPN-v2.0.47-Setup.exe` (`37,290,358` بایت، SHA-256: `7c14959ee22e8bd18e6b567f5499f5187cab760e0f83b0a85ac989458e0af2a9`) در [ریلیز v2.0.47](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.47) منتشر شد.

### ۲. پشتیبانی Google TV / Android TV در اندروید (`1.1.16 / versionCode 21`)
- مانیفست و دارایی‌ها: افزودن `LEANBACK_LAUNCHER`، بنر 320×180 (`drawable-xhdpi/tv_banner.png`) و بنر فروشگاهی 1280×720 (`store-assets/securevpn-tv-banner.png`)، اعلام اختیاری‌بودن `touchscreen`، `camera`، `camera.autofocus`، `wifi` و `leanback`، افزودن `LEANBACK_LAUNCHER` به `<queries>` و تغییر `QrScannerActivity` به `screenOrientation="unspecified"` در [`AndroidManifest.xml`](scratch/SecureVPN-Android-source/app/src/main/AndroidManifest.xml).
- رابط کاربری و D-pad: افزودن [`TvSupport.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/tv/TvSupport.kt)، حاشیهٔ امن overscan روی TV، نمای دو-ستونهٔ 16:9 در [`HomeScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/HomeScreen.kt) با فوکوس خودکار روی دکمه اتصال، رینگ فوکوس D-pad روی [`ConnectionButton.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/components/ConnectionButton.kt)، [`ProfileCard.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/components/ProfileCard.kt) (همراه با دکمه `MoreVert` و کلیدهای `Menu`/`Info`) و [`AppClickable.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/components/AppClickable.kt)، مخفی‌سازی خودکار `Scan QR` در نبود دوربین و افزودن دیالوگ `Paste / Enter Link` در [`MainActivity.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/MainActivity.kt)، و نمایش اپ‌های TV در [`SplitTunnelScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/SplitTunnelScreen.kt).
- تست‌ها و خروجی‌ها: `:app:testDebugUnitTest`، `:app:testReleaseUnitTest` (شامل [`TvSupportTest.kt`](scratch/SecureVPN-Android-source/app/src/test/java/com/vpnapp/TvSupportTest.kt)) و `:app:lintVitalRelease` پاس شدند.
  - باندل Play: `SecureVPN-Play-1.1.16/SecureVPN-1.1.16-play.aab` (`105,548,666` بایت، SHA-256: `1969036d7385647f784e0947c570a9c1cac45900e5c28be9a66673b9beb8477a`)؛ `bundletool validate`، `jarsigner -verify` و `audit-bundle-native.py` (`all_64bit_load_and_relro_aligned_16kb: true`) تأیید شدند.
  - [ریلیز GitHub v1.1.16](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.16) (`SecureVPN-GitHub-1.1.16/`):
    - `SecureVPN-1.1.16-arm64-v8a.apk` (`28,791,403` بایت، SHA-256: `98c5099e8d5835cc97be4c95d7df39e5138364d58e8fe7c11c05490a321089c0`)
    - `SecureVPN-1.1.16-armeabi-v7a.apk` (`29,181,313` بایت، SHA-256: `467d66e877a50d89902d0ba571476d5e69d3cfd3ab8464a8b06c7922e37acf1f`)
    - `SecureVPN-1.1.16-x86.apk` (`31,312,061` بایت، SHA-256: `3fad04c907ee258f0a66d14ef3e74c04554b977ece3c1657ee1de954986ab820`)
    - `SecureVPN-1.1.16-x86_64.apk` (`30,556,178` بایت، SHA-256: `98086c18d35d78cc17e2ec097ad33507c2ad15dbd4dc7ebce7736b4f5e100768`)
    - `SHA256SUMS.txt` (`381` بایت، SHA-256: `947eca57bdf4ba64abe570eb3e1cec7dbf61059abebbe568efd1e32d087cb222`)

## Windows v2.0.46 و Android 1.1.15 (versionCode 20) — انتخاب گروه OpenConnect و اصلاح/ساده‌سازی اشتراک‌گذاری LAN در اندروید، 2026-11-28

### خلاصه تغییرات پیشین (اعمال‌شده پیش از این نسخه تا `2.0.45` و `1.1.14`)
- **ویندوز (`2.0.39` تا `2.0.45`):** نوسازی کارت پروفایل‌ها و مرتب‌سازی پینگ (`2.0.39`)، بهبود تایپوگرافی صفحه اصلی (`2.0.40`)، Google DNS پیش‌فرض + تنظیمات Tunnel DNS (`2.0.41`)، پشتیبانی اختیاری IPv6 (`2.0.42`)، نگاشت خودکار XHTTP به `stream-up` (`2.0.43`)، تم دارک مشکی خالص (`2.0.44`)، و ارتقای هسته به `sing-box-lx 1.14.4-lx.35` (`2.0.45`).
- **اندروید (`1.1.11` تا `1.1.14`):** نمایش برنامه‌های بایپس‌شده در ابتدای لیست (`1.1.11`)، Google DNS پیش‌فرض و بهبود رابط آپدیت GitHub (`1.1.12`)، مسیریابی اختیاری IPv6 (`1.1.13`)، و ارتقای هسته به `sing-box-lx 1.14.4-lx.35` (`1.1.14`).

### ۱. پشتیبانی از انتخاب گروه احراز هویت OpenConnect (ویندوز `v2.0.46` و اندروید `1.1.15`)
- **تفاوت پروتکلی احرازشده در تست زنده با سرور AnyConnect:**
  - `openconnect.exe` v9.12 (ویندوز) پارامتر `--authgroup=` را بر اساس **برچسب (Label)** درون `<option>` تطبیق می‌دهد (مثلاً `France - Paris (NordVPN)`) و مقدار `value` (مثلاً `fr-par`) را با خطای `Auth choice not available` رد می‌کند.
  - هسته `sing-box-lx 1.14.4-lx.35` (اندروید) فیلد JSON دقیق `"auth_group"` در `endpoints[0]` (`type: "openconnect"`) را می‌پذیرد و ارسال `value` مستقیماً `<group-select>` را در درخواست اول ارسال می‌کند.
  - بنابراین هر دو پلتفرم هر دو فیلد `openConnectGroup` (`value`) و `openConnectGroupLabel` (`label`) را روی پروفایل ذخیره می‌کنند و هنگام اتصال، مقدار مناسب موتور خود را ارسال می‌کنند.
- **ویندوز (`windows-app-tauri/`):**
  - افزودن [`openconnect_fetch_groups`](windows-app-tauri/src-tauri/src/openconnect.rs) (ارسال XML `init` با `reqwest` + fallback روی `GET` و استخراج `<select name="group_list">`، همراه با پشتیبانی URLهای IPv6 بدون براکت)، ثبت دستور Tauri در [`commands.rs`](windows-app-tauri/src-tauri/src/commands.rs) و [`lib.rs`](windows-app-tauri/src-tauri/src/lib.rs)، و ارسال `--authgroup=<label>` در `spawn_openconnect`.
  - پیاده‌سازی مودال انتخاب گروه در [`OpenConnectGroupDialog.tsx`](windows-app-tauri/src/components/OpenConnectGroupDialog.tsx) با `<dialog>` بومی (`showModal()`، `closedby="any"` + fallback، قفل اسکرول با `overscroll-behavior: contain`، جستجوی آنی برای فهرست‌های > ۶ گروه و به‌خاطرسپاری آخرین گروه)، یکپارچه‌سازی جریان اتصال در [`VpnContext.tsx`](windows-app-tauri/src/context/VpnContext.tsx)، نمایش گروه فعال در [`HomeScreen.tsx`](windows-app-tauri/src/screens/HomeScreen.tsx) و فیلد اختیاری گروه در [`ProfilesScreen.tsx`](windows-app-tauri/src/screens/ProfilesScreen.tsx).
- **اندروید (`scratch/SecureVPN-Android-source/`):**
  - افزودن [`OpenConnectGroupFetcher.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/openconnect/OpenConnectGroupFetcher.kt)، فیلدهای مدل/ذخیره‌سازی در [`Models.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/data/Models.kt) و [`ProfileRepository.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/data/ProfileRepository.kt)، انتقال از طریق [`ProfileConnectionExtras.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/ProfileConnectionExtras.kt) و [`VpnConnectionService.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/VpnConnectionService.kt)، تزریق `"auth_group"` در [`SingBoxConfigGenerator.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/singbox/SingBoxConfigGenerator.kt) و ارسال `group_list` در [`OpenConnectEngine.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/openconnect/OpenConnectEngine.kt).
  - افزودن دیالوگ انتخاب گروه با جستجو در [`MainActivity.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/MainActivity.kt)، جریان پیش‌اتصال در [`VpnViewModel.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/viewmodel/VpnViewModel.kt)، وضعیت بارگذاری/نمایش گروه در [`HomeScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/HomeScreen.kt) و فیلد اختیاری در [`AddEditProfileScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/AddEditProfileScreen.kt).

### ۲. عیب‌یابی، اصلاح و ساده‌سازی اشتراک‌گذاری VPN روی LAN/Hotspot در اندروید (`1.1.15`)
- **علل ریشه‌ای کار نکردن نسخه قبلی:**
  1. `LanVpnProxy` برای خروجی از `TRANSPORT_VPN` `Network.socketFactory` و `network.getAllByName()` استفاده می‌کرد که روی بسیاری از گوشی‌ها به خطای `EPERM`، اولویت IPv6 در حالت غیرفعال‌بودن IPv6 یا شکست DNS در حالت FakeIP/DoH منجر می‌شد.
  2. در اندروید زیر ۱۳ (نبود `excludeRoute`) یا هنگام خاموش‌بودن `bypassPrivateIps`، بسته‌های SYN-ACK پاسخ پروکسی به دستگاه‌های LAN/Hotspot پیش از `accept()` وارد `tun0` شده و قطع می‌شدند.
  3. فیلتر `LanProxyServer` صرفاً `isSiteLocalAddress` را می‌پذیرفت و اتصال‌های `::ffff:192.168.x.x` (IPv4-mapped IPv6)، رنج Hotspot/USB tether، CGNAT (`100.64.0.0/10`) و link-local (`169.254.0.0/16`، `fe80::/10`) را بدون پیام خطا می‌بست.
  4. رابط کاربری قبلی انتخاب دستی بین HTTP یا SOCKS5، دکمه جداگانه Save، رمز اجباری SOCKS5 به‌صورت پیش‌فرض و نبود دکمه کپی داشت.
- **اصلاحات اعمال‌شده:**
  - **مسیردهی مستقیم درون هسته (`LanVpnProxy.kt` و `ProbeEndpoint.kt`):** در تمام پروتکل‌های `sing-box`، ترافیک LAN مستقیماً از طریق `ProbeEndpoint` احرازهویت‌شدهٔ همان نشست ارسال می‌شود (حل کامل `EPERM` و FakeIP/DNS)، و در SSTP از fallback با اولویت IPv4 استفاده می‌گردد.
  - **حالت خودکار `MIXED` روی یک پورت (`LanProxyServer.kt` و `LanShareSettings.kt`):** تشخیص خودکار HTTP/HTTPS `CONNECT` و SOCKS5 روی پورت `10808` (بدون رمز پیش‌فرض)، همراه با پذیرش کامل کلاینت‌های خصوصی/Hotspot/CGNAT/link-local/IPv4-mapped IPv6 در `isAllowedLanPeer`.
  - **استثناکردن رنج‌های LAN روی تمام نسخه‌های اندروید (`VpnPrivateRouteExcluder.kt` و `VpnConnectionService.kt`):** افزودن محاسبه‌گر دقیق رنج‌های عمومی IPv4 برای اندروید ۸ تا ۱۲ (API 26–32) و `excludeRoute` برای اندروید ۱۳+ هر زمان که `bypassPrivateIps` یا اشتراک LAN فعال باشد، و حذف ری‌استارت غیرضروری پروکسی هنگام ثبت `TRANSPORT_VPN` در حالت `ProbeEndpoint`.
  - **بازطراحی ساده صفحه [`NetworkToolsScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/NetworkToolsScreen.kt):** یک کلید اصلی فوری، نشانگر رنگی وضعیت زنده، کارت برجسته `IP:Port` با دکمه‌های کپی یک‌کلیکه (`IP` و `Copy`) و بخش تاشو (جمع‌شده به صورت پیش‌فرض) برای تنظیمات پیشرفته (پورت، حالت پروکسی، رمز اختیاری).
  - رفع دو خطای باقی‌مانده کامپایل `androidTest` در [`TunnelDnsRuntimeTest.kt`](scratch/SecureVPN-Android-source/app/src/androidTest/java/com/vpnapp/TunnelDnsRuntimeTest.kt) (`override fun useProcFS()` حذف‌شده در `sing-box 1.14`).

### ۳. نتایج تست‌ها، بیلدها و انتشار GitHub
- **ویندوز `v2.0.46` (`morezaGeek/SecureVPN`، کامیت `709c483a17c1c5776d89680f74eb6655eef0b7ce`):**
  - `npx tsc --noEmit`: پاس؛ `npm run test:workflows`: پاس؛ `vite build`: پاس؛ `cargo test --lib`: **29 passed, 0 failed, 5 ignored** (شامل ۳ تست جدید `openconnect::group_tests`).
  - [ریلیز عمومی v2.0.46](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.46) — نصاب `SecureVPN-v2.0.46-Setup.exe` (`37,273,932` بایت، SHA-256 تأییدشده: `26ba87b5890236231345a6cde7e8510bc971a45754dcc4fbcaa70c767c5189aa`).
- **اندروید `1.1.15 / versionCode 20` (`morezaGeek/SecureVPN-Android`، کامیت `864438d1d908964642abfd1069c65dbab581abf4`):**
  - `testDebugUnitTest` و `testReleaseUnitTest`: **98 تست، 0 خطا/شکست** (شامل تست‌های جدید `OpenConnectGroupFetcherTest`، `VpnPrivateRouteExcluderTest` و تست‌های `MIXED`/peer در `LanProxyServerTest`)؛ `compileDebugAndroidTestKotlin` و `lintVitalRelease`: پاس.
  - [ریلیز v1.1.15](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.15) (با `-PgithubUpdates=true -PsplitApks=true`، خروجی محلی در `SecureVPN-GitHub-1.1.15/`):
    - `SecureVPN-1.1.15-arm64-v8a.apk` (`28,778,951` بایت، SHA-256: `243bbcb0297e98fbfc11fbbbe050cbaafde19bae602481d98c2b7f463bfafb28`)
    - `SecureVPN-1.1.15-armeabi-v7a.apk` (`29,168,861` بایت، SHA-256: `e33bde102c4b26c9c35432424f1da33d5fe8d0cc7bc9e340e041ba2fef660e80`)
    - `SecureVPN-1.1.15-x86.apk` (`31,299,605` بایت، SHA-256: `53496a6342503cee7b80a76242d1b3240ce5689c11e5e9dec6497ef9d9e2436d`)
    - `SecureVPN-1.1.15-x86_64.apk` (`30,543,722` بایت، SHA-256: `a2556805e12f56dc71462ffaac03766e6210dd1fdfa08422f3f65e11d200debc`)
    - `SHA256SUMS.txt` (`381` بایت، SHA-256: `cbe806eef8c2c8b4eb2ac9054126b081ab662b95a7e27823e0c2f06b5fb62078`)

## Android Play 1.1.10 / versionCode 15 — حذف کامل AdMob و اصلاح تناقض‌های Play Console، 2026-11-14

### تغییرات سورس‌کد و نسخه (`scratch/SecureVPN-Android-source/`)
- **حذف ۱۰۰٪ AdMob و UMP و افزایش نسخه به `1.1.10` (`versionCode = 15`):**
  - حذف وابستگی‌های `com.google.android.gms:play-services-ads` و `com.google.android.ump:user-messaging-platform` و شناسه‌های `admobAppId` / `ADMOB_BANNER_ID` از [`app/build.gradle.kts`](scratch/SecureVPN-Android-source/app/build.gradle.kts).
  - حذف مجوز `com.google.android.gms.permission.AD_ID` و متادیتاهای `APPLICATION_ID` و `DELAY_APP_MEASUREMENT_INIT` از [`app/src/main/AndroidManifest.xml`](scratch/SecureVPN-Android-source/app/src/main/AndroidManifest.xml).
  - حذف کامل بسته `app/src/main/java/com/vpnapp/ads/` و تست‌های مرتبط (`AdCycleAwaitTest.kt`، `AdCycleStoreTest.kt`، `ConnectionBannerTest.kt`، و ارجاع `AdCycleStore` در `ProbeCoreLifecycleTest.kt`).
  - بازطراحی [`MainActivity.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/MainActivity.kt)، [`HomeScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/HomeScreen.kt)، [`SettingsScreen.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/ui/screens/SettingsScreen.kt) و [`VpnConnectionService.kt`](scratch/SecureVPN-Android-source/app/src/main/java/com/vpnapp/vpn/VpnConnectionService.kt) برای حذف بنر تبلیغاتی و گزینه‌های حریم خصوصی تبلیغات، جایگزینی با لینک مستقیم `https://securevpn.rahanetmci.com/privacy/` و نگهداری ثبت نشست مصرف محلی (`usageSessionRecorded`).
  - به‌روزرسانی صفحات محلی وب‌سایت حریم خصوصی در [`website/index.html`](scratch/SecureVPN-Android-source/website/index.html) و [`website/privacy/index.html`](scratch/SecureVPN-Android-source/website/privacy/index.html) به تاریخ `14 November 2026` / `۲۳ آبان ۱۴۰۵` جهت شفاف‌سازی حذف کامل تبلیغات در `1.1.10+` (نیازمند بارگذاری دستی روی Cloudflare Pages برای انتشار آنلاین).

### بیلد، تست‌ها و راستی‌آزمایی بسته‌بندی (`SecureVPN-Play-1.1.10/`)
- بیلد با `-PplayInternalBuild=true` (`GITHUB_UPDATES=false`، `applicationId=com.rahanetmci.securevpn`، `compileSdk=36`، `targetSdk=36`، `minSdk=26`).
- نتیجهٔ `:app:testReleaseUnitTest`: **`28` suite، `87` تست، `0` خطا/شکست، `0` skipped** (هم‌چنین `compileDebugAndroidTestKotlin` و `lintVitalRelease` با موفقیت پاس شدند).
- بررسی مانیفست و `BUNDLE-METADATA/com.android.tools.build.libraries/dependencies.pb` با `bundletool` و اسکن باینری: هیچ اثری از `AD_ID`، `ACCESS_ADSERVICES_*`، `REQUEST_INSTALL_PACKAGES`، `play-services-ads` یا `user-messaging-platform` وجود ندارد.
- بررسی `ELF PT_LOAD` و `GNU_RELRO` برای همه کتابخانه‌های نیتیو ۶۴بیتی در هر ۴ ABI (`arm64-v8a`, `armeabi-v7a`, `x86`, `x86_64`): `all_64bit_load_and_relro_aligned_16kb: true`؛ امضای `jarsigner` (AAB) و `apksigner` (APK) معتبر.
- خروجی‌های تأییدشده در `SecureVPN-Play-1.1.10/`:
  - `SecureVPN-1.1.10-play.aab`: `103,944,949` بایت — SHA-256: `0122cbffd7fd0c69c01b1d382e4b2c234a26dcbb33ab2a1981cbc66adb25326b`
  - `SecureVPN-1.1.10-upload-signed.apk`: `101,011,746` بایت — SHA-256: `596168134245837a4c47819fc591be808eb7e36bb7f40fc50a03e82ca03843d8`
  - `r8-mapping-1.1.10.zip`: `3,114,365` بایت — SHA-256: `2e73c12bea1d03bd9049af2266516219423de113dc7d808034a4195060f38570`
  - `native-debug-symbols-1.1.10.zip`: `6,905,647` بایت — SHA-256: `7dc1e1d363f6d4cca03e4b1ed0b075c03d0f03171a9181ebda1552bbe8c44e44`

### ممیزی و اصلاحات Google Play Console (تأییدشده تا پیش از آپلود باندل)
- **علت دقیق ریجکت قبلی `1.1.7 (12)`:** `Play Console Requirements` — حساب‌های ساخته‌شده پس از ۳۱ اوت ۲۰۲۴ برای انتشار اپلیکیشن‌های دارای `VpnService` باید **Organization** باشند (حساب `MRE Developer` در ۴ اکتبر ۲۰۲۶ به‌صورت `Personal` ساخته شده و تیکت `8-1623000041778` در ۲۳ اکتبر ۲۰۲۶ بسته شده است). افزون بر این، در Store Listing قبلی عبارت نادرست `"high-speed servers"` و در نسخه `1.1.9 (14)` هنوز `AD_ID` و `Ads = Yes` وجود داشت.
- **اصلاحات اعمال‌شده و ذخیره‌شده در Play Console (پیش‌نویس صف Publishing overview):**
  1. **Store listings (`en-US`, تنها زبان موجود):** اصلاح کامل Short و Full description به ابزار کلاینتی بدون سرور داخلی، بدون حساب کاربری و بدون تبلیغات.
  2. **App content -> Ads:** تغییر به `No, my app does not contain ads`.
  3. **App content -> Advertising ID:** تغییر به `No`؛ پس از بارگذاری باندل `15 (1.1.10)` در `Internal testing` و `Closed testing - Alpha` (به‌جای `1.1.7 (12)` و `1.1.9 (14)` که `AD_ID` داشتند)، خطای `Incomplete advertising ID declaration` کاملاً برطرف شد.
  4. **App content -> Data safety:** حذف کامل `App interactions`، `Diagnostics` و `Device or other IDs`؛ نگهداری تنها `Approximate location` به‌صورت **Collected only + Processed ephemerally = Yes + App functionality** (بررسی `api.ipify.org`/`ipinfo.io` در حافظه) که طبق پیش‌نمایش Play، روی Store listing عبارت *"No data collection declared"* و *"No data shared with third parties"* را نمایش می‌دهد.
  5. **انتشار نهایی و ارسال برای بررسی (`14:40`):**
     - کاربر باندل `SecureVPN-1.1.10-play.aab` را دستی بارگذاری کرد؛ نسخهٔ `15 (1.1.10)` روی `Internal testing` منتشر شد و جایگزین `14 (1.1.9)` گردید (آپلود `native-debug-symbols-1.1.10.zip` در مودال با تایم‌اوت مواجه شد ولی `proguard.map` درون AAB فعال است).
     - رلیز `15 (1.1.10)` در `Closed testing - Alpha` جایگزین `1.1.7 (12)` شد و ۵ تغییر (`Closed testing - Alpha 15 (1.1.10)`، عنوان کوتاه، توضیحات کامل، `Ads = No` و `Data safety`) در `Publishing overview` به حالت `Changes in review` ارسال شدند (`Update status: In review`).
     - فرم `Apply for production` در Dashboard تکمیل و ثبت شد (`Applied today, 2:40 PM`)؛ یادداشت شفافیت: در این گام عامل مرورگر به‌جای متن سادهٔ ارائه‌شده، متن طولانی‌ترِ خودش را در کادرهای پرسش‌نامه جایگزین و ثبت کرده است.

## AdMob — وضعیت 2026-10-08 (تاریخی — در 1.1.10 حذف کامل شد)

با اجازهٔ کاربر، اپ نمایشی **SecureVPN** و واحد بنر `SecureVPN-Connection-Banner` در AdMob ثبت شده‌اند. App ID: `ca-app-pub-5284715425712192~7524274903`؛ Banner ID: `ca-app-pub-5284715425712192/9988540732`. بیلد تست همچنان از شناسه‌های رسمی demo گوگل استفاده می‌کند. UMP/privacy message، اتصال Play، سیاست حریم خصوصی و Data safety و بررسی AdMob readiness هنوز لازم‌اند؛ جزئیات در [ANDROID_ADS.md](ANDROID_ADS.md) و [ANDROID_PLAY_PREPARATION.md](ANDROID_PLAY_PREPARATION.md) است.

## Android 1.0.1 / versionCode200 — بنر آزمایشی پس از دو چرخه، 2026-10-08

- طبق تأیید کاربر، بنر کوچک AdMob با demo App ID و fixed-banner ID رسمی Google اضافه شد؛ شناسهٔ درآمدزا یا کانفیگ آمادهٔ VPN اضافه نشده است.
- دو چرخه فقط با ثبت موفقیت اتصال در worker و خاتمهٔ نشست همان worker حساب می‌شوند. تکرار پیام، خطای قبل از اتصال، status request و کلیک دکمه شمارنده را زیاد نمی‌کنند. AtomicFile+قفل فایل در noBackupFilesDir برای اشتراک امن بین UI و worker به‌کار رفت؛ UI از SharedPreferences cache چندپروسسی برای شمارنده استفاده نمی‌کند.
- نمایش فقط داخل Home، foreground/RESUMED و DISCONNECTED؛ footer320×50 زیر ناحیهٔ اسکرول است و روی کنترل‌های اتصال نمی‌افتد. در اتصال مجدد/خروج Home/پس‌زمینه destroy می‌شود. اتصال از اعلان تبلیغ یا Activity جدید باز نمی‌کند.
- حداقل دو دقیقه فاصلهٔ تلاش‌ها،15ثانیه فرصت load پس از SDK init،45ثانیه سقف نمایش، بدون placeholder هنگام خطا. چرخه‌ها با impression واقعی reset می‌شوند؛ failure مصرف نمی‌کند و pending به2 محدود است. Ads از state machine اتصال مستقل‌اند و exception شمارنده سرویس را قطع نمی‌کند.
- SDK25.5 با Kotlin فعلی به‌دلیل metadata2.3 شکست خورد؛ AAR24.0 نیزmetadata2.1 داشت. برای APK تست23.6 استفاده شد؛ این سری deprecated ولی هنوز sunset نشده است. ارتقای SDK همراه Kotlin/Compose/AGP پیش از Play در ANDROID_ADS.md ثبت شد. AD_ID از merged manifest حذف شد؛ ادعای نبود جمع‌آوری داده توسط SDK نشده است.
- بسته‌بندی چهار ABI با heap2GB دچار OutOfMemory شد؛ همان بیلد با heap4GB و max-workers=2 پاس شد. این محدودیت ابزار build است، نه crash اپ گوشی. نخستین بیلدهای ناموفق و اصلاحات در لاگ‌های scratch محفوظ‌اند.
- نتیجهٔ نهایی:39 آزمون JVM بدون شکست،4 آزمون متمایز Android (شمارنده، پنج restart واقعی worker، Home فشرده و بنر) و smoke نسخهٔ minified Release پاس شدند. creative آزمایشی Google واقعاً دریافت و نمایش داده شد؛ در CONNECTING حذف شد و کنترل‌ها فعال ماندند. خطای اولیهٔ SDK «Must be called on main UI thread» با dispatch صریح loadAd و destroy به Main.immediate رفع شد. لاگ‌های نهایی: android-1.0.1-banner-final.log و android-1.0.1-release-smoke.log در scratch.
- APK1.0.1/code200، arm64-v8a،37,968,749بایت، SHA256 `0B797360E8336757AE6432BEE15602ED72234CB9B7823A4D8F9C9B31821E1DF6`؛ امضای تست قبلی حفظ شده است. افزایش حدود1.81MiB نسبت به1.0 به وابستگی Ads مربوط است. Windows تغییر نکرد. تست شبانه روی گوشی انجام نشده؛ این فایل برای تست است و درآمد تبلیغاتی ندارد.

## Android 1.0 / versionCode 199 — تم ساده، اعلان و آماده‌سازی انتشار، 2026-10-08

- طبق درخواست کاربر برای اولین انتشار Play، نسخهٔ نمایشی از1.3.68 به1.0 تغییر کرد؛ versionCode از198 به199 افزایش یافت تا APK تست روی نصب قبلی ارتقا پیدا کند. نسخهٔ دسکتاپ تغییر نکرد.
- پس‌زمینهٔ تزئینی WorldMap از صفحهٔ اصلی حذف شد. همهٔ صفحه‌ها زمینهٔ یکدست دارند؛ دارک با مشکی/خاکستری خنثی و کارت‌های بدون گرادیان آبی/بنفش نمایش داده می‌شود. surfaceTint نیز خنثی شد.
- تابع بلااستفادهٔ getDefaultVlessProfile حاوی کانفیگ تست واقعی و SampleProfiles حذف شدند. Repository در نصب تازه هیچ پروفایل یا سابی ایجاد نمی‌کند؛ کانفیگ‌های شخصی نصب قبلی حذف نمی‌شوند.
- گزارش اعلانِ ناپدیدشده بدون قطع VPN: سرویس همهٔ پروتکل‌ها هر15ثانیه وجود اعلان همان نشست را بررسی می‌کند؛ فقط وقتی اعلان مفقود و دسترسی/کانال فعال باشد بازیابی می‌شود. هنگام shutdown job لغو می‌شود و lock و session guard مانع بازگشت اعلان نشست متوقف‌شده هستند. deleteIntent بازیابی قبلی حفظ شد.
- اگر startForeground شکست بخورد، اتصال متوقف می‌شود؛ VPN بدون foreground ادامه نمی‌یابد. Android14+ اجازهٔ سوایپ ongoing را به کاربر می‌دهد؛ اپ از category جعلی تماس استفاده نمی‌کند. امکان بازیابی اعلان با سیاست سیستم هماهنگ است و اعلان خاموش‌شده از تنظیمات کاربر دوباره فعال نمی‌شود.
- ریپوی خصوصی جدا: https://github.com/morezaGeek/SecureVPN-Android . مقدار PAT و فایل‌های خصوصی، APK، backup، دیتای کاربر و AAR بزرگ وارد Git نمی‌شوند. مبنای تاریخچه snapshot پاک‌سازی‌شدهٔ1.3.68 است، نه ادعای وجود همهٔ commitهای قدیمی اندروید.
- آماده‌سازی Play: این نخستین انتشار است. امضای فعلی APK تست debug است و برای Play پذیرفته نمی‌شود. بررسی ELF arm64 نشان داد libbox دارای alignment16KB است، ولی libconscrypt_jni/libopenconnect/libstoken فقط4KB هستند و باید dependency به‌روزرسانی یا از سورس بازسازی شوند؛ فقط ZIP alignment مشکل ELF را رفع نمی‌کند. targetSDK فعلی35 است؛ انتشار تازه در۸اکتبر۲۰۲۶ API36 می‌خواهد. راهنمای انتشار و شواهد در ANDROID_PLAY_PREPARATION.md ثبت می‌شوند. هیچ آپلود Play در این مرحله انجام نشده است.
- تأیید نهایی: 34 آزمون JVM، شش آزمون instrumented شامل نصب خالی، رنگ خنثی، صفحهٔ فشرده، اعلان و پنج reconnect تونل واقعی پاس شدند. در roundاول اعلان ongoing واقعاً در shade سوایپ شد؛ deleteIntent فقط در ابزار تست حذف شده بود، لذا برگشت اعلان از watchdog بود. در roundآخر16ثانیه بعد از disconnect نیز اعلان غایب ماند. بررسی یک‌شبه روی گوشی کاربر انجام نشده است.
- APK Release با R8 روی شبیه‌ساز نیز اجرا شد؛ runner مستقل از Compose، نسخه1.0 و نبود پروفایل آماده را تأیید و چهار اسکرین‌شات واقعی Home/Settings در Light/Dark را ثبت کرد. عکس‌ها آفلاین و بدون IP واقعی یا کانفیگ کاربر در Android-1.0-Screenshots هستند. مشکل initial manifest ابزار تست با ثبت صریح JUnit runner رفع شد؛ برنامهٔ تولیدی تغییر اضافی نداشت.
- فایل گوشی SecureVPN-v1.0.apk، arm64-v8a، 36,073,260 بایت، SHA256 `25B4CB4FE09EC39383E354C31638F2013FCFDC19B3B3CF0FDB3E42C6013E029E`. apksigner گواهی قبلی `dfd5d057e7cd895e267b8a2183eb6d7f4e4e5103262bccb8e643a44e025ace62` را تأیید کرد. کد199 از198 بالاتر است؛ ارتقای APK بدون reset نسخه ممکن است. پس‌زمینه و helper بلااستفاده حذف شدند، اندازهٔ APK اندکی کمتر از1.3.68 شد.
- شواهد: scratch/android-1.0-build.log، android-1.0-instrumentation.log، android-1.0-release-smoke.log و android-1.0-native-audit.json. Play بعد از API36، امضای انتشار و اصلاح native16KB قابل ادامه است.
- انتشار سورس تأیید شد: دو commit مبنا و تغییرات در main ریپوی خصوصی SecureVPN-Android پوش شدند؛ SHA بررسی‌شدهٔ initial push `0507b8da5efd7f7e2ebc0094243b634a66f1d76b` بود. private بودن پس از push با API دوباره تأیید شد. بیلد مستقل checkout پوش‌شده نیز با JDK17 و dependency pinned، به‌صورت offline پاس شد؛34 آزمون JVM و assembleRelease موفق بودند. راهنمای ادامه و محل checkout در ANDROID_GITHUB.md است.


---

## ۱. نقشه راه و نمای کلی پروژه (Project Overview)

**SecureVPN** یک نرم‌افزار ضدسانسور و کلاینت چندپروتکله با بازدهی بالا است که برای دو پلتفرم **ویندوز (Desktop)** و **اندروید (Mobile)** توسعه داده شده است. هدف اصلی این پروژه، عبور پایدار، پرسرعت و امن از فیلترینگ شدید در اپراتورهای ایرانی (همراه اول، ایرانسل، رایتل و ISPهای ثابت) با حفظ تاخیر حداقلی (Low Latency) و دور زدن سایت‌های داخلی است.

### خلاصه‌ی پشته فناوری (Tech Stack):
- **ویندوز (Windows Desktop):** 
  - معماری: **Tauri v2 (Rust Backend) + React 18 + TypeScript + Vite + Tailwind CSS**
  - ارتباط با وب‌ویو: `WebView2` از طریق سامانه IPC اختصاصی Tauri
  - هسته‌های پردازش شبکه: `sing-box.exe` (نسخه 1.12+)، `openconnect.exe`، درایور `wintun.dll`
- **اندروید (Android Mobile):**
  - معماری: **Kotlin بومی + Jetpack Compose + Material 3 + Kotlin Coroutines**
  - سرویس هسته: `android.net.VpnService`
  - هسته شبکه: ادغام کتابخانه رسمی `libbox.aar` (Sing-Box Go runtime) و باینری‌های Native OpenConnect
- **پروتکل‌های پشتیبانی‌شده:**
  - V2Ray / Sing-box: **VLESS** (Reality, TLS, WebSocket, gRPC, XHTTP, HTTPUpgrade)، **VMess**، **Trojan**، **Shadowsocks**
  - سازمانی و Enterprise: **Cisco AnyConnect / OpenConnect**، **SSTP**، **SoftEther**

---

## ۲. کالبدشکافی معماری نسخه ویندوز (Windows Client Architecture)

مسیر سورس‌کد نسخه مدرن: [`windows-app-tauri/`](file:///H:/Antigravity%20Projects/VPN%20APP/windows-app-tauri)

### ۲.۱. فایل‌های کلیدی بک‌اند Rust (`src-tauri/src/`):
1. [`main.rs`](file:///H:/Antigravity%20Projects/VPN%20APP/windows-app-tauri/src-tauri/src/main.rs):
   - نقطه ورود اپلیکیشن، کانفیگ Tauri Builder، مدیریت پلاگین Single Instance، مقداردهی اولیه System Tray و ثبت هندلرهای سیستم‌عامل.
2. [`commands.rs`](file:///H:/Antigravity%20Projects/VPN%20APP/windows-app-tauri/src-tauri/src/commands.rs):
   - رابط IPC بین فرانت‌اند و کدهای سیستمی Rust.
   - فرامین اتصال و قطع: `vpn_connect` و `vpn_disconnect`.
   - پروکسی سیستم: `set_system_proxy` که رجیستری ویندوز را در آدرس `HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings` تغییر می‌دهد (`ProxyEnable`، `ProxyServer` و لیست بای‌پس ایران در `ProxyOverride`).
   - تست پینگ پیشرفته: توابع `singbox_batch_real_delay` و `singbox_test_profile_real_delay`.
   - دریافت سابسکریپشن: `subscription_fetch` (دریافت اطلاعات ترافیک `Upload/Download/Total/Expire` از هدرهای سرور و دکود کانفیگ‌های Base64).
   - مدیریت دسترسی ادمین: `vpn_is_elevated` جهت بررسی دسترسی برای فعالسازی آداپتور مجازی Wintun.
3. [`singbox.rs`](file:///H:/Antigravity%20Projects/VPN%20APP/windows-app-tauri/src-tauri/src/singbox.rs):
   - تولیدکننده کانفیگ پویا برای `sing-box.exe`.
   - نگاشت انواع پروتکل‌ها (VLESS Reality, WS, XHTTP, gRPC, Trojan, VMess).
   - تولید کانفیگ تست پینگ دسته‌ای (`build_singbox_batch_test_config`) با پورت‌های مستقل Inbound برای تست همزمان.
   - اسپاون و مانیتورینگ پروسه `sing-box.exe run -c <config_path>` و هندل کردن لاگ‌ها و کرش‌ها.
4. [`openconnect.rs`](file:///H:/Antigravity%20Projects/VPN%20APP/windows-app-tauri/src-tauri/src/openconnect.rs):
   - اجرای `openconnect.exe` با اسکریپت `vpnc-script-win.js` و برقراری ارتباط با سرورهای Cisco AnyConnect.
5. [`state.rs`](file:///H:/Antigravity%20Projects/VPN%20APP/windows-app-tauri/src-tauri/src/state.rs):
   - ساختار `AppState` برای مدیریت وضعیت همزمان تانل در حافظه (Mutex، وضعیت اتصال، پینگ لایو، و متوقف‌سازی پروسه‌های فرزند).

### ۲.۲. فرانت‌اند React و سیستم تست Real Delay (مشابه V2rayN):
- **نحوه عملکرد تست تاخیر واقعی (Real Delay):**
  - در نسخه‌های اولیه از TCP Ping استفاده می‌شد که صرفاً زمان برقراری کانکشن به آی‌پی سرور را می‌سنجید و فیلتر بودن تانل یا تاخیر واقعی تبادل دیتا را نشان نمی‌داد.
  - برای حل این مشکل، موتور تست تاخیر V2rayN پیاده‌سازی شد: برای پروفایل‌ها Inboundهای محلی SOCKS/HTTP تعریف می‌شود، پروسه تست موقت اجرا شده، با سرور هندشیک کامل TLS صورت گرفته، و درخواست واقعی `GET http://www.gstatic.com/generate_204` با هدر `Proxy-Connection: keep-alive` ارسال می‌شود. زمان دریافت اولین بایت (TTFB) دقیقاً به عنوان Real Delay ثبت می‌گردد.
  - جهت جلوگیری از درگیر شدن سوکت‌های ویندوز، سیستم **Staggered Batch Ping** پیاده شد که با فواصل میلی‌ثانیه‌ای تست‌ها را شلیک می‌کند.
  - کلید میانبر `Ctrl+R` و دکمه تست روی هر کارت برای سنجش آنی تاخیر قرار دارد.

---

## ۳. کالبدشکافی معماری نسخه اندروید (Android Client Architecture)

مسیر سورس‌کد اندروید: [`app/`](file:///H:/Antigravity%20Projects/VPN%20APP/app)

### ۳.۱. ماژول‌های اساسی هسته شبکه (`app/src/main/java/com/vpnapp/vpn/`):
1. [`SingBoxConfigGenerator.kt`](file:///H:/Antigravity%20Projects/VPN%20APP/app/src/main/java/com/vpnapp/vpn/singbox/SingBoxConfigGenerator.kt):
   - تولیدکننده ساختار JSON استاندارد sing-box 1.12+.
   - **آرایش DNS:**
     - ایندکس ۰: سرور `proxy-dns` از نوع `tcp://8.8.8.8:53` با `detour: "proxy"` (به عنوان پیش‌فرض الزامی در هسته).
     - ایندکس ۱: سرور `fakeip` با رنج آی‌پی `198.18.0.0/15` جهت پاسخ‌دهی فوری (0ms).
     - ایندکس ۲: سرور `direct-dns` با آی‌پی `178.22.122.100` برای دامنه‌های ایرانی بدون `detour` مستقیم (برای پیشگیری از خطای Empty Direct Outbound).
   - **قوانین مسیردهی (Routing Rules):**
     - اسنیفرهای فعال: `["http", "tls", "quic", "dns"]`.
     - ربودن پورت ۵۳: `{"port": [53], "action": "hijack-dns"}` تا هیچ کوئری DNS توسط اندروید نشت نکند.
     - مسدودسازی QUIC: بستن پورت `443` پروتکل `udp` تا یوتیوب فوراً به TCP HTTP/2 سوئیچ کند.
     - پشتیبانی کامل از VLESS با قابلیت `packet_encoding: "xudp"` جهت عبور ترافیک UDP.
2. [`SingBoxEngine.kt`](file:///H:/Antigravity%20Projects/VPN%20APP/app/src/main/java/com/vpnapp/vpn/singbox/SingBoxEngine.kt):
   - پیاده‌سازی اینترفیس `io.nekohasekai.libbox.PlatformInterface`.
   - فراخوانی `protectSocket(fd)` برای محافظت از سوکت‌های خروجی و جلوگیری از افتادن ترافیک هسته در لوپ VPN.
   - **اصلاح پرچم‌های POSIX:** بازگرداندن مقادیر `IFF_UP | IFF_RUNNING` به هسته Go runtime تا کارت شبکه‌های Wi-Fi و Cellular را فعال تشخیص دهد.
   - استفاده از `NET_CAPABILITY_NOT_RESTRICTED` در Network Callback برای دریافت اینترفیس فیزیکی اصلی گوشی.
3. [`VpnConnectionService.kt`](file:///H:/Antigravity%20Projects/VPN%20APP/app/src/main/java/com/vpnapp/vpn/VpnConnectionService.kt):
   - سرویس پس‌زمینه اندروید که چرخه حیات اتصال را هدایت می‌کند.
   - ایجاد آداپتور TUN با `VpnService.Builder`، تخصیص آی‌پی `172.19.0.1/30` و MTU بهینه 1400.
   - اطلاع‌رسانی لایو ترافیک مصرفی و سرعت آپلود/دانلود به UI از طریق `BroadcastReceiver`.

---

## ۴. چالش‌های فنی عمیق حل‌شده (Critical Engineering Solutions)

| مشکل مشاهده‌شده | علت ریشه‌ای در هسته شبکه | راه‌حل مهندسی اعمال‌شده |
| :--- | :--- | :--- |
| **خطای `Read timed out` روی اینترنت همراه (ایرانسل/همراه اول)** | عدم عبور بسته‌های UDP بر بستر VLESS و مسدود بودن کوئری‌های DNS | فعالسازی `packet_encoding: "xudp"` روی تمام اوت‌باندهای VLESS/VMess و اضافه کردن قانون هایجک پورت 53 UDP. |
| **خطای Fatal در شروع sing-box 1.12+:** `default server cannot be fakeip` | در نسخه‌های جدید sing-box سرور اول آرایه DNS باید یک سرور قابل رزولوت باشد | جابجایی سرورها به نحوی که `proxy-dns` در ایندکس ۰ و `fakeip` در ایندکس ۱ قرار گیرد. |
| **خطای کرش:** `detour to an empty direct outbound makes no sense` | سرور `direct-dns` تلاش می‌کرد به اوت‌باند خالی `direct` دیتور کند | حذف `put("detour", "direct")` از تعریف `direct-dns` در کلاس `SingBoxConfigGenerator.kt`. |
| **تشخیص اشتباه قطع بودن اینترنت در هسته Go:** `interfaces down` | در متد `getInterfaces` در لایه Java پرچم‌های شبکه با مقدار `0` پاس داده می‌شد | نگاشت وضعیت رابط‌های اندروید به بیت‌ماسک‌های استاندارد POSIX (`IFF_UP \| IFF_RUNNING`). |
| **لوپ شدن اتصال و قطع مداوم سوکت** | ثبت شدن اینترفیس مجازی `tun0` به عنوان اینترفیس پیش‌فرض گوشی | فیلتر کردن Network Callbackها با متد `addCapability(NET_CAPABILITY_NOT_RESTRICTED)`. |
| **تفاوت پینگ با V2rayN در نسخه ویندوز** | استفاده از تست خام TCP Socket در برابر تست کامل لایه اپلیکیشن در V2rayN | ساخت موتور تست با ارسال درخواست `GET generate_204` به گوگل روی پورت اختصاصی SOCKS با قابلیت Keep-Alive. |
| **بافرینگ شدید ویدیوی یوتیوب در موبایل** | ارسال بسته‌های QUIC بر بستر UDP که در ایران با افت پکت شدید مواجه می‌شود | مسدودسازی هوشمند ترافیک UDP 443 در هسته sing-box تا مرورگر و اپ به سرعت به TCP HTTP/2 بازگردند. |

---

## ۵. تاریخچه نسخه‌ها و تغییرات (Changelog)

### Android 1.3.68 / versionCode198 — اسکن و اشتراک‌گذاری QR و ثبات DNS، 2026-10-08

- نتیجهٔ تست گوشی، ۸ اکتبر ۲۰۲۶: پس از تحویل APK1.3.68 در ادامهٔ گزارش کامنت‌های Instagram روی Dallas/Gozar، کاربر گفت «دمت گرم درست شد». رفع مشکل گزارش‌شده روی گوشی از طرف کاربر تأیید شد. این نتیجه، تأیید کاربر است؛ تست مستقل حساب توسط توسعه‌دهنده انجام نشده و ثابت نمی‌کند تغییر نگاشت FakeIP تنها علت بوده است. timeoutهای آزمایش شبیه‌ساز در گزارش زیر برای پیگیری تاریخی حفظ شده‌اند.
- Add → Scan QR، V2Ray → Scan QR و Add Sub → Scan QR یک اسکنر portrait داخلی با ZXing Android Embedded4.3.0 وcore3.5.3 باز می‌کنند. CAMERA فقط پس از انتخاب Scan QR درخواست می‌شود؛ نبود دوربین، رد مجوز و لغو اسکن رسیدگی دارند. CAMERA feature اجباری نیست. CaptureActivity چرخهٔ دوربین و decoding را مدیریت می‌کند؛ QR فقط محلی پردازش می‌شود، تصویر دوربین ذخیره/آپلود نمی‌شود.
- نتیجهٔ QR و کلیپ‌بورد از ShareLinkCodec.parseImport عبور می‌کنند. لینک پروفایل قبل از ذخیره نام/پروتکل/سرور را نشان می‌دهد؛ HTTP(S) پیش‌نمایش ساب و نام اختیاری دارد و تنها پس از Import دانلود می‌شود. QRهای دیگر، لینک نامعتبر، پورت خارج بازه و auth خالی رد می‌شوند. Force/Smart XHTTP همچنان از addProfile قبلی اعمال می‌شود.
- دکمهٔ Share کنار هر کارت و Share subscription در ویرایش ساب، دیالوگ QR و Copy link / Share link / Share QR image باز می‌کند. کلیپ‌بورد full link و sensitive flag دارد. PNG از cache/shared-qr با FileProvider غیرexported و فقط همان مسیر، content URI و مجوز موقت خواندن ارسال می‌شود؛ دسترسی storage درخواست نمی‌شود. QR سفید/سیاه با quiet zone، UTF-8 وECC M است؛ لینک بیش از ظرفیت QR همچنان کامل قابل کپی و اشتراک متنی است. ساخت QR وPNG روی thread پس‌زمینه انجام می‌شود.
- خروجی VLESS/VMess/Trojan/Shadowsocks/Hysteria2 لینک همان پروتکل است؛ IPv6، credential، نام فارسی، + و% وtransport، XHTTP extra/mode، TLS/Reality، VLESS encryption وVMess cipher/alterId حفظ می‌شوند. خروجی OpenConnect/SSTP با scheme همان پروتکل، username/password وinsecure/DTLS/native/MTU است؛ round-trip داخل SecureVPN پشتیبانی می‌شود، سازگاری این دو scheme با تمام کلاینت‌های دیگر ادعا نمی‌شود. Smart policy محلی/شناسه‌ها/آمار/تاریخ به گیرنده صادر نمی‌شوند؛ برای XHTTP mode واقعی/موفق صادر می‌شود و سیاست import گیرنده مستقل است.
- parser برای round-trip اصلاح شد: fragment URI دوباره URLDecode نمی‌شود (نام‌های شامل%یا+ خراب می‌شدند)، bracketهای IPv6 حذف می‌شوند، gRPC serviceName خوانده می‌شود وVMess aid/scy/extra وallowInsecure از لینک نگه داشته می‌شوند. Hysteria2 insecure صریح خوانده می‌شود؛ پیش‌فرض قبلی بدونپارامتر حفظ شد.
- نسخه وUI به1.3.68/code198 افزایش یافت؛ کتابخانهٔ هسته، MTU وWindows تغییر نکردند. علاوه بر QR، persistence نگاشت FakeIP اصلاح شد.
- بررسی Dallas ساب Gozar: پروفایل محلی VLESS/XHTTP باTLS وALPN=h2 وextra مربوط بهpadding بود. مقایسهٔ Desktop با sing-box1.14.2-lx.11 وXray26.3.27، درauto وstream-up: هرچهار URL (generate_204، robots اینستاگرام، i.instagram.com/api/v1 وgraph.instagram.com) پاسخ HTTP دادند؛ UDP/DNS از داخل SOCKS نیز درهرچهار حالت پاسخ معتبر داشت. 404/400 ویک500 پاسخ سرور API بدونورود هستند، تأیید کامنت یا حساب نیستند. نتایج بدونcredential در scratch/dallas-2026-10-08/results.json هستند.
- یک ایراد مشخص DNS بازتولید شد: FakeIP همان دامنه در دو worker متوالی و ترتیب متفاوت تخصیص از198.18.0.3 به198.18.0.5 عوض شد. اپ‌های باز می‌توانند پاسخ IP قبلی را در حافظه نگه دارند و بعد ازتعویض VPN به نگاشت اشتباه/ناموجود برسند. experimental.cache_file با enabled وstore_fakeip فعال شد؛ مسیر مطلق context.noBackupFilesDir/sing-box-fakeip.db، مشترک بین کانفیگ‌ها وخصوصی اپ است، درbackup اندروید وارد نمی‌شود. مسیر نسبی قبلاً به‌دلیل permission حذف شده بود؛ این مسیر از working directory هسته مستقل است. صرفاً نگاشت FakeIP ذخیره می‌شود؛ store_dns فعال نشده تا پاسخ‌های واقعی DNS بین سرورها بی‌جهت نگه نمانند. تست پینگ مستقل mixed-inbound این فایل را استفاده نمی‌کند.
- آزمون پیش‌ازاصلاح در scratch/android-1.3.68-fakeip-before.log باخطای مقایسهٔ آدرس شکست خورد؛ پس‌ازاصلاح پنج restart هسته باسرورfixtureمحلی، چنددامنهٔ جدید درهرround وDNS UDP ازتونل واقعی، آدرس همان دامنه ثابت ماند وexitlookup/latency کارکردند. آماده‌شدن شبکهٔ VPN پیش‌شرط درخواستDNS شد؛ broadcast CONNECTED می‌تواند زودتر ازانتخاب default network برسد وبدوناین‌انتظار یکquery بهDNS بیرونی رفتهNXDOMAIN گرفت. این انتظار اصلاح تست است؛ خودش به‌عنوان علت قطعی Instagram گزارش نشده.
- آزمون نهایی: 34unit، 16instrumentation یکپارچه و1instrumentation اضافی تغییر زندهٔ routing/قطع و وصل همگی پاس شدند. مسیر دوربین باQR مصنوعی، رد دسترسی وretry/تأیید، عدمذخیره قبل ازImport، round-trip هفت پروتکل، خواندنPNG ازFileProvider، clipboard sensitive وdecode پیکسل‌هایQR درهردوتم بررسی شدند. oversized QR کپی/اشتراکمتنی را ازکارنمی‌اندازد. R8/minify وlintVitalRelease پاس شدند.
- چالش‌های تستQR: شبیه‌ساز اولیهAPI37 باEspresso قدیمی خطای InputManager داشت؛ آزمون نهایی رویAPI34 اجرا شد. imagefile camera باpath دارایفاصله وviewport/crop ورودی به‌درستی QR را نشان نمی‌داد؛ فایل تست به مسیر بدونفاصله منتقل وQR512px درcanvas سفید1920 باoffset مناسب گذاشته شد. flagهای user-fixed مجوز بینتست‌ها پاک شدند. اسکن واقعی API34 سپس پاس شد؛ تست منطق بافرض decode موفق گزارش نشده است. دیالوگ اشتراک160dp وpreview لینک دودخط است تا Copy/Share ازابتدا دیده شوند؛ محتوای خروجی وPNG768px کامل هستند. PixelCopy درتغییرتم ممکن است زودتر ازhardware redraw snapshot بدهد؛ خود QR نمایش‌داده‌شده درهرتم decode و اعتبارسنجی شد.
- آزمون تکمیلی نگاشت معکوس نیز پاس شد: در هر پنج اتصال، با socket به FakeIP نگه‌داشته‌شده وصل شدیم و HTTP Host هم همان IP بود تا sniffing نام اصلی را بازیابی نکند؛ سرور fixture نام دامنهٔ صحیح را در هدر VLESS دریافت کرد. تست اولیهٔ HttpURLConnection به‌دلیل منع cleartext اندروید متوقف شد و فقط ابزار تست به socket محلی تغییر کرد؛ سیاست HTTP اپ تغییر نکرد. لاگ نهایی scratch/android-1.3.68-fakeip-after.log شامل OK (1 test) است.
- محدودیت Dallas: باگ تغییر نگاشت FakeIP تأیید و اصلاح شده است، ولی اینکه تنها علت نیامدن کامنت‌های حساب کاربر باشد هنوز ثابت نشده؛ endpoint بدونlogin جای تست خودcomments را نمی‌گیرد. پس‌ازنصب، یکبار Instagram را کامل ببند و دوباره باز کن تاFakeIPهای ذخیره‌شده ازنسخهٔ قبلی کنار گذاشته شوند؛ سپس Dallas وقطع/وصل را باهمان حساب/اینترنت مقایسه کن. درصورتباقی‌ماندن مشکل، trace DNS/TCP/UDP همان گوشی وکانفیگ دقیق v2rayNG لازم است؛ بدونشاهد QUIC یاMTU سراسری تغییر داده نشد.
- وضعیت دقیق تست واقعیDallas: قبل ازاصلاح، stream-up رویریلیز ازTUN واقعی بههرسه endpoint جوابداد وping209ms/PublicIPUS داشت. دربیلدنهایی، باmodeواقعی auto (generated_mode=auto)، دوendpoint اینستاگرامtimeout وgraph400 بود. سناریوی stream-up/reconnect هم رویبررسی endpointها شکست خورد؛ بنابراین موفقیت تستثباتDNS با موفقیت کامنت‌ها یکی نیست وتمام timeoutهایDallas رفع‌شده گزارش نمی‌شوند. Desktopمجدداً درهردوهسته وmodeها HTTP/UDP پاسخ داد؛ اختلاف AndroidTUN/مسیرشبکه هنوز نیازمند trace گوشی است. ابزار قدیمی mode_override تنهاv2rayType را عوض می‌کرد وoverride ذخیره‌شده می‌توانست آنرا overwrite کند؛ ابزار اصلاح شد وgeneratedmode باخواستهٔ تست assert می‌شود. کاربر درپاسخ۸اکتبر گفت فعلاً APK را بده تاخودش رویگوشی تست کند؛ تستخودحساب وcomments انجام نشد.
- APK نهایی: [SecureVPN-v1.3.68.apk](<H:/Antigravity Projects/VPN APP/SecureVPN-v1.3.68.apk>)، arm64-v8a، **36,078,148 بایت**، حدود34.41MiB، افزایش179,284بایت نسبت به67. SHA256 `F5EC40C67E295906F5740149D9B46B982B556156A6C562B0B16206CFC51B51A6`. apksigner گواهی قبلی `dfd5d057e7cd895e267b8a2183eb6d7f4e4e5103262bccb8e643a44e025ace62` را تأیید کرد؛ نصب روی نسخهٔ قبلی ممکن است. شواهد محلی: scratch/android-1.3.68-build.log، api34-tests.log، routing-test.log، qr-pixels.log، qr-release.log وپوشه scratch/dallas-2026-10-08. سورسAndroid وAPK مطابق ignore ریشه محلی‌اند؛ این درخواست انتشارGitHub نداشت.
- منابع رسمی پیاده‌سازی: [ZXing Android Embedded](https://github.com/journeyapps/zxing-android-embedded)، [Android FileProvider](https://developer.android.com/reference/androidx/core/content/FileProvider)، [Sensitive clipboard](https://developer.android.com/develop/ui/views/touch-and-input/copy-paste#sensitive-content)، [sing-box cache_file/store_fakeip](https://sing-box.sagernet.org/configuration/experimental/cache-file/). برای تست واقعی مسیر دوربین می‌توان [imagefile camera emulator](https://developer.android.com/studio/run/emulator-commandline) را باQR مصنوعی به کار برد.

### Android 1.3.67 / versionCode197 — پینگ تازه و کارت‌های کوچک‌تر، 2026-10-07

- با شروع تست، نتیجهٔ قبلی تمام پروفایل‌های هدف و selectedProfile فوراً پاک می‌شود. تست‌ها پشت‌سرهم اجرا می‌شوند؛ صف تست، پروفایل در حال تست و تعداد تکمیل‌شده در StateFlow نمایش داده می‌شوند. spinner فقط هنگام تست فعال است؛ کارت‌های منتظر «Queued» دارند. دکمهٔ Ping حین تست غیرفعال است تا ضربهٔ تکراری صف جدا نسازد.
- generation و cancellation از اعمال نتیجهٔ دور قبلی جلوگیری می‌کنند؛ failure مقدار -1 ثبت می‌کند و حالت busy در finally پاک می‌شود. نتیجهٔ پروفایلی که حین تست ویرایش یا با refresh عوض شده اعمال نمی‌شود. هنگام اتصال، تست لیست فقط latency تونل فعال را می‌گیرد؛ هستهٔ آزمایشی موازی با VPN ساخته نمی‌شود. انتخاب کارت دیگر هویت تست تونل فعال را عوض نمی‌کند.
- لمس ردیف سرعت/حجم، دیالوگ دانلود، آپلود و مجموع حجم همین اتصال را باز می‌کند؛ اعداد زنده‌اند و شمارندهٔ کل عمر اپ محسوب نمی‌شوند.
- تاریخ روی کارت زمان آخرین اتصال بود؛ نمایش آن و formatter حذف شد ولی timestamp ذخیره‌شده حفظ شد. عنوان کارت titleSmall و حداکثر2خط است، ستون متن وزن مستقل دارد تا دکمه‌های ویرایش/حذف بیرون نروند.
- هسته، MTU، routing، Windows و فونت سیستم گوشی تغییر نکردند.
- تأیید نهایی67: 34 تست JVM و5 تست instrumentation روی emulator API34 موفق بودند؛ پاک‌شدن فوری نتایج، تکرار تست با probe لغوشده، failure و رفع busy، نام دقیقاً2خطی در عرض360dp/font1.2، حذف تاریخ و نمایش spinner به‌جای پینگ قبلی، دیالوگ ترافیک در تم روشن/تیره و رگرسیون‌های ساب/اعلان پوشش داده شدند. تصاویر Home به‌صورت محلی بررسی شدند. Release با R8 روی شبیه‌ساز نصب شد و MainActivity بدون crash اجرا شد؛ تست واقعی اتصال/سرعت شبکه روی گوشی در این نسخه انجام نشده است.
- APK نهایی: [SecureVPN-v1.3.67.apk](<H:/Antigravity Projects/VPN APP/SecureVPN-v1.3.67.apk>)، arm64-v8a، **35,898,864 بایت**، حدود34.24MiB؛ افزایش3,172بایت نسبت به66. SHA256 `A17A47030FE25AAC6296B88096A609CD06E5971F84E5EC583C698602181E1842`. apksigner امضای67و66را یکسان تأیید کرد: `dfd5d057e7cd895e267b8a2183eb6d7f4e4e5103262bccb8e643a44e025ace62`؛ APK روی نسخهٔ موجود قابل ارتقاست، نصب روی گوشی به کاربر واگذار شد.
- شواهد محلی: scratch/android-1.3.67-build.log، scratch/android-1.3.67-instrumentation.log، scratch/android-1.3.67-home-light.png وhome-dark.png. سورس Android وAPK طبق .gitignore ریشه وارد Git ویندوز نمی‌شوند؛ انتشار GitHub در این درخواست انجام نشد.

### Android 1.3.66 / versionCode196 — صفحهٔ اصلی فشرده و ساب، 2026-10-07

- طبق درخواست کاربر، توسعه دوباره به Android منتقل شد؛ Windows2.0.37 و هسته‌ها تغییر نکردند.
- MainActivity.onStart رفرش تمام ساب‌های ذخیره‌شده را در پس‌زمینه درخواست می‌کند؛ برگشت از پس‌زمینه نیز رفرش می‌کند. ViewModel guard جلوی تکرار در چرخش صفحه و jobهای هر ساب جلوی هم‌پوشانی را می‌گیرند. حداکثر3دریافت هم‌زمان؛ موفقیت/شکست در لاگ و وضعیت refresh در UI. رفرش دیگر خودکار همهٔ پینگ‌ها را اجرا یا VPN را restart نمی‌کند. قطع شبکه، فهرست قبلی را نگه می‌دارد؛ URL و حذف/ویرایش حین دریافت دوباره بررسی می‌شوند.
- SubscriptionProfiles.merge شناسهٔ محلی، زمان ساخت/آخرین اتصال و override دستی XHTTP را حفظ می‌کند؛ دادهٔ تازهٔ سرور وارد می‌شود و نتیجهٔ smart/ping با تغییر endpoint معتبر نمی‌ماند. نام‌های تکراری یک‌به‌یک با endpoint تطبیق می‌یابند. این اصلاح برای رفرش هر بار ضروری بود؛ parser قبلاً UUID تازه می‌داد و selected profile به اول لیست می‌پرید.
- فیلتر ساب در SharedPreferences vpn_profiles با selected_subscription_id ذخیره می‌شود؛ در بازشدن/بازگشت از تنظیمات همان ساب می‌ماند و chip آن به دید می‌آید. حذف همان ساب به All برمی‌گردد؛ پروفایل‌ها پاک نمی‌شوند.
- نام کانفیگ اصلی از session/service و profile_id نمایش داده می‌شود، مستقل از انتخاب کارت بعدی. تمام broadcastهای Connected و RequestState شناسه/نام/پروتکل دارند؛ وضعیت سرویس در هر onStart UI دوباره خوانده می‌شود. کانفیگ حذف‌شده از ساب، نام session فعال را مخفی نمی‌کند.
- UI: دکمهٔ108dp کنار وضعیت و نام کانفیگ/ساب/زمان؛ حذف Private IP و Transport فقط از صفحه؛ Public IP و Ping در کارت کوچک، Origin IP و MTU در ردیف پایین؛ سرعت دانلود/آپلود و مجموع حجم در یک ردیف. نسخه به بالای صفحه منتقل، فاصله‌ها کمتر، لاگ با لمس باز/بسته و FAB تکراری حذف شد. تم روشن/تیرهٔ موجود حفظ شد و انیمیشن مداوم جدید اضافه نشد.
- اعلان سرویس ongoing و autoCancel=false و onlyAlertOnce است. اندروید14به‌بعد حتی ongoing را در حالت unlocked قابل سوایپ می‌کند؛ deleteIntent به همان سرویس برمی‌گردد و فقط برای session فعلی در حالت connecting/connected اعلان را repost می‌کند. در قطع، shutdown یا intent متعلق به session قدیمی، VPN دوباره وصل نمی‌شود و اعلان برنمی‌گردد. این راهکار بازیابی اعلان است، ادعای ممنوع‌شدن قطعی gesture در تمام OEMها نیست؛ مجوز/کانال خاموش‌شده توسط کاربر هم از اپ قابل اجبار نیست. [مرجع رسمی](https://developer.android.com/about/versions/14/behavior-changes-all#non-dismissable-notifications).
- تأیید نهایی66: 34 تست JVM و3 تست instrumentation روی emulator API34 گذشتند (Home360dp وfont1.2 در هر دو تم، foreground refresh/فیلتر و notification flags). Release با R8 نصب و اجرا شد. SecureVPN-v1.3.66.apk، arm64، 35,895,692بایت؛ SHA256 `CD659654104B30656347C4938081732836552D65ED468DF8211E948AC741B30B`؛ همان گواهی نسخه65. آزمون VPN و gesture اعلان روی تمام OEMها انجام نشده. درخواست بازگردانی font_scale شبیه‌ساز از1.5به1.0 در پایان66 توسط automatic approval review به علت سقف مصرف رد شد و اجرا نشد.
- خطای اولیه Gradle: TEMP ابزار sandbox بیش از حد طولانی بود و JDK UnixDomainSockets با Invalid argument: connect شکست خورد. انتخاب JDK17 و TEMP/TMP و jdk.net.unixdomain.tmpdir کوتاه داخل scratch/jtmp فقط برای پردازش build، مشکل اتصال daemon را حل کرد؛ IPv4 به‌تنهایی کافی نبود. هیچ تنظیم سیستمی تغییر نکرد.

### Windows v2.0.37 — بایپس و دانلود موازی، 2026-10-06

- گزارش کاربر: هنگام ورود IP بایپس پنجره‌ای مکرراً باز/بسته می‌شود؛ دامنه نیز همان مسیر را داشت. save روی blur حتی آرایهٔ بدون تغییر را ارسال می‌کرد؛ provider صرف وجود کلید routing را «تغییر» فرض و connect دوباره می‌کرد. taskkill بدون CREATE_NO_WINDOW می‌توانست پنجره/فوکوس را جابه‌جا کند و blur مجدد تولید کند.
- provider اکنون مقادیر واقعی را با settingsRef مقایسه می‌کند؛ بدون تغییر هیچ ذخیره/اتصال مجدد انجام نمی‌شود. merge بیرون updater تابع setState است، snapshot جدید فوراً در ref نگهداری می‌شود و تغییر هم‌زمان IP/دامنه از بین نمی‌رود. routing در یک صف apply انجام می‌شود؛ blur+Save همان Promise را انتظار می‌کشند، عملیات هم‌زمان connect ایجاد نمی‌کنند و آخرین snapshot بعد از عملیات جاری اعمال می‌شود.
- blur ناشی از خروج فوکوس از خود اپ، متن نیمه‌ویرایش‌شده را live apply نمی‌کند؛ Save صریح همچنان کار می‌کند. پیام Applied Live بعد از پایان عملیات موفق نمایش داده می‌شود؛ در خطا، تنظیمات ذخیره می‌شوند ولی پیام reconnect لازم است. تایمرهای Saved محدود به دو کادرند، هنگام خروج پاک می‌شوند و پاسخ دیررس روی screen بسته‌شده setState نمی‌کند. label دسترس‌پذیر برای کادرها/Save اضافه شد.
- taskkillهای بستن PID خود اپ و فرمان net session به helper hidden_command منتقل شدند که در Windows از CREATE_NO_WINDOW استفاده می‌کند. نصب/UAC دور زده نشده است؛ رفتار GUI هسته تغییر نکرده و آزمون مستقیم روی پنجرهٔ Administrator انجام نشده است.
- دانلود خودکار فایل‌های حداقل8MiB اکنون Range0-0 را واقعاً بررسی می‌کند؛ در پشتیبانی معتبر، چهار اتصال HTTP/1.1، قطعه‌های2MiB و handle/seek مستقل در فایل preallocated استفاده می‌شوند. هر قطعه دو تلاش،90ثانیه سقف درخواست و20ثانیه سقف توقف دریافت دارد. به‌جای clone کردن handle با offset مشترک، هر worker فایل را جدا باز می‌کند.
- Range باید206، Content-Range دقیق شامل total و encoding identity داشته باشد؛ strong ETag در صورت وجود با If-Range منتقل می‌شود. URL نهایی CDN از redirect معتبر client گرفته می‌شود؛ توکن انتشار داخل اپ وجود ندارد. در خطا/عدم پشتیبانی، همهٔ workerها abort/reap و سپس فایل برای دانلود تک‌اتصال truncate می‌شود. retry پیشرفت را دوبار نمی‌شمارد و بیشتر از100درصد گزارش نمی‌شود.
- بعد از flush/sync، SHA256 روی کل فایل مونتاژشده خوانده و اندازه/hash تأیید می‌شوند؛ hash قطعه‌ها به‌هم چسبانده نمی‌شود. فایل ناقص/اشتباه جای installer تأییدشده را نمی‌گیرد و اجرا نمی‌شود. فایل‌های کوچک مستقیم تک‌اتصال می‌مانند.
- مقایسهٔ زنده بدون توکن، با همان installer36 به اندازه36,785,885بایت و همان Client/شبکه: تک‌اتصال86.47ثانیه،3.40Mbps میانگین؛ موازی واقعاً Parallel،12.52ثانیه،23.51Mbps میانگین. SHA256 هر دو صحیح بود؛ حدود6.91برابر بهبود در این اجرا، نه تضمین همیشگی. اجرای مستقل production downloader نیز همین فایل را10.9ثانیه و با hash صحیح دریافت کرد.
- تست رفتاری React: blur بدون تغییر، blur+Save، صف IP سپس دامنه، حفظ هر دو مقدار، blurهای تکراری بعد از apply و خروج فوکوس از اپ پاس شدند؛ تست‌های قبلی پینگ/حفظ ساب نیز پاس‌اند.22تست Rust موفق،5تست شبکه/fixture پیش‌فرض ignored؛ تست هم‌زمانی Range، tail غیرهم‌اندازه، Range نادیده‌گرفته، header خراب، قطعهٔ ناقص/retry، و حفاظت SHA/installer قبلی پاس شدند. TypeScript پاس شد؛ Release build و نصب‌کننده37 موفق‌اند.
- نصب‌کنندهٔ نهایی: [SecureVPN-v2.0.37-Setup.exe](<H:/Antigravity Projects/VPN APP/SecureVPN-v2.0.37-Setup.exe>)، x64، **36,849,111 بایت**، حدود35.14MiB، SHA256 `A3F443DC2A11BF378CFE5C3306228E0C710D11F10C4C436B0348C28D6AAE39ED`.
- تصویر جدید نصب36 را تأیید می‌کند؛ روش نصب و دیدن نشان Update صریحاً تأیید نشده. دانلود خود37 از نسخهٔ نصب‌شده36 همچنان downloader قدیمی36 را استفاده می‌کند؛ دانلود موازی پس از نصب37 برای آپدیت‌های بعدی فعال است. طبق درخواست پیشین،37 اول روی GitHub منتشر می‌شود و قبل از آزمون نشان36 دستی نصب نمی‌شود.
- Android، core1.14.2-lx.11 و تنظیمات MTU/DNS اتصال اصلی تغییر نکردند؛ توکن/fixtureهای خصوصی و فایل‌های نامرتبط وارد Git نمی‌شوند.
- درخواست تکمیلی همین نسخه: دکمهٔ Check for Updates در پایین Sidebar همیشه در دسترس است؛ به‌جای بازکردن صفحهٔ Releases، metadata را با backend واقعی بررسی می‌کند. Checking، Up to date و خطا نمایش داده می‌شوند؛ با پیدا شدن نسخهٔ جدید، دکمه به Update تبدیل می‌شود. بررسی نصب خودکار انجام نمی‌دهد؛ نصب با کلیک بعدی کاربر است. دکمهٔ Settings/About همین مسیر را حفظ می‌کند و footer برای متن کامل دو ردیف دارد. تست رفتاری، بررسی دستی دوم پس از نبود آپدیت، قفل هنگام بررسی و نصب فقط با کلیک را تأیید کرد.
- مرجع semantics Range/206 و If-Range: [RFC9110](https://www.rfc-editor.org/rfc/rfc9110.html#section-14)، [If-Range](https://www.rfc-editor.org/rfc/rfc9110.html#section-13.1.5).

- انتشار37 تکمیل شد: سورس `c2d3e76c3869f34c5eb1b5995f69034fd1889769` روی main پوش و tag v2.0.37 روی همان commit تأیید شد. [ریلیز عمومی37](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.37) و [installer](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.37/SecureVPN-v2.0.37-Setup.exe)، 36,849,111بایت، SHA256 `A3F443DC2A11BF378CFE5C3306228E0C710D11F10C4C436B0348C28D6AAE39ED`. فایل draft قبل از عمومی‌شدن دانلود مجدد و hash، سپس digest/اندازه/tag عمومی تأیید شدند. دکمهٔ Check for Updates هم در همان build نهایی37 است؛ React workflow و TypeScript بعد از افزودن آن مجدداً پاس شدند.
- آزمون خودکار کلیک Update در نسخهٔ نصب‌شده36 همچنان به دسترسی ابزار به اپ Administrator محدود است؛ نتیجهٔ ارتقای واقعی36به37 را تأیید نمی‌کنیم.37 دستی نصب نشده است؛ کاربر می‌تواند در36 از Settings/About > Check for Updates مسیر واقعی ارتقا را تست کند. دانلود موازی برای آپدیت‌های بعدی از37 فعال خواهد بود.

### Windows v2.0.36 — پینگ و حفظ ساب، 2026-10-06

- کاربر دانلود و نصب واقعی آپدیت35 و اتصال Hamed را تأیید کرد. تصویر جدید نسخهٔ نصب‌شده35 را نشان می‌دهد؛ دیگر وضعیت «هنوز34» جاری نیست.
- علت گیرکردن Test all: صفحه ساب انتخاب‌شده را فیلتر می‌کرد، اما provider همهٔ72پروفایل را تست می‌کرد. اکنون IDهای فهرست نمایان منتقل می‌شوند؛ All همچنان همه را تست می‌کند. پیشرفت done/total و Stop اضافه شدند؛ قفل فوری ref، دوبارکلیک/تست تکی هم‌زمان را مهار می‌کند.
- هر اجرا requestId مستقل دارد؛ event/جواب نهایی قدیمی بعد از Stop، Clear یا شروع اجرای جدید پذیرفته نمی‌شود. finally اجرای قبلی هم وضعیت اجرای تازه را پاک نمی‌کند. Cancel تا پایان توقف runner و حذف config خصوصی صبر می‌کند؛ kill_on_drop و مدیریت محدودهٔ پورت/پروفایل نامعتبر اضافه شدند.
- پینگ واقعی و زنده از مسیر مشترک latency.rs استفاده می‌کنند: gstatic، Cloudflare و Google به‌ترتیب جایگزین؛ TLS معتبر، بدون redirect، پاسخ کوچک حداکثر4KiB؛ درخواست نخست گرم می‌کند و درخواست دوم RTT کاربردی HTTP را می‌سنجد. هر درخواست3ثانیه و کل پروب9ثانیه مهلت دارد؛4کانفیگ هم‌زمان تست می‌شوند. این عدد ICMP نیست و الزاماً با مقصد آزمون سایر اپ‌ها مساوی نیست.
- تولید batch دیگر DNS هر پروفایل را در Rust سریالی resolve نمی‌کند؛ domain به core سپرده می‌شود. DNS مستقل1.1.1.1 و auto_detect_interface برای جلوگیری از استفادهٔ ناخواسته از VPN فعال در تست اضافه شدند. در تست شروع، detour به outbound direct خالی با خطای core رد شد؛ حذف آن و اتکا به auto_detect_interface شروع runner را اصلاح کرد. کانفیگ اتصال واقعی VPN/DNS/MTU و core1.14.2-lx.11 تغییر نکردند.
- پینگ زنده اولین بار خودکار اجرا می‌شود، دوره‌ای هم‌پوشانی ندارد؛ client با PID اتصال cache می‌شود و با تغییر PID/status درخواست قبلی فوراً لغو می‌شود. frontend هم generation اتصال/پروفایل دارد. Hysteria2 به پینگ زنده اضافه شد. API قدیمی server ping دیگر عدد ساختگی25ms نمی‌دهد؛ TCP واقعی می‌سنجد. OpenConnect در فهرست، TCP سرور را می‌سنجد و tooltip نوع آزمون را روشن می‌کند؛ این آزمون تأیید احراز هویت VPN نیست.
- صفحهٔ آخر با vpn-last-screen و ساب با vpn-selected-subscription ذخیره می‌شوند؛ ساب ذخیره‌شده فقط در صورت وجود پذیرفته می‌شود. بین تب‌ها و بعد از خروج/راه‌اندازی مجدد حفظ می‌شوند. storage-version همچنان1.0.6 است؛ پروفایل‌ها پاک نشده‌اند.
- دانلود updater به BufWriter1MiB تبدیل شد تا به‌ازای هر chunk نوشتن دیسک رخ ندهد؛ flush و sync قبل از SHA256/size/rename حفظ شدند. هیچ محدودکنندهٔ سرعت یا سیاست کاهش سرعت انتهای فایل در کد یافت نشد.
- آزمون محلی مسیر production:36MiB با chunkهای4KiB و انتهای غیرهم‌اندازهٔ بافر، در0.56ثانیه ذخیره/هش و پیشرفت کامل تأیید شد. دانلود عمومی installer35 با همین downloader در147.9ثانیه، هش/اندازهٔ صحیح؛ بازه‌ها1.69تا2.90Mbps، بازهٔ آخر2.10Mbps بود. افت اختصاصی انتهای دانلود در این اجرا بازتولید نشد؛ نرخ مسیر GitHub/CDN/شبکه متغیر است و این تغییر تضمین افزایش سرعت اینترنت نیست.
- آزمون زنده69کانفیگ در دو نوبت:44پاسخ معتبر،25عدم پاسخ در مهلت آزمون؛ زمان کل91.99ثانیه. چهار Hamed سالم111تا114ms پاسخ دادند؛ پنجم همچنان ناموفق بود و مشکل certificate/SNI ثبت‌شده در35 باقی است. با سه نمونهٔ ناموفق، پروب20ثانیه و DNS/IP قدیم/جدید مقایسه شد: Jup Finland S1 و Istanbul S1 در هر دو شکست خوردند؛ Armenia Yerevan در تکرار بعدی204 داد، پس نوسان شبکه نیز وجود دارد. ادعا نشده تمام timeoutها خرابی قطعی سرورند. Direct-To-Server طبق درخواست کاربر تست نشد.
- نصب‌کنندهٔ نهایی: [SecureVPN-v2.0.36-Setup.exe](<H:/Antigravity Projects/VPN APP/SecureVPN-v2.0.36-Setup.exe>)، x64، **36,785,885 بایت**، حدود35.08MiB. SHA256: `D5F74AC646B1C19644FDA4CD445A1402D3F0E8CF3D354A9A857C78EC879BDBA8`.
- دو OpenConnect هم TCP پاسخ دادند:218 و94ms.
- اعتبارسنجی نهایی:18تست Rust موفق،4آزمون شبکه/fixture پیش‌فرض ignored؛ TypeScript، React workflow و Release build موفق. تست React در سورس tests/ping-workflow.test.tsx، دستور npm run test:workflows؛ دامنهٔ ساب، Stop، جواب دیررس، کلیک تکراری، حفظ انتخاب با جابه‌جایی/راه‌اندازی و تغییر اتصال را بررسی می‌کند. react-test-renderer فقط devDependency است و داخل اپ بسته‌بندی نمی‌شود.
- ابتدا push و انتشار36 روی GitHub، سپس بررسی تشخیص Update در35؛ نسخهٔ جدید قبل از آن دستی نصب نمی‌شود. Android تغییر نکرده و فایل‌های خصوصی/توکن/fixture وارد Git نشده‌اند.

- انتشار36 تکمیل شد: سورس `057dd859b4158c8e1e160ceaf4e335be0b9d598b` روی main پوش و tag v2.0.36 روی همان commit تأیید شد. [ریلیز عمومی36](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.36) و [installer](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.36/SecureVPN-v2.0.36-Setup.exe)، 36,785,885بایت، SHA256 `D5F74AC646B1C19644FDA4CD445A1402D3F0E8CF3D354A9A857C78EC879BDBA8`. فایل draft قبل از عمومی‌شدن دانلود مجدد و hash، سپس digest/اندازه/tag عمومی تأیید شدند.
- بررسی UI بعد از انتشار: نسخهٔ نصب‌شده35 در Profiles/Sale باز است و هنوز Releases نشان می‌دهد؛ اجرای Administrator طبق پیام ابزار higher Windows integrity دسترسی به دکمه‌ها را محدود کرده است. از کاربر خواسته شد در35 Check for Updates را بزند. این آزمون تا دریافت پاسخ کاربر تأییدشده نیست؛36 دستی نصب نشده است.

### Windows v2.0.35 — 2026-10-06 — اصلاح Speedtest و Hamed

- VLESS encryption از لینک وارد مدل می‌شد ولی در JSON هسته جا می‌ماند؛ اکنون مقدار اصلی فعال به outbound منتقل می‌شود. هستهٔ قبلی 1.14.0-lx.15 این فیلد را رد می‌کند؛ هستهٔ رسمی pinned1.14.2-lx.11 با checksum تأییدشده جایگزین شد.
- WebSocket/HTTPUpgrade اکنون فقط ALPN `http/1.1` دارند؛ قبول‌کردن لیست `h2,http/1.1,h3` باعث انتخاب HTTP/2 و قطع WebSocket می‌شد. TLS و اعتبارسنجی گواهی حفظ می‌شوند.
- Speedtest نسخهٔ Store در SYN_SENT به پراکسی localhost اپ گیر می‌کرد. برای اتصال TUN دیگر system proxy روشن نمی‌شود. پاک‌سازی endpoint/override خود اپ با WinINet per-connection API و اعلان95/39/37 انجام می‌شود؛ PAC/AutoDetect و پراکسی دیگر برنامه‌ها حفظ می‌شوند. پاک‌کردن صرف registry کافی نبود. با API رسمی و اجرای تازهٔ Speedtest، تست کامل Ping207ms، Download53.91Mbps، Upload9.94Mbps موفق شد؛ MTU1400 ثابت ماند. harness همان ماژول تولیدی، پاک‌سازی legacy app proxy و حفظ AutoDetect را تأیید کرد.
- آزمون خروجی اصلاح‌شده: چهار Hamed از پنج لینک، HTTPS204 و دانلود64KB200 موفق؛ لینک پنجم، خطای گواهی hl.dimdata.org در برابر SNI de.sadraguard.ir دارد و بررسی TLS غیرفعال نشده است.
- رگرسیون هسته: سه XHTTP از GozarVPN/Sale نیز HTTPS204/دانلود200 موفق؛14تست Rust، TypeScript و بیلد Release پاس شدند. نصب‌کننده2.0.35،36,827,328بایت، SHA256 `EF38A372368614DF7530CFD19E91CC83AB46F07A2C46F29FF64725889757D25D`. افزایش حجم نسبت به34 از هستهٔ جدید است؛ DLL اختیاری Cronet بسته‌بندی نشده. انتشار پیش از آزمون نشان آپدیت از2.0.34 انجام می‌شود؛ هیچ نصب دستی نسخهٔ35 تا این مرحله انجام نشده است.
- [ریلیز عمومی35](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.35) پس از push سورس b1fc54c، آپلود/download/hash و تطبیق tag منتشر شد. storage72پروفایل و تنظیمات/اشتراک‌ها قبل/بعد دقیقاً یکسان‌اند. UI نسخهٔ نصب‌شده34 با higher Windows integrity محدود است؛ از کاربر خواسته شد Check for Updates و نصب از نشان را اجرا کند. تأیید بعدی کاربر در۶اکتبر: دانلود/نصب35 موفق بود و تصویر UI نسخه35 را نشان داد.

### Windows v2.0.34 — 2026-10-04 — آپدیت داخل برنامه و نصب با حفظ تنظیمات

- بررسی عمومی GitHub در شروع، هر۶ساعت، focus با throttle و دستی در Settings؛ SemVer و asset رسمی Windows، درصد دانلود، SHA256/اندازه/HTTPS، حذف part خراب و جلوگیری از نصب همزمان پیاده شدند. پس از تأیید دانلود، VPN قطع، نصب‌کنندهٔ تعاملی /UPDATE اجرا و اپ بسته می‌شود. توکن انتشار وارد برنامه نشده و نسخهٔ Android تغییر نکرد.
- قالب رسمی NSIS CLI2.11.4 سفارشی شد: Update/Reinstall پیش‌فرض و حفظ تنظیمات؛ Clean Install انتخاب جدا با هشدار فارسی/انگلیسی، حذف فقط داده‌های identifier همین کاربر پس از توقف اپ؛ silent/passive حفظ داده و downgrade مسدود. دانلود در Temp خارج از AppData است تا پاک‌سازی Clean با installer در حال اجرا تداخل نکند. راهنمای نگهداری/انتشار در installer/README.md.
- Release/NSIS و typecheck نهایی موفق؛۱۲ تست Rust + یک integration واقعیِ دانلود/تأیید فایل عمومی2.0.32 + شش سناریوی NSIS روی دادهٔ disposable موفق. UI با API ساختگی (نشان، نبود آپدیت، درصد، disabled، retry، خطای چک دستی) تأیید شد. نصب کامل روی Program Files هنوز تست نشده؛ دادهٔ واقعی کاربر برای Clean پاک نشد.
- نصب‌کنندهٔ SecureVPN-v2.0.34-Setup.exe،30,339,736بایت، ProductVersion2.0.34؛ SHA256 `BC4B501E084CFF4DE8DC2C86F2273709FB46256E2D0425BA94563BF00AB1B326`. پس از تحویل محلی و درخواست انتشار، سورس روی main پوش و [ریلیز عمومی GitHub2.0.34](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.34) با tag روی کامیت `bbd3de728ae069c1dbd0a8a381640aa740f51024` منتشر شد. آپلود با دانلود مجدد/hash تأیید و digest موردنیاز کلاینت آپدیت موجود است. جزئیات محدودیت‌ها، چالش‌ها و گزارش‌ها در ChatGPT ChangeLOG.md.

### Windows v2.0.33 — 2026-10-04 — اجرای تک‌نمونه و بازگرداندن پنجره

- single-instance رسمی Tauri پیش از سایر pluginها ثبت شد؛ اجرای دوم پنجرهٔ قبلی را نمایش/restore/focus می‌کند و setup/پاک‌کردن proxy دوباره اجرا نمی‌شوند. رفتار نمایش پنجره برای Tray مشترک شد؛ شناسه ثابت و پروفایل‌ها/منطق اتصال تغییر نکردند.
- نسخه2.0.33؛ Release/NSIS و typecheck موفق،۷ تست Rust موفق و۲ ignored. single-instance2.4.5 به lock اضافه و Tauri موجود حفظ شد. نصب‌کنندهٔ محلی SecureVPN-v2.0.33-Setup.exe آماده است،30,282,746بایت؛ SHA256 در ChatGPT ChangeLOG.md.
- آزمون UI هنوز تأیید نشده: ابزار launch به نسخهٔ نصب‌شده32 هدایت شد و سطح Administrator جلوی کنترل پنجره را گرفت. از کاربر بستن32/تست شخصی خواسته شد. قبل از نصب و اجرای33، نسخهٔ32 باید کاملاً بسته شود؛ ریلیز GitHub این مرحله هنوز منتشر نشده است.

### Windows v2.0.32 — 2026-10-03 — ترتیب سابسکریپشن و برچسب رنگی

- سورس به main پوش و [ریلیز عمومی v2.0.32](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.32) با نصب‌کنندهٔ تأییدشده منتشر شد؛ SHA256 آپلود با دانلود مجدد برابر فایل محلی است. توکن جدید با اجازهٔ کاربر در فایل خصوصی مرکزی به‌روز شد؛ مسیر و روش برای Antigravity در GITHUB_PUBLISH.md ثبت‌اند و مقدار توکن وارد Git نشد.
- All Profiles در Profiles و فهرست انتخاب Connection با utility مشترک به ترتیب تب‌های سابسکریپشن مرتب شدند؛ ترتیب داخلی گروه ثابت و دستی‌ها در انتها هستند. نام سابسکریپشن با برچسب رنگی یکسان در دو صفحه، انتخاب بسته و توضیح اتصال نشان داده می‌شود.
- برای برچسب رنگی، select بومی به ProfilePicker با listbox قابل اسکرول و پشتیبانی کیبورد، Escape/Tab و کلیک بیرون تبدیل شد. sort فقط روی کپی است؛ پروفایل ذخیره‌شده و منطق شبکه تغییر نکردند. نسخه2.0.32؛ typecheck، بررسی تعاملی React با۳۰ کانفیگ ساختگی در تم روشن/تیره و Release/NSIS موفق. نصب‌کنندهٔ SecureVPN-v2.0.32-Setup.exe در ریشه ذخیره شد،30,267,577بایت. نصب اپ واقعی برای تست کاربر باقی است؛ جزئیات/SHA256 در ChatGPT ChangeLOG.md.

### Windows v2.0.31 — 2026-10-03 — GozarVPN/Sale، تحویل نهایی

- طبق درخواست کاربر، Windows/Tauri بررسی و اصلاح شد؛ Android و Electron قدیمی تغییر نکردند. از داده‌های۵۹ پروفایل بکاپ خصوصی گرفته شد؛۳۶ مورد GozarVPN/Sale آزمایش شدند و Direct-To-Server کنار گذاشته شد.
- فایل واقعی اتصال به‌علت تبدیل دامنهٔ fallback DNS به CIDR نامعتبر رد می‌شد. تولید CIDR فقط برای IP معتبر، rule دامنهٔ مستقل، timeout lookup، core check پیش از اجرا، نمایش FATAL و cleanup خطای setup اصلاح شدند.
- parser/export پارامتر extra و mode اصلی XHTTP را حفظ می‌کنند؛ padding صریح به schema هسته منتقل و اعتبارسنجی می‌شود. خطاهای TypeScript قدیمی نیز رفع شدند. هسته/MTU و mode پیش‌فرض تغییر نکردند.
- نتیجه:۷ تست Rust موفق، صفر شکست، دو ignored؛ typecheck و round-trip parser موفق؛۳۶ config معتبر،۷۲ درخواست پراکسی نهایی موفق، **۳۶ تونل واقعی با۷۲ درخواست و۳۶ قطع کامل موفق**. تست CLI شبکه است؛ رابط React/IPC و نصب ارتقایی هنوز توسط کاربر تست می‌شوند.
- نصب‌کنندهٔ SecureVPN-v2.0.31-Setup.exe ساخته و در ریشهٔ پروژه ذخیره شد. پس از نصب، refresh اشتراک‌های GozarVPN/Sale برای بازیابی extra قدیمی لازم است. تغییرات/چالش‌ها در ChatGPT ChangeLOG.md و جزئیات آزمون در WINDOWS_TEST_REPORT.md ثبت شدند.

### Android v1.3.65 — 2026-10-03 — Smart/manual، encryption و فرم‌های کوچک‌تر

- گزینهٔ **Edit Profile > Stream Settings > XHTTP mode > Smart** کنار انتخاب‌های دستی **auto / stream-up / packet-up / stream-one** و Follow app setting اضافه شد. انتخاب دستی بر Force عمومی اولویت دارد؛ Smart فقط برای XHTTP/splithttp است. پیش‌فرض Force عمومی طبق درخواست قبلی روشن ماند؛ Smart باید برای پروفایل مورد نظر انتخاب شود.
- Smart قبل از ایجاد TUN، HTTPS واقعی را از پراکسی موقت همان کانفیگ بررسی می‌کند؛ نخست آخرین mode موفق، سپس mode اصلی اشتراک و باقی حالت‌ها، بدون تکرار و حداکثر چهار حالت. دو مقصد generate_204 جایگزین‌اند؛ موفقیت200/204 برای عبور آزمون کافی است. بودجه45ثانیه است و خروج از درخواست مسدودشده ممکن است تا timeout محدود socket/cleanup طول بکشد؛ این عدد hard deadline نیست. mode موفق در v2raySmartXhttpMode ذخیره و روی کارت نمایش داده می‌شود. در هر اتصال دوباره بررسی می‌شود؛ خاموش‌شدن اینترنت پس از اتصال باعث تعویض خودکار mode در این نسخه نمی‌شود.
- کلیدها، VLESS encryption، TLS/REALITY، بررسی گواهی و extra در تمام تلاش‌ها ثابت‌اند. refresh همان endpoint، انتخاب Smart/دستی را حفظ می‌کند؛ تغییر مشخصات اتصال/احراز هویت cache mode موفق را حذف می‌کند. لغو بررسی، تغییر/حذف پروفایل و خروج از ViewModel، کار را متوقف می‌کنند؛ generation guard جلوی شروع دیرهنگام VPN را می‌گیرد. در صورت روشن‌بودن VPN دیگر، Smart به‌جای تست از مسیر نامعلوم خطا می‌دهد. شکست Smart به ERROR می‌رسد و VPN ساخته نمی‌شود؛ این بررسی همهٔ مقصدها یا همهٔ پروتکل‌ها را تضمین نمی‌کند.
- فرم Add/Edit و Settings کوچک‌تر شدند: متن اصلی14sp، متن متوسط13sp، توضیحات12sp و عنوان22sp؛ مقیاس فونت سیستم و اندازهٔ هدف لمس حفظ شد. فونت صفحهٔ اصلی تغییر نکرد.
- علت واقعی Hamed، نادیده‌گرفتن VLESS encryption بود. در64 مدل/parser/Repository/editor/generator اضافه شد، اما تست Release گوشی نشان داد مقدار تازه در Intent بین MainActivity و VpnConnectionService جا می‌ماند. در65 EXTRA_VLESS_ENCRYPTION در دو طرف اضافه شد؛64 مرحلهٔ میانی است و برای تحویل نهایی نیست. روی گوشی هر چهار پروفایل با تطبیق UUID/سرور از لینک اصلی اصلاح شده‌اند؛ روی دستگاهی که قبلاً اطلاعات را ناقص وارد کرده، refresh همان اشتراک پس از نصب لازم است.
- **اصلاح برداشت قبلی:** آزمون‌های مستقل قبلی حامد هم از مدل ناقص ساخته شده و encryption نداشتند؛ شکست آن‌ها خرابی سرور را ثابت نمی‌کرد. با کانفیگ کامل، دو هسته24/24 درخواست موفق دادند. در65 گوشی هر چهار Hamed، Ping109..139ms، Public IP و هشت درخواست GeoIP/دانلود200 داشتند؛ در JSON واقعی هسته نیز encryption دقیقاً برابر مقدار ذخیره‌شده است و هر چهار قطع کامل شدند. MTU و باینری هسته برای این اصلاح تغییر نکردند.
- **۲۸ تست JVM بدون شکست/خطا**؛ Release minified ساخته و با دادهٔ قبلی روی گوشی نصب شد. آزمون UI، Follow app setting/auto/Smart/packet-up و نگهداری encryption در clipboard/editor را تأیید کرد. تست نهایی US با mode اولیهٔ ناسازگار stream-up، پیش از شروع VPN به **packet-up** رسید و همان mode ذخیره‌شده در خروجی واقعی هسته بود؛ GeoIP و دانلود200، Ping[202ms] و قطع کامل داشت. در تلاش قبل‌تر auto عبور کرده بود ولی cleanup ابزار خطا داشت؛ آن اجرای ناقص به‌عنوان تست نهایی شمرده نشد. این تغییر انتخاب با وضعیت واقعی درخواست‌ها سازگار است، نه وعدهٔ یک mode ثابت برای همهٔ شبکه‌ها. لغو Smart و نبود VPN دیرهنگام پس از10ثانیه موفق شد.
- پینگ نهایی **43 مورد، 43 پاسخ و 0 شکست**؛ Direct-To-Server طبق درخواست کاربر تست نشد. TLS پینگ SSTP/OpenConnect تأیید احراز هویت نیست. نتایج اتصال/درخواست جداگانه در ANDROID_PHONE_TEST.md ثبت شده‌اند؛ timeoutهای مقطعی s1، از جمله دانلود US در تلاش اول و FR در اجرای نهایی65، همچنان محدودیت‌اند؛ پینگ/GeoIP موفق همهٔ دانلودها را تضمین نمی‌کند. Connected در اتصال دستی همچنان شروع هسته/TUN است؛ Smart قبل از آن یک آزمون ترافیک دارد، نه تضمین عملکرد تمام اپ‌ها.
- یک assertion اولیهٔ ابزار تست از برچسب قدیمی Smart در یک frame گذار نتیجهٔ غلط گرفت. بررسی ابزار به مقدار تأییدشده/ذخیره‌شده پیش از VPN تغییر کرد. cleanup بعدی دوباره روی دکمهٔ stale کلیک کرد و خطا داد؛ ابزار به ارسال یک درخواست قطع، انتظار بسته‌شدن VPN و restore در finally مستقل تغییر کرد. تنظیم موقت باقی‌مانده با بررسی همان44ID از backup پیش از65 برگردانده و سناریوها تکرار شدند. فایل‌های ui-race-invalid و cleanup-invalid به‌عنوان تست نهایی شمارش نشدند؛ موفقیت درخواست‌ها در آن‌ها به‌تنهایی موفقیت cleanup نیست. APK اصلی در اصلاح ابزار تغییر نکرد.
- restoreProfileByName اکنون ابتدا پروفایل انتخاب‌شدهٔ فعلی با همان نام را نگه می‌دارد تا نام تکراری بی‌جهت انتخاب را عوض نکند؛ fallback هنوز با name است و انتقال هویت سرویس با ID به‌طور کامل پیاده نشده است.
- پایان: همان44ID، انتخاب قبلی و تنظیمات حفظ شدند؛ تفاوت با backup پیش از65 صرفاً هیچ فیلدی بود. تست‌ها تنظیم Smart آزمایشی را بازگرداندند؛ پنج s1 همچنان auto · Custom هستند. VPN فعال نیست. این مقایسهٔ backup پیش از65 است؛ اصلاح encryption چهار حامد پیش از این backup انجام شده بود.
- APK قابل ارتقا: SecureVPN-v1.3.65.apk، arm64-v8a، **35,896,236 بایت**، حدود 34.23MiB؛ افزایش 6,584بایت نسبت به63. SHA256: `95B1CA22905BA7B207F4CF367B1CE8F97654CB7B66DBB5FD515274F629F92E04`. گواهی قبلی با SHA256 `dfd5d057e7cd895e267b8a2183eb6d7f4e4e5103262bccb8e643a44e025ace62` حفظ شد. ویندوز تغییر نکرد.

شواهد محلی: scratch/xhttp-server-check/build-1.3.65.log، phone-1.3.65-*.json، named-hamed-encryption-results.json. لینک/کلید/backup با پسوندprivate در گزارش عمومی درج نشده‌اند.

### Android v1.3.64 — 2026-10-03 — حفظ VLESS encryption

- مقایسهٔ دقیق لینک Hamed در اپ مرجع علت واقعی را مشخص کرد: encryption=mlkem768x25519plus در parser اپ نادیده گرفته می‌شد. تست‌های قبلی مستقل نیز همین پارامتر را جا انداخته بودند؛ شکست آن‌ها ایراد سرور/اکانت را ثابت نمی‌کرد. با انتقال مقدار اصلی encryption، هر چهار Hamed در دو هسته24/24 درخواست HTTP/HTTPS/دانلود موفق دادند.
- فیلد مستقل vlessEncryption به مدل، import VLESS، ذخیره‌سازی، فرم افزودن/ویرایش و generator هسته اضافه شد؛ از TLS/REALITY و security در VMess جدا است. none یا مقدار غایب رفتار قبلی دارد؛ رشتهٔ فعال بدون حذف بخش‌ها به هسته داده می‌شود. هستهٔ فعلی پشتیبانی دارد و باینری آن تغییر نکرد.
- نسخه194/1.3.64 در Gradle ثبت شد؛ ساخت/تست گوشی و تحویل در حال انجام است. برای پروفایل‌های قدیمی که مقدار در آن‌ها از دست رفته، یک refresh اشتراک لازم است؛ کلید از hostname یا UUID قابل بازسازی نیست.

### Android v1.3.63 — 2026-10-02 — بررسی روی گوشی واقعی

- پیگیری 2026-10-03 پس از گزارش نام‌دار کاربر: Hamed چهار WS/TLS روی2053 با SNI یکسان دارد؛ پس از HTTP101 معتبر، هر چهار endpoint به درخواست VLESS همان UUID، frame Close1000 بدون داده/علت می‌دهند. WebSocket کنترل سالم HTTP204 داد؛ هم sing-box و هم Xray با حامد شکست خوردند. علت دقیق backend/حساب نیاز به لاگ سرور دارد؛ Connected فعلی فقط شروع هسته/TUN را تأیید می‌کند، نه اینترنت.
- US-reza مستقیم HetznerSale، s1/path `/us` با auto در دو هسته و دو fingerprint،12/12 درخواست HTTP/HTTPS/دانلود موفق داشت؛ stream-up در دو هسته0/6 و timeout. روی گوشی auto، Ping198ms، IPUS و Geo/دانلود200؛ US Tun با stream-up، Ping220ms، همان IPUS و دو درخواست200. مقایسهٔ تنظیمات، نتایج/محدودیت‌ها و فایل‌های شواهد در ChatGPT ChangeLOG ثبت شدند؛ سورس اصلی/نسخه/MTU در این پیگیری تغییر نکرد و timeoutهای مقطعی قبلی همچنان محدودیت‌اند.

- گوشی متصل کاربر با44پروفایل بررسی شد. تست فهرست SSTP اشتباهاً به sing-box می‌رفت و Unsupported protocol می‌داد؛ dispatch برای SSTP/OpenConnect به تست TLS اختصاصی اصلاح شد. این عدد TLS reachability است، نه موفقیت احراز هویت/تونل.
- تست TLS اکنون skipCertificateVerification پروفایل را رعایت می‌کند؛ در حالت اعتبارسنجی، chain و hostname بررسی می‌شوند. socketها در موفقیت/شکست بسته می‌شوند، timeout اتصال/read چهار ثانیه و fallback آدرس‌ها با ترجیح IPv4 دارد؛ زمان monotonic است.
- نسخه193/1.3.63 در Gradle و fallback UI ثبت، Release ساخته و روی گوشی با حفظ داده نصب شد؛ ویندوز تغییر نکرد. تحویل نهایی2026-10-03: SecureVPN-v1.3.63.apk، arm64،35,889,652بایت، SHA256: F7B91054CD7CE453F840411BDF263F368134CAA662D80FC38426F45DE594CBE8. افزایش نسبت به62 فقط2008بایت است؛ امضای قبلی حفظ شد.
- کانفیگ SSTP گوشی آدرس تایپی sstp.rahanetmi.com داشت؛ خطای واقعی2.2ثانیه‌ای روی گوشی بازتولید و آدرس به sstp.rahanetmci.com اصلاح شد. تنظیمات/پروفایل‌ها پیش از تست در فایل خصوصی بکاپ شدند.
- نتیجهٔ گوشی: SSTP پس از اصلاح آدرس در5.6ثانیه وصل شد، ping260ms، GeoIP و دانلود200 و قطع کامل. همه44پینگ اجرا شدند:33موفق و11ناموفق شامل باگ tester SSTP. ده مورد دیگر هم با TUN واقعی بررسی شدند؛ چهارWS connection closed، پنجXHTTP s1 timeout و localhost51829 connection refused.
- روی s1، stream-up اجباری شکست ولی همان پروفایل با mode اصلیauto GeoIP/دانلود200 و Public IP صحیح داد. تنظیم XHTTP mode برای هر پروفایل، اولویت override برforce عمومی، نشان Custom و حفظ override هنگام refresh اشتراک با تطبیق endpoint اضافه شد؛ پیش‌فرض ایمپورت‌ها همچنان force stream-up است. پنج پروفایل s1 گوشی روی auto · Custom تنظیم شدند.
- نهایی:24تست JVM بدون شکست/خطا و تست UI auto→Follow app setting→auto موفق.43پینگ با حذف Direct-To-Server طبق درخواست کاربر:39پاسخ و4شکست WS. SSTP/OpenConnect/فرانسه stream-up در گوشی Ping/Public IP و GeoIP/دانلود200 و قطع کامل داشتند. همهs1 خروجی واقعیauto؛ در بعضی درخواست‌ها timeout مقطعی باقی است، به‌ویژه NL با وجود Ping123ms/Public IP. موفقیت پینگ به معنی احراز هویت تمام تونل‌ها نیست.
- چهار Mo-Ebrahimi با وجود TCP/TLS/WS101، HTTPS از تونل connection closed دارند؛ Xray مستقل و یک تست بدون fingerprint نیز موفق نشدند. علت قطعی حساب/سرور ثابت نشده و رفع‌شده محسوب نمی‌شوند. MTU یا هسته بر اساس حدس تغییر نکرد.
- مقایسهٔ backup خصوصی:44ID و انتخاب قبلی حفظ شدند؛ تغییرات تنها آدرس صحیح SSTP و mode/override پنجs1 هستند. Force با مقدار مؤثرtrue ثابت ماند. ابزار تست یک نتیجهٔ NL را زود ثبت کرده بود؛ helper اصلاح و نتیجه معتبر اتصال همراه timeout ثبت شد. پایان تست VPN فعال نبود. جزئیات نهایی در ChatGPT ChangeLOG.md و ANDROID_PHONE_TEST.md.

### Android v1.3.62 — 2026-10-02 — Force XHTTP stream-up

- طبق درخواست کاربر، سیاست پیش‌فرض روشن Force XHTTP stream-up برای پروفایل‌های فعلی، ایمپورت clipboard/دستی و افزودن/refresh سابسکریپشن اضافه شد؛ xhttp و splithttp پوشش داده می‌شوند.
- گزینهٔ Settings > XHTTP > Force XHTTP stream-up و برچسب stream-up · Forced روی کارت پروفایل اضافه شدند. تغییر روی VPN فعال در اتصال بعدی اعمال می‌شود.
- mode اصلی در v2rayOriginalXhttpMode ذخیره می‌شود و با خاموش کردن گزینه برمی‌گردد؛ raw extra و مشخصات سرور/TLS دست‌نخورده باقی می‌مانند. پروفایل‌های غیر XHTTP تغییر نمی‌کنند.
- versionCode به 192 و versionName/fallback UI به 1.3.62 افزایش یافت. ۲۲ تست JVM موفق شدند؛ Release با امضای قبلی ساخته و روی شبیه‌ساز نصب شد. APK arm64: SecureVPN-v1.3.62.apk، حجم35,887,644بایت، SHA256: 9A3C3FA9C68D09FD747AF6CFB765C5C080F9F4897E8702BF765260873981B370. ویندوز تغییر نکرد.
- بررسی جدید OpenConnect: در 1.3.61 اتصال واقعی برقرار شد ولی UID اپ عمداً خارج VPN بود؛ Ping/Public IP خالی ماندند. حذف exclusion اجباری خود اپ، اعمال split-tunnel کاربر، buffer/TCP_NODELAY روی FD duplicate در Native و ذخیرهٔ پایدار این تنظیمات اضافه شدند. MTU واقعی به حداقل requested/negotiated تغییر کرد و پس از establish به UI اعلام می‌شود.
- SSTP: اصلاح بیت C در wire header و parser، Crypto Binding استاندارد SHA1/SHA256 برای PAP با nonce/certificate/CMAC، انتظار ACK دوطرفهٔ LCP/IPCP، درخواست DNS و MTU، بستن فوری socket و hostname verification در حالت certificate validation اضافه شدند. سرور تست PAP درخواست می‌کند؛ پشتیبانی MS-CHAPv2 اضافه نشده است. تست بردارهای رسمی Microsoft و تست اتصال واقعی در حال انجام‌اند.
- فرم Add/Edit با imePadding و adjustResize برای اسکرول فیلد Password بالای کیبورد اصلاح شد؛ آزمون واقعی OpenConnect/SSTP پایین فیلد و بالای IME را1517px نشان داد و موفق شد.
- تست reconnect ایراد EPERM در explicit binding به netId قبلی VPN را بازتولید کرد. probe پروتکل‌های غیر sing-box اکنون از socket پیش‌فرض UID داخل VPN، DNS همان شبکه، کنترل هویت شبکه قبل/بعد اتصال و IPv4-first/fallback استفاده می‌کند. سه reconnect Native با ping=103..104ms، Public IP درست و قطع کامل تأیید شدند.
- SSTP روی سرور اصلاح‌شدهٔ آدرس کاربر سه بار وصل و قطع شد؛ هر بار GeoIP/دانلود/آپلود واقعی HTTP200 داشت، ping=227..261ms و MTU واقعی/نمایش1360 برابر بود. NoDelay/Buffer در Native syscallهای موفق داشتند؛ اندازهٔ مؤثر kernel اندازه‌گیری نشده است.
- انتقال initialProtocol از انتخاب افزودن به فرم، MTU request در Java OpenConnect و حذف لاگ cookie/body احراز هویت نیز اصلاح شدند. حالت SSTP فعلی PAP است؛ آزمون بردارهای SHA1/SHA256 رسمی Microsoft پاس شد.
- تست مستقل Native با MTU1200، buffer1MB، NoDelay=false، DisableDTLS=true و BypassLAN=true موفق شد؛ syscall TCP_NODELAY=0، MTU واقعی/نمایش1200، probe/Geo/download/upload و قطع کامل تأیید شدند. تست UI سیاست XHTTP مهاجرت۴۹پروفایل، clipboard، restore mode/extra و روشن‌کردن مجدد را تأیید کرد.
- تست نهایی Release: سه reconnect فرانسه و سه سوئیس با input auto و generated stream-up موفق؛ پینگ108..116ms، Public IP صحیح، MTU1400، ۳۰HTTP200 و قطع app/اعلان362..491ms بدون VPN/worker باقی‌مانده. آپلود512KB فرانسه4.72..5.08 و سوئیس4.59..5.03Mbps بود.
- بررسی YouTube فرانسه: سایت200، اپ/جست‌وجو قابل دسترس؛ صفحهٔ ویدیو در اجرای تازه پیام Sign in to confirm you’re not a bot داد. پخش موفق تأیید نشد و علت گزارش گوشی قطعی نیست؛ تغییر حدسی MTU/QUIC اعمال نشد. تنظیمات تست restore و اپ قطع‌شده باز شد. گزارش کامل در ChatGPT ChangeLOG.md به‌روز شد.

### آزمون Android Release روی شبیه‌ساز — 2026-10-02 — بدون تغییر APK اصلی

- با اجازهٔ صریح تازهٔ کاربر، AVD موجود اجرا و Release x86_64 1.3.61 با حفظ داده روی 1.3.58 نصب شد. سابسکریپشن فعلی با نام Raha-XHTTP-Test از UI اپ وارد شد: ۲۶ پروفایل، extra حفظ‌شده، پروفایل‌های قبلی باقی ماندند.
- ReleaseServerDiagnosticsInstrumentation و ثبت آن در androidTest اضافه شدند؛ APK تست ساخته شد و APK اصلی/شمارهٔ نسخه تغییر نکردند. ۱۴ سناریو و ۱۸ اتصال/قطع موفق روی France و Switzerland انجام شد؛ هر ۹۰ درخواست HTTPS مستقیم از TUN پاسخ 200 داشت. پینگ/IP هر سه reconnect پایه برگشتند.
- MTU واقعی 1280/1360/1400/1500 از LinkProperties و mode از config هسته تأیید شدند. پس از همهٔ قطع‌ها VPN network و worker باقی نماند؛ قطع 442..814ms و پینگ 108..142ms بود. دو مورد از اکشن واقعی اعلان با PendingIntent انجام شدند.
- stream-up در هر شش مقایسهٔ MTU بهتر بود: آپلود سرد 512KB در auto حدود 1.17..1.69Mbps و stream-up حدود 3.75..5.18Mbps. کندی کامل Instagram روی گوشی، QUIC/UDP و Doze با این آزمون‌ها تأیید نشده‌اند.
- خطاهای اولیهٔ wrapper/پانل اعلان به ابزار تست مربوط بودند و از شمارش نتایج معتبر کنار گذاشته شدند. ایراد مستقل بازیابی پروفایل با name تکراری در سورس شناسایی شد؛ برای اصلاح بعدی باید profile.id در status منتقل شود. این مشکل در اپ اصلی هنوز اصلاح نشده است.
- تنظیمات موقت تست restore شدند و اشتراک تازه در شبیه‌ساز باقی است. android-summary.json و گزارش جامع ChatGPT ChangeLOG.md به‌روز شدند؛ کلاینت Windows تغییر نکرده است.

### تست XHTTP و گزارش تحویل ChatGPT — 2026-10-02 — بدون تغییر نسخهٔ اپ

- سابسکریپشن کاربر با ۲۶ پروفایل دریافت شد. سوئیس و فرانسه با CLI رسمی هم‌نسخهٔ libbox 1.14.2-lx.11، Xray رسمی 26.3.27 و حالت stream-up در دو دور مقایسه شدند؛ TUN/MTU و تنظیمات VPN ویندوز وارد تست نشدند.
- هر ۲۰۴ درخواست در ۱۲ نشست کامل موفق بود. میانهٔ آپلود گرم auto هستهٔ اپ حدود 3.00..3.36Mbps و stream-up حدود 9.64..9.68Mbps بود. source pinned انتظار متوالی پاسخ POST در packet-up را نشان می‌دهد؛ بهبود responsiveness کامل Instagram روی گوشی همچنان تأیید نشده است.
- در core فعلی حذف MTU در Android مقدار ثابت 9000 انتخاب می‌کند، نه adaptive MTU. سورس، شمارهٔ نسخه و پیش‌فرض عمومی auto/MTU تغییر نکردند و APK تازه‌ای ساخته نشد.
- دو لینک آزمایشی با حفظ پارامترهای اصلی و mode=stream-up در XHTTP-Switzerland-France-stream-up-test.txt ساخته شدند. اجرای شبیه‌ساز به‌علت لغو قبلی از سوی بررسی خودکار مجوز رد شد؛ افزودن اشتراک در اپ Android انجام نشده است.
- گزارش کامل تغییرات این همکاری از پایهٔ 1.3.55 تا 1.3.61، چالش‌ها، راه‌حل‌ها، رگرسیون‌ها، تست‌ها، فایل‌ها و کارهای باقی‌مانده در [ChatGPT ChangeLOG.md](<H:/Antigravity Projects/VPN APP/ChatGPT ChangeLOG.md>) ثبت شد. دادهٔ خام تست در scratch/xhttp-server-check است؛ داده‌های اتصال private به گزارش عمومی منتقل نشوند.

### Android v1.3.61 — 2026-10-02

- رفع رگرسیون شروع اپ در 1.3.60: پاسخ DISCONNECTED سرویس idle به‌دلیل وجود هر شبکهٔ VPN دستگاه به Disconnecting تبدیل می‌شد. این شرط عمومی حذف شد؛ وضعیت VPNهای دیگر وارد تشخیص وضعیت SecureVPN نمی‌شود.
- تأیید پایان قطع فقط برای closed_worker_pid همان پردازش انجام می‌شود. پاسخ idle بدون PID مستقیم به Disconnected می‌رود؛ انتظار PID محدود به ۶ ثانیه است و عدم تأیید خطا می‌دهد، نه حلقهٔ نامحدود.
- نسخهٔ Android به 1.3.61 / versionCode 191 افزایش یافت. سه تست رگرسیون پاسخ idle، خروج پردازش و مهلت انتظار موفق شدند؛ مجموع ۱۴ تست JVM بدون شکست هستند. بررسی روی گوشی/شبیه‌ساز در این نوبت انجام نشده است.
- Release ساخته و امضای قبلی تأیید شد. SecureVPN-v1.3.61.apk دارای ABI arm64-v8a و حجم 35,882,004 بایت است؛ SHA256: D45C778211DA3A1FE48E52ADF3B311906AC5E65EBAF5D649885501E2C0184C21.

### Android v1.3.60 — 2026-10-02

- رفع توقف نامحدود Disconnecting: سرویس VPN در پردازش اختصاصی اجرا می‌شود؛ پایان اتصال به onDestroy وابسته نیست و مهلت مستقل توقف، در صورت گیرکردن native، فقط پردازش VPN را می‌بندد تا همهٔ descriptorها واقعاً آزاد شوند.
- اطلاعات probe از پیام وضعیت همان اپ منتقل می‌شود؛ وضعیت رابط کاربری برای قطع، نبود شبکهٔ VPN در Android را بررسی می‌کند. تنظیمات مسیر با مقادیر Intent اعمال می‌شوند تا کش Preferences بین دو پردازش باعث برگشت تنظیمات نشود.
- هستهٔ قدیمی 1.14.0-lx.21 به نسخهٔ همان پروژه 1.14.2-lx.11 ارتقا یافت تا پشتیبانی XMUX / استفادهٔ مجدد از اتصال‌ها و اصلاحات deadlineهای XHTTP وارد اپ شوند. هش AAR با digest منتشرشدهٔ GitHub تطبیق داده شده است؛ منبع در app/libs/libbox-provenance.json ثبت است.
- اعلان‌های بدون تغییر رابط فیزیکی به هسته ارسال نمی‌شوند؛ مکث افزودهٔ ارسال packet-up از ۳۰ به ۱ میلی‌ثانیه کاهش یافت و مقدار صریح لینک مقدم است. extraهای اتصال شامل pacing، headers، padding، placement و XMUX از import تا تنظیمات هسته حفظ می‌شوند. MTU خودکار تغییر نمی‌کند.
- نسخهٔ Android به 1.3.60 / versionCode 190 افزایش یافت. ۱۱ تست JVM شامل cleanup مسدود، پایان عادی، dedup شبکه، import options و probe/routing موفق شدند. Release و APK تست ساخته شدند؛ ابزار متناظر همان هسته نیز تنظیمات fixture را تأیید کرد (گزینهٔ Android-only override_android_vpn فقط برای این بررسی روی میزبان خاموش شد).
- SecureVPN-v1.3.60.apk نسخهٔ arm64، دارای امضای قبلی و قابل نصب روی نسخهٔ پیشین است؛ حجم 35,881,180 بایت، حدود 1.13MB بیشتر از 1.3.59 به علت هستهٔ جدید. SHA256: 7E562378E65210EEE90E69A241FAB3FC0333EAA1ED2935104548E8F9B70D9258.
- به درخواست قبلی کاربر شبیه‌ساز اجرا نشد؛ حذف علامت VPN، تکرار اتصال و پاسخ‌گویی Instagram/XHTTP روی گوشی هنوز تأیید نشده است. برای بازیابی extraهایی که نسخهٔ قبلی موقع import دور می‌ریخت، لینک باید دوباره وارد یا اشتراک دوباره دریافت شود.

### Android v1.3.59 — 2026-10-02

- قطع اتصال تا پایان onDestroy وضعیت DISCONNECTING دارد؛ درخواست وضعیت هنگام teardown دیگر زودتر DISCONNECTED نمی‌فرستد.
- پرچم‌های لغو/اتصال به همان نمونهٔ سرویس تعلق دارند؛ ایجاد TUN پس از لغو ممنوع است و start/reload/cleanup هماهنگ شدند.
- onRevoke پاک‌سازی را اجرا می‌کند؛ توقف native به Go دوباره وارد نمی‌شود و خطای closeService مانع بسته‌شدن CommandServer نیست.
- مسدودسازی اجباری UDP/443 حذف شد تا اپ‌های QUIC مجبور به fallback نشوند. ALPN صریح XHTTP حفظ و مسیر لینک تنها یک‌بار decode می‌شود.
- DNS آدرس سرور از شبکهٔ فیزیکی دریافت می‌شود؛ callback قبلیِ پایش رابط در reload حذف می‌شود.
- شمارهٔ Android به 1.3.59 / versionCode 189 افزایش یافت؛ MTU بدون تغییر خودکار باقی است.
### Android v1.3.58 — 2026-10-01

- برای V2Ray، سنجش IP و پینگ از ورودی SOCKS محلیِ دارای رمز تصادفی و مخصوص هر نشست به outbound پروکسی می‌رود؛ وابستگی به netId و FakeIP ذخیره‌شدهٔ اندروید حذف شد.
- اتصال TCP/TLS و درخواست گرم‌کن از زمان پینگ خارج شدند؛ دو پاسخ روی همان اتصال اندازه‌گیری می‌شوند. این مقدار تأخیر پاسخ HTTPS است، نه ICMP.
- MTU با ورود عدد 1200 تا 1500 و ذخیرهٔ دائمی در تنظیمات قابل تغییر است؛ مقدار ذخیره‌شده در اتصال بعدی به موتور و TUN ارسال می‌شود.
- شمارهٔ Android به 1.3.58 / versionCode 188 افزایش یافت.
### Android v1.3.57 — 2026-10-01

- انیمیشن‌های هم‌زمان پالس، حلقه‌های بزرگ‌شونده و پس‌زمینهٔ متحرک حذف شدند؛ فقط حلقهٔ کوچک هنگام اتصال روی لایهٔ گرافیکی می‌چرخد.
- کارت IP یکتا شد تا هنگام قطع، کارت قبلی و Origin جدید هم‌زمان ظاهر نشوند؛ انیمیشن تغییر اندازهٔ کارت‌ها حذف و انتقال صفحات کوتاه شد.
- پینگ و Public IP به شبکهٔ VPN فعلی و DNS مخصوص همان شبکه متصل شدند؛ اتصال HTTP قبلی مجدداً استفاده نمی‌شود و هنگام تغییر TUN درخواست‌ها تازه می‌شوند.
- شکست پینگ از حالت Checking خارج می‌شود؛ پینگ پشتیبان دارد و تکرار آزمون، دریافت Public IP ناموفق را نیز تکرار می‌کند.
- Release با همان امضای نسخه‌های قبلی و افزایش versionCode به 187 آماده می‌شود.
### Android v1.3.56 — 2026-10-01

- Origin IP فقط از شبکهٔ فیزیکی غیر VPN و با HTTPS دریافت می‌شود؛ پاسخ‌های دیررس اتصال قبلی کنار گذاشته می‌شوند.
- مسیرهای خصوصی از فهرست ایران حذف شدند و LAN مستقل است؛ تغییر دو کلید در اتصال V2Ray فعال با بارگذاری مجدد هسته اعمال می‌شود.
- وضعیت قطع اتصال پس از آزادسازی هسته و TUN اعلام می‌شود؛ MTU پروفایل به هسته منتقل می‌شود.
- مالکیت descriptor تانل بین سرویس و هسته جدا شد؛ بارگذاری مجدد، descriptor قبلی سرویس را می‌بندد و از بسته‌شدن دوبارهٔ descriptor هسته جلوگیری می‌کند.
- رنگ Origin IP در تم روشن اصلاح شد؛ کارت‌ها و ورودی‌ها گردتر و انتقال صفحه، کارت پروفایل، وضعیت و دکمهٔ اتصال نرم‌تر شدند.
- دامنهٔ اثر TCP Buffer/No Delay در تنظیمات مشخص شد؛ ثبت کانفیگ کامل و شناسهٔ اتصال در لاگ حذف شد.
- تست‌های استقلال LAN/ایران، اولویت FakeIP، اعتبار CIDR و پاسخ IP اضافه شدند.

> [!CAUTION]
> این جدول باید با هر بیلد جدید آپدیت شود.

### ۵.۱. تغییرات نسخه ویندوز (Windows Desktop)

- **v2.0.28 تا v2.0.30 (آخرین بیلد پایدار - Multi-Subscription):**
  - پیاده‌سازی سیستم **Multi-Subscription**: امکان افزودن چندین ساب‌اسکریپشن با قابلیت انتخاب و فیلتر روی تب‌های افقی (Chips) و تب یکپارچه "All Profiles".
  - امکان ویرایش (تغییر نام و لینک) و حذف ساب‌اسکریپشن از داخل اپ.
  - اصلاح استایل Modal‌ها و پشتیبانی از Dark Theme.
- **v2.0.27:**
  - جایگزینی کارت ثابت TCP با نمایشگر زنده پینگ (Live Ping).
  - رفع باگ کرش در رندر کامپوننت اتصال صفحه اصلی.
  - آماده‌سازی باینری پرتابل و اینستالر NSIS در گیت‌هاب ریلیز.
- **v2.0.25:**
  - بازطراحی تست پینگ مطابق نتایج دقیق V2rayN با ارسال درخواست واقعی HTTP 204.
  - اضافه شدن تست دسته‌ای با فواصل زمانی هوشمند (Staggered Batch Ping).
  - منوی System Tray کامل‌تر و لینک مستقیم به ریلیزهای گیت‌هاب.
- **v2.0.21:**
  - اضافه شدن پشتیبانی از آیکون روشن/تیره در تسک‌بار ویندوز.
  - اضافه شدن کلید میانبر `Ctrl+R` و دکمه تست مجزای هر سرور.
- **v2.0.14:**
  - مهاجرت بزرگ از فریم‌ورک Electron به **Tauri v2 + Rust**.
  - کاهش حجم اینستالر از ۱۰۰ مگابایت به ۳۰ مگابایت.
  - اصلاح روتینگ داخلی OpenConnect بدون نیاز به برنامه‌های کمکی جانبی.
- **v1.0.0 تا v1.4.1 (دوران Electron):**
  - توسعه اولیه بر پایه React، ادغام درایور Wintun، افزایش پهنای باند System Proxy تا ۵۰+ مگابیت با اصلاح ALPN، و پیاده‌سازی سابسکریپشن و بای‌پس ایران.

---

### ۵.۲. تغییرات نسخه اندروید (Android Mobile)

- **v1.3.51 تا v1.3.58 - Code 188 (آخرین بیلد پایدار - Multi-Subscription & Hysteria2):**
  - **سیستم Multi-Subscription**: اضافه شدن تب‌های افقی (Chips) برای فیلتر پروفایل‌ها بر اساس ساب‌اسکریپشن، دقیقا مشابه ویندوز. دارای تب "All Profiles" و امکان ویرایش/حذف ساب‌اسکریپشن با دکمه Edit.
  - **رفع مشکل دیتای Hysteria2**: کشف و رفع باگ ذخیره‌نشدن پارامتر `hysteriaObfs` در دیتابیس اندروید که باعث می‌شد کلاینت در ارسال `obfs=salamander` به سرور ناکام بماند و ترافیک دراپ شود.
  - نمایش Original Public IP کاربر قبل از اتصال در رابط کاربری اندروید، مشابه ویندوز.
  - حذف تنظیمات مخرب `up_mbps` و `down_mbps` از کانفیگ‌های خروجی Hysteria2 جهت پایداری اتصال.

- **v1.3.50 - Code 180:**
  - **رفع قطعی مجدد بایپس ایران:** جایگزینی DNS مستقیم شکن (`178.22.122.100`) با DNS عمومی `8.8.8.8`. به دلیل مسدودسازی یا اختلال روی شکن در برخی اپراتورها (مانند ایرانسل)، استفاده از `8.8.8.8` باعث می‌شود اپراتورها خودشان ترافیک UDP 53 را به DNS داخلی خودشان هایجک کنند و دامنه‌های ایرانی را با بالاترین پایداری و ۱۰۰٪ موفقیت رزولوشن برگردانند.

- **v1.3.49 - Code 179 (آخرین بیلد پایدار جهت پابلیش):**
  - **حذف کامل کانفیگ‌های پیش‌فرض جهت انتشار برنامه:** حذف پروفایل‌های هاردکدشده پیش‌فرض (`US-Reza`, `SSTP`, `openconnect`, `US`) از `VpnViewModel.kt`؛ نصب‌های جدید با محیطی کاملاً خام، تمیز و استاندارد جهت پابلیش بالا می‌آیند.
  - **تثبیت قطعی و پایدار بایپس روت‌های ایران (Bypass Iran Routes):**
    1. تغییر سرور `direct-dns` به آی‌پی عمومی و مطمئن شکن (`178.22.122.100` در دیتاسنتر آسیاتک تهران) به جای آی‌پی نامطمئن و پرایوت `10.202.10.202` که در شبکه دیتای همراه (همراه اول/ایرانسل) به دلیل تداخل با CGNAT رنج ۱۰ مسدود یا دراپ می‌شد و پایداری بایپس را مختل می‌کرد.
    2. فعال‌سازی پیش‌فرض بایپس ایران (`bypass_iran = true`) در تنظیمات و مقداردهی اولیه برنامه.
    3. خواندن مستقیم تنظیمات بایپس از `SharedPreferences` به عنوان Fallback در `VpnConnectionService` تا در صورت اجرای سرویس از حالت ریستارت یا عدم ارسال اینتنت، گزینه‌ها نادیده گرفته نشوند.
    4. اضافه کردن مستقیم متد `excludeRoute` در لایه کرنل لینوکس اندروید ۱۳+ برای اتصال‌های V2Ray/SingBox جهت بایپس قطعی و بدون تأخیر رنج‌های دولتی (`10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`).
- **v1.3.48 - Code 178:**
  - **رفع ارور هسته SingBox:** حذف پارامتر `detour: direct` از سرورهای `direct-dns` در `SingBoxConfigGenerator.kt` جهت جلوگیری از خطای `detour to an empty direct outbound makes no sense`.
  - افزودن مسیر مستقیم به آی‌پی‌های سرورهای DNS مستقیم در `route.rules` جهت هدایت تضمینی درخواست‌های DNS محلی بدون افتادن در تانل پروکسی.
  - آماده‌سازی و نصب نسخه نهایی در شبیه‌ساز.
- **v1.3.47 - Code 177:**
  - **رفع مشکل پریدن تنظیمات Split Tunneling:** ذخیره‌سازی خودکار برنامه‌های بایپس‌شده در `SharedPreferences` و بازیابی کامل آنها در شروع برنامه (`init`).
  - **رفع باگ نادیده گرفته شدن Bypass Iran Routes:**
    1. اصلاح ترتیب اولویت قوانین روتینگ SingBox: انتقال رول‌های دامنه‌ها و رنج‌های ایران به بالای جدول روتینگ قبل از رول پروکسی FakeIP (`198.18.0.0/15 -> proxy`).
    2. تفکیک و پشتیبانی از هر دو پسوند `"ir"` و `".ir"` در `domain_suffix` جهت جلوگیری از عدم تطابق.
    3. اصلاح تنظیمات DNS مستقیم و افزودن سرورهای مطمئن (403.online و Cloudflare/Google).
    4. پشتیبانی و بایپس کامل رنج‌های پرایوت دولتی (`10.0.0.0/8` و `172.16.0.0/12` و `192.168.0.0/16`) همراه با فعال بودن بایپس روت‌های ایران.
  - **آپدیت جامع‌ترین دیتابیس دامنه‌ها و آی‌پی‌های ایران:**
    - یکپارچه‌سازی و تجمیع ۱,۸۰۵ رنج CIDR رسمی RIPE NCC با پوشش ۱۰۰٪ فضای IPv4 ایران (`app/src/main/assets/iran_cidrs.txt`).
    - اضافه شدن بیش از ۵۷,۵۰۰ دامنه معتبر ایرانی غیر دات‌آی‌آر از مرجع `bootmortis/iran-hosted-domains` (`app/src/main/assets/iran_domains.txt`).
    - لودینگ بهینه بدون سربار حافظه در کلاس `IranIps.kt`.
- **v1.3.46 - Code 176:**
  - **رفع باگ حیاتی کرش:** حذف پارامتر `detour: direct` از تنظیمات سرور `direct-dns` در `SingBoxConfigGenerator.kt` جهت جلوگیری از ارور `detour to an empty direct outbound makes no sense` در هسته sing-box 1.12+.
  - تثبیت اجرای سرویس تانل و تست بدون نقص.
- **v1.3.45 - Code 175:**
  - **بازسازی اساسی معماری شبکه برای اینترنت همراه:**
    1. قرار دادن `proxy-dns` در ایندکس صفر برای رفع ارور `default server cannot be fakeip`.
    2. اضافه کردن اسنیفر `dns` و رول ربودن پورت ۵۳ (`hijack-dns`).
    3. فعال‌سازی اجباری `packet_encoding: "xudp"` در تمامی اوت‌باندهای VLESS و VMess.
    4. پر کردن صحیح پرچم‌های POSIX در `SingBoxEngine.kt` با بیت‌ماسک `IFF_UP | IFF_RUNNING`.
    5. تفکیک و فیلتر کردن NetworkCallbackهای سیستم با فلگ عدم محدودیت.
- **v1.3.40 تا v1.3.44 - Code 170 to 174:**
  - بهینه‌سازی سایز خروجی با ابزار R8 و ProGuard، جداسازی فایل‌های خروجی بر اساس معماری پردازنده (ARM64, ARMv7, x86, x86_64).
  - توسعه صفحه نمایش زنده لاگ‌ها (Logs Screen).
- **v1.0.0 تا v1.3.21 - Code 100 to 150:**
  - راه‌اندازی ساختار برنامه با Jetpack Compose، سرویس VpnService، ادغام اولیه هسته sing-box و پشتیبانی از Cisco AnyConnect.

---

## ۶. نگهداری، بهداشت مخزن و ساختار فایل‌های پروژه

پروژه به صورت کامل پاکسازی شده و از **۲۸ گیگابایت به ۱.۱ گیگابایت** کاهش حجم داشته است. برای حفظ سبکی مخزن در آینده به نکات زیر توجه شود:

### فایل‌هایی که باید همیشه حفظ شوند:
1. سورس‌کد کامل اندروید در [`app/`](file:///H:/Antigravity%20Projects/VPN%20APP/app) و کتابخانه [`app/libs/libbox.aar`](file:///H:/Antigravity%20Projects/VPN%20APP/app/libs/libbox.aar).
2. سورس‌کد کامل ویندوز در [`windows-app-tauri/`](file:///H:/Antigravity%20Projects/VPN%20APP/windows-app-tauri) و وابستگی‌های [`resources/`](file:///H:/Antigravity%20Projects/VPN%20APP/windows-app-tauri/resources).
3. آخرین فایل‌های خروجی و نصبی در ریشه پروژه:
   - ویندوز نصبی: `SecureVPN-v2.0.27-Setup.exe`
   - ویندوز پرتابل: پوشه `SecureVPN-Portable/` و فایل `SecureVPN.exe`
   - اندروید آماده نصب: `SecureVPN-v1.3.48.apk`
4. تصاویر رسمی پروژه در پوشه `assets/`.
5. مستندات رسمی: `DEVELOPMENT_SUMMARY.md` و `README.md`.

### فایل‌هایی که در صورت سنگین شدن پروژه می‌توان پاکسازی کرد:
- پوشه `windows-app-tauri/src-tauri/target/debug` (کش میانی بیلد Rust که حجم بالایی می‌گیرد و با دستور بیلد مجدداً ساخته می‌شود).
- پوشه `app/build/intermediates` در اندروید (با اجرای `gradlew clean` تمیز می‌شود).
- از قرار دادن فایل‌های باینری قدیمی (مثل ستاپ‌های نسخه‌های قبل، فایل‌های لاگ حجیم txt، و فایل‌های Zip موقت) در ریشه پروژه خودداری شود.

ثبت GitHub: تغییرات Android1.0.1 به مخزن خصوصی SecureVPN-Android، شاخهٔ main، commit `faf49eefa9487189bd25ec242ea716904edf4b45` پوش شدند و HEAD ریموت با local برابر بود. ریپوی Windows پوش نشد.

## بررسی شروع Google Play و AdMob — 2026-10-08

- مرورگر به Play Console حساب MRE Developer (Personal) دسترسی داشت؛ فقط Persian & Gregorian Calendar دیده شد، SecureVPN هنوز app record ندارد. نام SecureVPN در فرم وارد شد. Play اعلام کرد `com.vpnapp` و `com.securevpn` قبلاً استفاده شده‌اند؛ `com.rahanetmci.securevpn` آزاد بود، اما مالکیت دامنهٔ مربوطه هنوز تأیید نشده و هیچ شناسه‌ای ثبت نشد. اظهارنامه‌های سیاست Play و صادرات/رمزنگاری نیز تیک نخورده‌اند.
- با ورود کاربر به AdMob، اپ SecureVPN و بنر ثبت شدند؛ شناسه‌ها و وضعیت در بخش AdMob بالای همین سند و ANDROID_ADS.md آمده‌اند. شناسه‌های واقعی هنوز وارد APK نشده‌اند و demo IDs در بیلد تست مانده‌اند.
- پیش‌نیازهای build مانده: target/compile API36، همهٔ nativeها 16KB، upload key/Play App Signing و AAB. APK تست با Android Debug امضا شده و هنوز قابل ارسال نیست.
- در ANDROID_PLAY_PREPARATION.md وضعیت حساب، مراحل رسمی، مقررات آزمون Closed، VPN declaration، privacy/Data safety، app-ads.txt و موارد نیازمند مالکیت/تأیید صاحب حساب ثبت شده‌اند.
- منابع رسمی بررسی‌شده: Target API36 از 31اوت2026؛ شرط 12 آزمایشگر/14روز برای حساب‌های Personal مشمول؛ الزامات 16KB، VPN، Data safety و AdMob readiness.
- هیچ app record در Play ساخته، AAB/APK بارگذاری یا release منتشر نشده؛ دو اظهارنامهٔ قانونی داخل Create app را بدون تأیید مالک تیک نزدم.
