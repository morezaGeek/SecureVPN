## آخرین انتشار Windows 2.0.61 و Android 1.1.27 (رفع Start with Windows با Task Scheduler ادمین + تلاش مجدد Auto-Connect)، 2026-12-26

- **Windows `v2.0.61` (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `82c1828`، تگ `v2.0.61`. [ریلیز عمومی v2.0.61](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.61)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.61/SecureVPN-v2.0.61-Setup.exe)، `49,670,790` بایت. SHA256: `7c36dc0aca67a7e7018b96126abc86432c3e4e1af89fabee98ad722be3be7447`. پیاده‌سازی واقعی **Start with Windows** از طریق تسک زمان‌بندی‌شده `\SecureVPN-AutoStart` (`RunLevel=HighestAvailable`، بدون بلاک UAC و بدون محدودیت باتری/زمان)، همگام‌سازی خودکار پس از آپدیت، پاک‌سازی در Uninstall و تلاش مجدد خودکار **Auto-Connect** در صورت آماده نبودن شبکه بلافاصله پس از ساین‌این. شامل آخرین هسته‌های `sing-box 1.14.11-lx.61`، `Xray-core 26.12.22` و ۱۸ رول‌ست GEO `.srs` (`202612261118`).
- **Android `v1.1.27` (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `78b89af`، تگ `v1.1.27` (`versionCode = 32`). [ریلیز عمومی v1.1.27](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.27).

## انتشار پیشین Windows 2.0.60 و Android 1.1.27 (بازطراحی Smart Auto-Failover مبتنی بر تایم‌اوت + بنر شفاف + GEO `202612261118`)، 2026-12-26

- **Windows `v2.0.60` (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `cbd73c6`، تگ `v2.0.60`. [ریلیز عمومی v2.0.60](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.60)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.60/SecureVPN-v2.0.60-Setup.exe)، `49,661,387` بایت. SHA256: `922376b7658d24882099ebf01146a43add09cf24b3db0ae8ba9164b03058e3f2`. حذف پرش بی‌دلیل کشور (`urltest`)، افزودن واچ‌داگ سلامت بومی Rust با شرط ۳ تایم‌اوت پیاپی (~۱۰ ثانیه)، نمایش بنر شفاف `Smart Failover` با دکمهٔ `Switch back`، تغییر زنده بدون قطع اتصال، و به‌روزرسانی ۱۸ رول‌ست GEO `.srs` به `202612261118` (به‌همراه `sing-box 1.14.11-lx.61` و `Xray-core 26.12.22`).
- **Android `v1.1.27` (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `78b89af`، تگ `v1.1.27` (`versionCode = 32`). [ریلیز عمومی v1.1.27](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.27) شامل ۴ فایل APK هم‌تراز 16KB (`arm64-v8a`: `42,236,201` بایت، `armeabi-v7a`: `43,308,677` بایت، `x86`: `46,410,929` بایت، `x86_64`: `45,127,729` بایت) و `SHA256SUMS.txt` (`80015aadfe1a855ffc618d6700b6c69fa8d77c747840aa8ac49125d4b90845f8`). شامل واچ‌داگ سلامت پس‌زمینه با شرط ~۱۰ ثانیه تایم‌اوت، تست سرور پشتیبان بدون افتادن `tun0` (`VpnService.protect`)، سوییچ زنده و نمایش بنر شفاف `Smart Failover` + دکمهٔ `Switch back` در گوشی و Android TV + آپدیت GEO `202612261118` (بدون آپلود گوگل‌پلی).

## انتشار پیشین Windows 2.0.59 و Android 1.1.26 (اصلاح نصاب NSIS برای بستن هسته‌های یتیم)، 2026-12-26

- **Windows `v2.0.59` (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `ea8e5bc`، تگ `v2.0.59`. [ریلیز عمومی v2.0.59](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.59)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.59/SecureVPN-v2.0.59-Setup.exe)، `49,609,573` بایت. SHA256: `eff4e384e8b393626448e2cf796460ec4b1d4d588d55ab73ff904418cbabd0e5`. افزودن `StopBundledCoreProcesses` در نصاب NSIS (`installer.nsi`) برای بستن خودکار `sing-box.exe` / `xray.exe` / `openconnect.exe` یتیم Secure VPN پیش از استخراج یا حذف فایل‌ها و رفع خطای `Error opening file for writing` در ارتقا از نسخه‌های قبلی؛ شامل تمامی بهبودهای `v2.0.58` و جدیدترین هسته‌های `sing-box 1.14.11-lx.61`، `Xray-core 26.12.22` و ۱۸ رول‌ست GEO `.srs` (`202612251149`).
- **Android `v1.1.26` (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `8df7e1c`، تگ `v1.1.26` (`versionCode = 31`). [ریلیز عمومی v1.1.26](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.26).

## انتشار پیشین Windows 2.0.58 و Android 1.1.26 (رفع خطای `initialize cache-file: timeout` + مقاوم‌سازی آپدیتر)، 2026-12-26

- **Windows `v2.0.58` (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `58bea08`، تگ `v2.0.58`. [ریلیز عمومی v2.0.58](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.58)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.58/SecureVPN-v2.0.58-Setup.exe)، `49,597,903` بایت. SHA256: `0c765bbbc534ade3cdc145afae3186c3c3b8be06ed011efadb55b22df6d45664`. افزودن Windows Job Object (`KILL_ON_JOB_CLOSE`)، پاک‌سازی هسته‌های یتیم Secure VPN در شروع و پیش از اتصال، انتقال `singbox-cache.db` به `%LOCALAPPDATA%\SecureVPN\`، حذف سرور Relay از لیست `urltest` و مقاوم‌سازی آپدیتر (`ShellExecuteW` + استفاده مجدد از نصاب تأییدشده + جلوآوردن پنجره باز Setup). شامل آخرین هسته‌های `sing-box 1.14.11-lx.61`، `Xray-core 26.12.22` و ۱۸ رول‌ست GEO `.srs` (`202612251149`).
- **Android `v1.1.26` (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `8df7e1c`، تگ `v1.1.26` (`versionCode = 31`). [ریلیز عمومی v1.1.26](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.26).

## انتشار پیشین Windows 2.0.57 و Android 1.1.26 (رفع باگ Disconnect طولانی + آخرین هسته sing-box 1.14.11-lx.61 و GEO)، 2026-12-26

- **Windows `v2.0.57` (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `7869731`، تگ `v2.0.57`. [ریلیز عمومی v2.0.57](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.57)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.57/SecureVPN-v2.0.57-Setup.exe)، `49,601,942` بایت. SHA256: `040447ac550a294756310f7e77873fc0840831ead14b953ed78b0763d7b45dd1`. رفع ریشه‌ای کندی/گیرکردن روی `DISCONNECTING...` (به‌ویژه هنگام تغییر Relay / تنظیمات زنده)، اصلاح `dialerProxy` برای `downloadSettings` در XHTTP Relay و باندل جدیدترین هسته‌های `sing-box 1.14.11-lx.61`، `Xray-core 26.12.22` و ۱۸ رول‌ست GEO `.srs` (`202612251149`).
- **Android `v1.1.26` (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `8df7e1c`، تگ `v1.1.26` (`versionCode = 31`). [ریلیز عمومی v1.1.26](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.26) شامل ۴ فایل APK هم‌تراز 16KB (`arm64-v8a`: `42,224,893` بایت، `armeabi-v7a`: `43,297,369` بایت، `x86`: `46,399,621` بایت، `x86_64`: `45,116,425` بایت) و `SHA256SUMS.txt` (`d0f65df711d0e32b5e3a952a5180223b670efbca884a5f2aab753a509ee82f82`). شامل ارتقای `libbox` به `sing-box 1.14.11-lx.61` بازسازی‌شده با هم‌ترازی 16KB (`NDK r30`)، `Xray-core 26.12.22`، ۱۸ رول‌ست GEO `.srs` (`202612251149`) و اصلاح `dialerProxy` برای XHTTP Relay (بدون آپلود گوگل‌پلی بنا به درخواست کاربر).

## انتشار پیشین Windows 2.0.56 و Android 1.1.25 (تکمیل فازهای ۲ تا ۶ + کلاینت بومی IKEv2)، 2026-12-26

- **Windows `v2.0.56` (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `cb4b1fe`، تگ `v2.0.56`. [ریلیز عمومی v2.0.56](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.56)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.56/SecureVPN-v2.0.56-Setup.exe)، `49,566,305` بایت. SHA256: `7a97afeb8faf1f4bf30a59e9b028c4c3b7548f9e724bf984adc8374543135a8a`. شامل Auto-Failover (`urltest`)، Auto-Connect، TLS Fragment (sing-box + Xray `finalmask.tcp`)، Proxy Chaining / WARP Relay، Dynamic WFP Kill Switch، Allow LAN، Per-App Split Tunneling، کلاینت بومی Windows RAS IKEv2، تاریخچه مصرف حجم، تولید/اسکن آفلاین QR، بکاپ رمزنگاری‌شده `.svpn` و رابط دوزبانه EN/FA + RTL.
- **Android `v1.1.25` (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `81f5f56`، تگ `v1.1.25` (`versionCode = 30`). [ریلیز عمومی v1.1.25](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.25) شامل ۴ فایل APK هم‌تراز 16KB (`arm64-v8a`: `43,491,801` بایت، `armeabi-v7a`: `44,624,717` بایت، `x86`: `47,722,405` بایت، `x86_64`: `46,434,281` بایت) و `SHA256SUMS.txt` (`0dc5d715c1c7ff2c41540d62c3be58120891adea0d592e1758e5d459aeeea820`). شامل Auto-Failover (`urltest`)، Auto-Connect on Launch & Boot، TLS Fragment + Proxy Chaining، دامنه‌ها و IPهای بایپس سفارشی، کلاینت بومی Android 11+ IKEv2 (`VpnManager`) با EAP & PSK، Quick Settings Tile، بکاپ رمزنگاری‌شده `.svpn` و رابط دوزبانه EN/FA + RTL (بدون آپلود گوگل‌پلی بنا به درخواست کاربر).

## انتشار پیشین Windows 2.0.55 و Android 1.1.24 (فاز ۱ + فیکس قفل VPN/Proxy)، 2026-12-25

- **Windows `v2.0.55` (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `d5685492d8147efccd7fba047b26949fb6e1f32a`، تگ `v2.0.55`. [ریلیز عمومی v2.0.55](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.55)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.55/SecureVPN-v2.0.55-Setup.exe)، `49,430,585` بایت. SHA256: `6a85afa0379b5123a94cab2193a5315a6228508ab8f5e84d8c804ba0b26b98ca`. قفل‌شدن کامل سوییچ **VPN / Proxy** هنگام اتصال و ایمن‌سازی teardown هنگام قطع، همراه با تمامی قابلیت‌های فاز ۱ از `v2.0.54`.
- **Windows `v2.0.54` (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `8621849`، تگ `v2.0.54`. [ریلیز عمومی v2.0.54](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.54)؛ `SecureVPN-v2.0.54-Setup.exe` (`49,418,845` بایت، SHA256: `45ebfae62071a06e12e687965d10d454d20c45112a1b550b6c9e39a4be9d8370`).
- **Android `v1.1.24` (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `e0368532615b188135569ea5ff30ddcda635f243`، تگ `v1.1.24` (`versionCode = 29`). [ریلیز عمومی v1.1.24](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.24) شامل ۴ فایل APK هم‌تراز 16KB (`arm64-v8a`: `43,458,401` بایت، `armeabi-v7a`: `44,591,317` بایت، `x86`: `47,689,005` بایت، `x86_64`: `46,400,881` بایت) و `SHA256SUMS.txt` (`f9adef3af187279dd77c27548313c155cbedc1ff7e4bdbf57b6461f4abc6b368`).
- **Google Play Internal Testing AAB آماده (`29 / 1.1.24`):** باندل `SecureVPN-Play-1.1.24/SecureVPN-1.1.24-play.aab` (`164,193,938` بایت، SHA256: `3b1462916f1fb9a77e134c9ff8deca2bf64d7b8ee99b7fee1c02d405e1f5dd78`، هم‌تراز 16KB، `-PplayInternalBuild=true`).

## انتشار پیشین Windows 2.0.53، 2026-12-25

- **Windows (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `d893513977fc7782497a24526e8f64d528053020`، تگ `v2.0.53`. [ریلیز عمومی v2.0.53](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.53)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.53/SecureVPN-v2.0.53-Setup.exe)، `48,492,032` بایت. SHA256: `431a9baa3c25752c597574531c9e504ff7794c15a449b0a16d7e2c7163db66cf`. شامل انتخابگر هماهنگ **VPN / System Proxy (`127.0.0.1:2080`)** در سایدبار و صفحه اصلی با پشتیبان‌گیری و بازگردانی خودکار تنظیمات پروکسی ویندوز هنگام قطع یا بستن برنامه و نمایش دقیق نسخه روی دکمه آپدیت سایدبار.

## انتشار پیشین Windows 2.0.52 و Android 1.1.23 (GitHub + Play Internal)، 2026-12-24

- **Windows (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `9c18564`، تگ `v2.0.52`. [ریلیز عمومی v2.0.52](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.52)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.52/SecureVPN-v2.0.52-Setup.exe)، `48,465,053` بایت. SHA256: `e204e4edf35f176a97a85e1559ac748cfaa5db7f6dcbcd4a91c3fadd0f8d22be`. شامل روتینگ دقیق ۳ لایه ایران با ۱۲ فایل باینری `.srs` قابل آپدیت (`202612231152`)، پینگ خودکار ۵ ثانیه‌ای پیش‌فرض، چیدمان بالاتر تنظیمات بایپس ایران (پیش از `TCP No Delay`) و هسته‌های `sing-box 1.14.10-lx.60` و `Xray-core 26.12.22`.
- **Android (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `75d1844238a7bea00abf047c657ccb33097532ee`، تگ `v1.1.23` (`versionCode = 28`). [ریلیز عمومی v1.1.23](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.23) شامل ۴ فایل APK هم‌تراز 16KB (`arm64-v8a`: `42,505,597` بایت، `armeabi-v7a`: `43,638,513` بایت، `x86`: `46,736,201` بایت، `x86_64`: `45,448,077` بایت) و `SHA256SUMS.txt`.
- **Google Play Internal Testing (`28 / 1.1.23`):** باندل `SecureVPN-Play-1.1.23/SecureVPN-1.1.23-play.aab` (`163,195,150` بایت، SHA256: `70e5ff21756cb9dea96d5c1303c6bb32cba86789745e50ccdc0e070e3583ed03`، هم‌تراز 16KB) با `-PplayInternalBuild=true` ساخته و روی [ترک Internal testing گوگل پلی](https://play.google.com/apps/internaltest/4700834480954648397) منتشر و فعال شد.

## انتشار پیشین Windows 2.0.51 و Android 1.1.22، 2026-12-23

- **Windows (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `ac018dae847a121e290b7d6384573b95eae41564`، تگ `v2.0.51`. [ریلیز عمومی v2.0.51](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.51)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.51/SecureVPN-v2.0.51-Setup.exe)، `48,177,680` بایت. SHA256: `fedddd0c9c1430a9449e5dff163baa1be1688b371b432cfe2100f5279c07aaf5`. شامل هسته‌های `sing-box 1.14.10-lx.60` و `Xray-core 26.12.22`.
- **Android (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `3663431149f47b02a0d0c3cd40a82e235196caf4`، تگ `v1.1.22` (`versionCode = 27`). [ریلیز عمومی v1.1.22](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.22) شامل ۴ فایل APK هم‌تراز 16KB (`arm64-v8a`: `42,247,913` بایت، `armeabi-v7a`: `43,380,829` بایت، `x86`: `46,478,517` بایت، `x86_64`: `45,190,393` بایت) و `SHA256SUMS.txt` با اصلاح لوپ پیوسته انیمیشن حالت متصل.

## انتشار پیشین Android 1.1.21، 2026-12-23

- **Android (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `7020724cb1e55381e14d75f751ebec5dd757f6c7`، تگ `v1.1.21` (`versionCode = 26`). [ریلیز عمومی v1.1.21](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.21).

## انتشار پیشین Android 1.1.20، 2026-12-13

- **Android (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `8481da8d516bb3bab0b077dcaaa857d4dace89be` (گیتهاب) / `07da04ba3fc98e818e81dba8cea74967fb041365` (Play)، تگ `v1.1.20` (`versionCode = 25`). [ریلیز عمومی v1.1.20](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.20).

## انتشار پیشین Windows 2.0.50، 2026-12-21

- **Windows (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `5d211e57268786b86b4ae5a9756de10b0f4308a2`، تگ `v2.0.50`. [ریلیز عمومی v2.0.50](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.50)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.50/SecureVPN-v2.0.50-Setup.exe)، `47,740,225` بایت. SHA256: `214d7421db13b2859479fd902cab301928abf93e160f7443df2105ab20758c0e`.

## انتشار پیشین Windows 2.0.49، 2026-12-21

- **Windows (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `29c0497266b88ab657b280469a018ac1c6cd322c`، تگ `v2.0.49`. [ریلیز عمومی v2.0.49](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.49)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.49/SecureVPN-v2.0.49-Setup.exe)، `47,756,350` بایت. SHA256: `627b93ec2ce0f7f517c11d9061d24e9ab5f73764f08a6362af787631a847dc75`.

## انتشار پیشین Windows 2.0.48، 2026-12-13

- **Windows (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `e4d8b099eab68f774fe9ce86ace41ccb98afb637`، تگ `v2.0.48`. [ریلیز عمومی v2.0.48](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.48)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.48/SecureVPN-v2.0.48-Setup.exe)، `47,642,340` بایت. SHA256: `6e3f108ce705009400a9659af5e449babc1f1ac2ea6d2cef79b5e7f458388cad`.

## انتشار پیشین Android 1.1.19، 2026-12-13
- **Android (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `7180d52`، تگ `v1.1.19` (`versionCode = 24`). [ریلیز v1.1.19](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.19) + منتشرشده در Google Play Internal Testing (`24 / 1.1.19`).

## انتشار پیشین Windows 2.0.47 و Android 1.1.19، 2026-12-13

- **Windows (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `3c34973`، تگ `v2.0.47`. [ریلیز عمومی v2.0.47](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.47)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.47/SecureVPN-v2.0.47-Setup.exe)، `37,290,358` بایت. SHA256: `7c14959ee22e8bd18e6b567f5499f5187cab760e0f83b0a85ac989458e0af2a9`.
- **Android (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `7180d52`، تگ `v1.1.19` (`versionCode = 24`). [ریلیز v1.1.19](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.19) شامل ۴ فایل APK تفکیک‌شده (`arm64-v8a`، `armeabi-v7a`، `x86`، `x86_64`) و `SHA256SUMS.txt` (همگی در حالت draft بررسی digest، روی شبیه‌ساز Android TV 1080p تست عملی و سپس منتشر شدند). باندل Play `SecureVPN-1.1.19-play.aab` (`105,598,794` بایت، SHA-256: `6b4b2b73f951864e23f3ced12039958b386b562cfef0dd6a2d8500cb7448f0b3`) در `SecureVPN-Play-1.1.19/` ساخته و اعتبارسنجی شده است.

## انتشار پیشین Android 1.1.18، 2026-12-13
- **Android (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `7329978`، تگ `v1.1.18` (`versionCode = 23`). [ریلیز v1.1.18](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.18).

## انتشار پیشین Android 1.1.17، 2026-12-02
- **Android (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `f8342fd`، تگ `v1.1.17` (`versionCode = 22`). [ریلیز v1.1.17](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.17) + منتشرشده در Play Internal Testing (`22 / 1.1.17`).

## انتشار پیشین Android 1.1.16، 2026-12-02
- **Android (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `1c70abc`، تگ `v1.1.16` (`versionCode = 21`). [ریلیز v1.1.16](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.16) شامل پشتیبانی Google TV / Android TV.

## آخرین انتشار Windows 2.0.46 و Android 1.1.15، 2026-11-28

- **Windows (`morezaGeek/SecureVPN`، شاخهٔ `main`):** کامیت `709c483a17c1c5776d89680f74eb6655eef0b7ce`، تگ `v2.0.46`. [ریلیز عمومی v2.0.46](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.46)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.46/SecureVPN-v2.0.46-Setup.exe)، `37,273,932` بایت. SHA256: `26ba87b5890236231345a6cde7e8510bc971a45754dcc4fbcaa70c767c5189aa`.
- **Android (`morezaGeek/SecureVPN-Android`، شاخهٔ `main`):** کامیت `864438d1d908964642abfd1069c65dbab581abf4`، تگ `v1.1.15` (`versionCode = 20`). [ریلیز v1.1.15](https://github.com/morezaGeek/SecureVPN-Android/releases/tag/v1.1.15) شامل ۴ فایل APK تفکیک‌شده (`arm64-v8a`، `armeabi-v7a`، `x86`، `x86_64`) و `SHA256SUMS.txt` (همگی در حالت draft بررسی digest و سپس منتشر شدند).

## آخرین انتشار Windows 2.0.38، 2026-10-10

مخزن `morezaGeek/SecureVPN`، شاخهٔ `main`. [ریلیز عمومی v2.0.38](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.38)؛ [نصاب Windows x64](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.38/SecureVPN-v2.0.38-Setup.exe)، 36,854,350 بایت. SHA256: `4DC63DEE4F439D151BCCE0C975FE5A5E5E62707BED7E9612E56076E23A2E57AC`.

کد محصول در commit `a0c156343db6e858ca4cc87de4c5a0f9c1f4a650` است؛ tag v2.0.38 به همین commit اشاره می‌کند. GitHub asset دانلود مجدد و hash، حجم و digest `sha256:` بررسی شدند. Handoff/changelog پس از انتشار در یک commit مستنداتی جدا پوش می‌شود. برای انتشار از helper محلی `scratch/windows-diagnostics/publish-2.0.38.cjs` استفاده شد؛ توکن فقط از `scratch/github-token.private.txt` خوانده شد و در GitHub سورس یا asset قرار نگرفت. Android AAB این انتشار شامل نیست.

# GitHub publication handoff — 2026-10-06

مخزن: `morezaGeek/SecureVPN`، شاخهٔ `main`.

## آخرین انتشار Windows2.0.37، 2026-10-06

[SecureVPN-v2.0.37-Setup.exe](<H:/Antigravity Projects/VPN APP/SecureVPN-v2.0.37-Setup.exe>)، x64، **36,849,111 بایت**، حدود35.14MiB، SHA256 `A3F443DC2A11BF378CFE5C3306228E0C710D11F10C4C436B0348C28D6AAE39ED`.
helper محلی `scratch/windows-diagnostics/publish-2.0.37.cjs`؛ سورس `c2d3e76c3869f34c5eb1b5995f69034fd1889769` ابتدا push، سپس asset draft/download/hash و انتشار عمومی/digest/tag تأیید شدند. تصویر کاربر نصب36 را تأیید می‌کند.37 هنوز دستی نصب نشده است.

- انتشار37 تکمیل شد: سورس `c2d3e76c3869f34c5eb1b5995f69034fd1889769` روی main پوش و tag v2.0.37 روی همان commit تأیید شد. [ریلیز عمومی37](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.37) و [installer](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.37/SecureVPN-v2.0.37-Setup.exe)، 36,849,111بایت، SHA256 `A3F443DC2A11BF378CFE5C3306228E0C710D11F10C4C436B0348C28D6AAE39ED`. فایل draft قبل از عمومی‌شدن دانلود مجدد و hash، سپس digest/اندازه/tag عمومی تأیید شدند. دکمهٔ Check for Updates هم در همان build نهایی37 است؛ React workflow و TypeScript بعد از افزودن آن مجدداً پاس شدند.
- آزمون خودکار کلیک Update در نسخهٔ نصب‌شده36 همچنان به دسترسی ابزار به اپ Administrator محدود است؛ نتیجهٔ ارتقای واقعی36به37 را تأیید نمی‌کنیم.37 دستی نصب نشده است؛ کاربر می‌تواند در36 از Settings/About > Check for Updates مسیر واقعی ارتقا را تست کند. دانلود موازی برای آپدیت‌های بعدی از37 فعال خواهد بود.


دانلود موازی متعلق به کد37 است؛ دانلود خود37 از client36 همچنان تک‌اتصال خواهد بود. برای A/B همان فایل36،86.47ثانیه تک‌اتصال و12.52ثانیه موازی و hash صحیح تأیید شدند.

## انتشار قبلی Windows2.0.36، 2026-10-06

[SecureVPN-v2.0.36-Setup.exe](<H:/Antigravity Projects/VPN APP/SecureVPN-v2.0.36-Setup.exe>)، x64، **36,785,885 بایت**، حدود35.08MiB. SHA256: `D5F74AC646B1C19644FDA4CD445A1402D3F0E8CF3D354A9A857C78EC879BDBA8`.
helper محلی `scratch/windows-diagnostics/publish-2.0.36.cjs`؛ سورس `057dd859b4158c8e1e160ceaf4e335be0b9d598b` ابتدا push، فایل در draft آپلود/download/hash و سپس عمومی و digest/tag تأیید شدند. نسخهٔ نصب‌شده35 باقی می‌ماند تا نشان Update بعد از انتشار36 بررسی شود؛ نصب دستی36 انجام نشده است.

- انتشار36 تکمیل شد: سورس `057dd859b4158c8e1e160ceaf4e335be0b9d598b` روی main پوش و tag v2.0.36 روی همان commit تأیید شد. [ریلیز عمومی36](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.36) و [installer](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.36/SecureVPN-v2.0.36-Setup.exe)، 36,785,885بایت، SHA256 `D5F74AC646B1C19644FDA4CD445A1402D3F0E8CF3D354A9A857C78EC879BDBA8`. فایل draft قبل از عمومی‌شدن دانلود مجدد و hash، سپس digest/اندازه/tag عمومی تأیید شدند.
- بررسی UI بعد از انتشار: نسخهٔ نصب‌شده35 در Profiles/Sale باز است و هنوز Releases نشان می‌دهد؛ اجرای Administrator طبق پیام ابزار higher Windows integrity دسترسی به دکمه‌ها را محدود کرده است. از کاربر خواسته شد در35 Check for Updates را بزند. این آزمون تا دریافت پاسخ کاربر تأییدشده نیست؛36 دستی نصب نشده است.

کاربر دانلود/نصب35 را در۶اکتبر تأیید کرد؛ تصویر UI نسخه35 را نشان می‌دهد. نتیجهٔ آزمون35 تکمیل‌شده است؛ این به‌تنهایی آزمون ارتقای35به36 نیست.

## انتشار قبلی Windows2.0.35 — 2026-10-06

[ریلیز35](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.35)، commit/tag `b1fc54c49d0781f3c299379c5c0639056770cd93`. [فایل نصب](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.35/SecureVPN-v2.0.35-Setup.exe)،36,827,328بایت؛ SHA256 `EF38A372368614DF7530CFD19E91CC83AB46F07A2C46F29FF64725889757D25D`. سورس اول push شد؛ فایل draft دانلود مجدد/hash و سپس انتشار عمومی/digest/tag تأیید شدند.

helper محلی `scratch/windows-diagnostics/publish-2.0.35.cjs` و گزارش `published-2.0.35.json`؛ فقط توکن مرکزی پروژه را می‌خواند. نسخه/hash helperهای قبلی برای انتشار جدید مناسب نیستند.

نصب دستی35 قبل از آزمون نشان انجام نشد. نسخهٔ نصب‌شده34 با Administrator اجرا شده و ابزار UI نمی‌تواند کلیک کند؛ از کاربر خواسته شد Settings/About/Check for Updates و نصب از نشان را امتحان کند. نتیجهٔ واقعی این آزمون جدا در ChatGPT ChangeLOG.md ثبت می‌شود؛ انتشار/تست downloader، جای آزمون UI را نمی‌گیرد.

توکن پروژه در **2026-10-03** به‌روز و دسترسی خواندن مخزن/پوش با GitHub API تأیید شد. مقدار توکن تنها در فایل محلی `scratch/github-token.private.txt` نگهداری می‌شود. این فایل و تمام پوشهٔ scratch توسط Git نادیده گرفته می‌شوند؛ مقدار توکن در مستندات، کامیت، URL ریموت یا asset ریلیز قرار نگیرد.

برای Antigravity در همین workspace: توکن را از این فایل بخوان؛ از مقادیر قدیمی داخل اسکریپت‌ها یا اطلاعات ورود ذخیره‌شدهٔ Git استفاده نکن. چهار helper قدیمی در scratch اکنون از فایل مرکزی می‌خوانند. این helperها نسخه‌های قدیمی را هدف گرفته‌اند و برای انتشار تازه اجرا نشوند.

اسکریپت محلی انتشار Windows2.0.32: `scratch/windows-diagnostics/publish-2.0.32.cjs`. عملیات `inspect`، `push`، `release` و `verify` دارد؛ release پس از پوش سورس، نصب‌کننده را در draft آپلود می‌کند، فایل آپلودشده را دانلود و SHA256 را بررسی می‌کند، سپس ریلیز را عمومی می‌کند و تطبیق tag با کامیت را تأیید می‌کند. verify وضعیت عمومی و لینک نهایی را بررسی می‌کند. اسکریپت صرفاً از توکن پروژه استفاده می‌کند و از credential store چیزی نمی‌خواند.

توکن خصوصی روی GitHub منتشر نمی‌شود؛ clone تازه آن را ندارد و باید توکن اختصاصی محیطش را فراهم کند.

فایل انتشار: `SecureVPN-v2.0.32-Setup.exe`، **30,267,577 بایت**.

SHA256: `DAF84EAB301B4248A0819C7DC4781E1798FFFCCBDEDCC7368BF1E42CAF111C9D`.

انتشار در2026-10-03 تکمیل شد: [Windows v2.0.32](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.32)، tag روی کامیت `8f59c382e41ea570c4fd7d6e3f7a7efaad685f18`. سورس روی main پوش و ریلیز عمومی شد؛ فایل آپلودشده با دانلود مجدد و SHA256 بررسی شد.

[دانلود نصب‌کننده](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.32/SecureVPN-v2.0.32-Setup.exe).

## قرارداد آپدیت داخل اپ، از Windows2.0.34

### ترتیب الزامی نسخهٔ بعد — درخواست کاربر، 2026-10-04

نسخهٔ بعد ابتدا باید با سورس و نصب‌کنندهٔ معتبر روی GitHub منتشر شود؛ سپس نشان Update از داخل نسخهٔ قبلی آزمایش شود. پیش از این آزمون، نصب‌کنندهٔ نسخهٔ جدید را دستی روی نسخهٔ قبلی نصب نکن، چون امکان بررسی تشخیص آپدیت از بین می‌رود.

1. برای شروع آزمون، نسخهٔ2.0.34 باید نصب باشد؛ نسخه‌های قدیمی‌تر این قابلیت را ندارند. نسخهٔ آزمایش‌شونده باید بزرگ‌تر از2.0.34 باشد.
2. سورس را push و ریلیز stable با asset دقیق و digest معتبر منتشر کن؛ دانلود عمومی و SHA256 را تأیید کن.
3. در نسخهٔ2.0.34 از Settings/About بررسی دستی را اجرا کن؛ نمایش نشان Update پایین sidebar و نسخهٔ پیشنهادی را بررسی کن.
4. با همان نشان، دانلود/درصد/اجرای نصب‌کننده و حفظ تنظیمات پیش‌فرض را بررسی کن؛ بعد از نصب، نسخهٔ جدید و ناپدیدشدن نشانِ آپدیت نسخهٔ برابر را تأیید کن.
5. نتیجهٔ واقعی و هر محدودیت آزمون را در ChatGPT ChangeLOG.md ثبت کن. انتشار موفق به‌تنهایی اثبات کارکرد نشان و مسیر نصب نیست.

اپ فقط ریلیزهای عمومی stable همین مخزن با tag `v<semver>` و asset دقیق `SecureVPN-v<semver>-Setup.exe` را برای ارتقا می‌پذیرد. فایل باید به‌عنوان GitHub release asset آپلود شود تا metadata آن `digest` معتبر SHA256 داشته باشد. draft/prerelease، فایل Android، نسخهٔ برابر/قدیمی و URL خارجی نادیده گرفته می‌شوند. هیچ PAT در کلاینت آپدیت وجود ندارد.

آخرین نسخهٔ منتشرشده در۴اکتبر۲۰۲۶: [Windows2.0.34](https://github.com/morezaGeek/SecureVPN/releases/tag/v2.0.34)، tag روی کامیت `bbd3de728ae069c1dbd0a8a381640aa740f51024`. سورس روی main پوش و فایل آپلودشده با دانلود مجدد/SHA256 تأیید شد. [دانلود نصب‌کننده34](https://github.com/morezaGeek/SecureVPN/releases/download/v2.0.34/SecureVPN-v2.0.34-Setup.exe).

helper این انتشار `scratch/windows-diagnostics/publish-2.0.34.cjs` است؛ عملیات inspect/push/release/verify با توکن خصوصی مرکزی انجام می‌شود و helper Git از credential store استفاده نمی‌کند. گزارش دقیق انتشار در `scratch/windows-diagnostics/published-2.0.34.json` است. برای نسخهٔ بعدی، helper34 یا32 را بدون تطبیق نسخه/نام/hash اجرا نکن. SHA256 فایل34: `BC4B501E084CFF4DE8DC2C86F2273709FB46256E2D0425BA94563BF00AB1B326`، حجم30,339,736بایت؛ metadata عمومی digest معتبر دارد. قرارداد و آزمون‌ها در `windows-app-tauri/src-tauri/installer/README.md` ثبت شده‌اند. توکن وارد asset یا سورس نشده است.
