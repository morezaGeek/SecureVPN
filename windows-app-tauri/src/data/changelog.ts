export type ChangelogTag = 'new' | 'improved' | 'fixed' | 'cores'

export interface ChangelogItem {
    tag: ChangelogTag
    en: string
    fa: string
}

export interface ChangelogEntry {
    version: string
    date: string
    titleEn: string
    titleFa: string
    items: ChangelogItem[]
}

export const CHANGELOG_ENTRIES: ChangelogEntry[] = [
    {
        version: '2.1.2',
        date: '2026-12-31',
        titleEn: 'Hotspot Diagnostic Logger & One-Click Windows WLAN / icssvc Report Export',
        titleFa: 'افزودن لاگ عیب‌یابی دقیق هات‌اسپات و خروجی یک‌کلیکی رویدادهای وای‌فای ویندوز',
        items: [
            {
                tag: 'new',
                en: 'Added opt-in Hotspot Diagnostic Logging toggle in the Hotspot tab: records live Wi-Fi STA BSSID/channel/band roaming, SoftAP state transitions, NCSI connectivity level, client joins/drops, ARP table, routing, and WinRT HRESULTs.',
                fa: 'افزودن کلید فعال‌سازی لاگ عیب‌یابی دقیق هات‌اسپات در صفحه Hotspot: ثبت زنده تغییر چنل/BSSID وای‌فای، وضعیت SoftAP، سطح NCSI، اتصال/قطع کلاینت‌ها، جدول ARP، روتینگ و خطاهای WinRT.'
            },
            {
                tag: 'new',
                en: 'Added one-click Export Hotspot Log (.txt) & Open Logs Folder buttons that collect the live session timeline plus the last 20 minutes of Windows WLAN-AutoConfig (802.11 reason codes), NCSI, NetworkProfile, and System Wi-Fi/icssvc/DHCP Event Logs with automatic password redaction.',
                fa: 'افزودن دکمه یک‌کلیکی Export Hotspot Log برای دریافت فایل متنی کامل شامل تایم‌لاین زنده و لاگ ۲۰ دقیقه اخیر Windows WLAN-AutoConfig (کد دلیل قطع 802.11)، NCSI و سرویس‌های وای‌فای/icssvc با حذف خودکار رمز وای‌فای.'
            }
        ]
    },
    {
        version: '2.1.1',
        date: '2026-12-31',
        titleEn: 'Wi-Fi Hotspot Laptop Stability Fix (No 5-Min Drops / No Multi-Client Hang) + Fresh Cores & GEO',
        titleFa: 'رفع قطعی ۵ دقیقه‌ای و هنگ هات‌اسپات وای‌فای با چند دستگاه + آخرین هسته‌ها و GEO',
        items: [
            {
                tag: 'fixed',
                en: 'Fixed Windows Wi-Fi VPN Hotspot dropping after ~5 minutes on laptops by overriding icssvc PeerlessTimeoutEnabled & PublicConnectionTimeout registry timers (restored cleanly on stop) and keeping the system/Wi-Fi awake while sharing.',
                fa: 'رفع مشکل قطع شدن خودکار هات‌اسپات پس از ~۵ دقیقه روی لپ‌تاپ‌ها با غیرفعال‌سازی مستقیم تایمرهای رجیستری icssvc و جلوگیری از Sleep سیستم حین اشتراک‌گذاری.'
            },
            {
                tag: 'fixed',
                en: 'Fixed instant re-disconnect on hotspot restart: debounced transient InTransition/Unknown Wi-Fi channel transitions and added automatic icssvc service reset & self-recovery when Windows drops the hotspot.',
                fa: 'رفع قطعی فوری هنگام اتصال مجدد هات‌اسپات با تحمل نوسان‌های موقت InTransition و ریست/ریکاوری خودکار سرویس icssvc ویندوز.'
            },
            {
                tag: 'fixed',
                en: 'Eliminated app freezes with 4–8 connected hotspot clients: added strict timeouts on all WinRT hotspot operations, detached non-blocking stop, bounded single-flight client polling, and replaced heavy /connections polling with O(1) Clash /traffic streaming.',
                fa: 'رفع کامل هنگ برنامه هنگام اتصال هم‌زمان ۴ تا ۸ دستگاه: اعمال تایم‌اوت روی تمام فراخوانی‌های WinRT/icssvc، توقف غیرمسدودکننده، و جایگزینی خواندن سنگین /connections با استریم فوق‌سبک /traffic.'
            },
            {
                tag: 'cores',
                en: 'Updated bundled sing-box-lx to 1.14.12-lx.65 and all 18 Iran GEO/Security .srs rule-sets to 202612301220 (alongside Xray-core 26.12.22 & OpenVPN 2.7.10).',
                fa: 'به‌روزرسانی هسته باندل‌شده sing-box-lx به 1.14.12-lx.65 و هر ۱۸ فایل GEO/امنیتی ایران به 202612301220.'
            }
        ]
    },
    {
        version: '2.1.0',
        date: '2026-12-29',
        titleEn: 'OpenVPN Support & Full Linux Edition (Debian .deb / RedHat .rpm, Headless & Desktop)',
        titleFa: 'پشتیبانی کامل OpenVPN و انتشار نسخه جامع لینوکس (دبیان و ردهت — با GUI و بدون GUI)',
        items: [
            {
                tag: 'new',
                en: 'Full OpenVPN 2.7 support: import .ovpn files or openvpn:// URIs with inline certificates, security directive sanitizer, Management Interface v3 live stats & credentials, WFP/nftables Kill Switch, and Windows Wi-Fi Hotspot sharing.',
                fa: 'پشتیبانی کامل از OpenVPN 2.7: ایمپورت فایل .ovpn و لینک openvpn:// با گواهی‌های داخلی، فیلتر امنیتی دستورات خطرناک، مدیریت زنده سرعت و احراز هویت با Management v3 و سازگاری کامل با Kill Switch و هات‌اسپات.'
            },
            {
                tag: 'new',
                en: 'Full Linux Edition for Debian/Ubuntu (.deb) and RedHat/RHEL/Rocky/Alma/Fedora (.rpm) on both amd64/x86_64 and arm64/aarch64.',
                fa: 'انتشار نسخه کامل لینوکس با پکیج‌های رسمی دبیان/اوبونتو (.deb) و ردهت/راکی/فدورا (.rpm) برای هر دو معماری amd64 و arm64.'
            },
            {
                tag: 'new',
                en: 'Headless Linux package (secure-vpn-cli): zero GUI dependencies, systemd background daemon (secure-vpnd), scriptable CLI, and interactive terminal UI (ratatui TUI) with full feature parity.',
                fa: 'پکیج اختصاصی سرورهای بدون گرافیک (secure-vpn-cli): بدون هیچ وابستگی گرافیکی، همراه با سرویس systemd، رابط خط فرمان کامل و داشبورد تعاملی ترمینال (TUI).'
            },
            {
                tag: 'new',
                en: 'Linux Desktop GUI (secure-vpn-desktop) & automatic SHA-256 verified .deb/.rpm self-updates right from the app, CLI, and TUI.',
                fa: 'نسخه دسکتاپ لینوکس (secure-vpn-desktop) به همراه قابلیت آپدیت خودکار .deb/.rpm با تایید SHA-256 مستقیماً از داخل برنامه، CLI و TUI.'
            }
        ]
    },
    {
        version: '2.0.64',
        date: '2026-12-29',
        titleEn: 'Self-Healing WebView2 Crash Recovery & White-Screen Fix (RTSS / Overlays)',
        titleFa: 'رفع کامل باگ صفحه سفید و بازیابی خودکار WebView2 (تداخل RTSS و Overlayها)',
        items: [
            {
                tag: 'fixed',
                en: 'Fixed white screen after installation caused by third-party GPU overlay hooks (such as RivaTuner Statistics Server / MSI Afterburner RTSSHooks64.dll) crashing msedgewebview2.exe.',
                fa: 'رفع کامل باگ سفید شدن صفحه پس از نصب که در اثر کرش کردن msedgewebview2.exe توسط هک‌های Overlay (مانند RTSS / MSI Afterburner) رخ می‌داد.'
            },
            {
                tag: 'new',
                en: 'Added native WebView2 ProcessFailed self-healing recovery: if the browser or renderer subprocess ever crashes, Secure VPN automatically recreates the UI window without dropping your active VPN tunnel or Hotspot.',
                fa: 'افزودن سیستم بازیابی خودکار WebView2 (ProcessFailed): در صورت کرش ناگهانی مرورگر داخلی، پنجره برنامه خودکار بازسازی می‌شود بدون آنکه اتصال VPN یا هات‌اسپات قطع شود.'
            },
            {
                tag: 'improved',
                en: 'Setup now cleanly tears down its own WebView2 before launching Secure VPN, added a native dark #0B0F1A window background, React ErrorBoundary fallback, and a "Reload Window" action in the system tray menu.',
                fa: 'بستن کامل WebView2 نصاب پیش از اجرای برنامه، تنظیم پس‌زمینه بومی تیره برای پنجره، افزودن ErrorBoundary و اضافه شدن گزینه «Reload Window» در منوی سینی ساعت.'
            }
        ]
    },
    {
        version: '2.0.63',
        date: '2026-12-29',
        titleEn: 'Custom Frameless Installer, Silent In-App Updates, Tray-Only Minimize & Changelog',
        titleFa: 'نصاب اختصاصی مدرن و بدون کادر، آپدیت خودکار داخل برنامه، مینیمایز به سینی ساعت و بخش تغییرات',
        items: [
            {
                tag: 'new',
                en: 'Replaced the default Windows wizard with a custom frameless, rounded-corner dark installer featuring instant existing-install detection, Update vs. Clean Install cards, folder browser, and live progress.',
                fa: 'جایگزینی پنجره پیش‌فرض ویندوز با نصاب اختصاصی مدرن و بدون کادر با گوشه‌های گرد، تشخیص خودکار نسخه فعلی، انتخاب بین آپدیت یا نصب تمیز و نمایشگر زنده پیشرفت.'
            },
            {
                tag: 'new',
                en: 'Silent in-app automatic updates: clicking Update downloads, verifies SHA-256, updates automatically in the background without popping up the installer wizard, and relaunches the new version.',
                fa: 'آپدیت خودکار داخل برنامه بدون باز شدن پنجره اینستالر: پس از دانلود و تایید SHA-256، برنامه در پس‌زمینه آپدیت شده و نسخه جدید خودکار باز می‌شود.'
            },
            {
                tag: 'new',
                en: 'Added "Minimize in System Tray only" option in Settings → General to hide Secure VPN from the Windows taskbar when minimized while keeping VPN & Hotspot running in the tray.',
                fa: 'افزودن گزینه «Minimize in System Tray only» در تنظیمات عمومی برای مخفی کردن کامل برنامه از نوار وظیفه ویندوز هنگام مینیمایز و اجرا فقط در سینی ساعت.'
            },
            {
                tag: 'new',
                en: 'Added this in-app Changelog tab in the left sidebar to track every release version by version.',
                fa: 'اضافه شدن تب اختصاصی تغییرات نسخه (Changelog) در نوار سمت چپ برای مشاهده دقیق تغییرات هر نسخه داخل خود برنامه.'
            },
            {
                tag: 'cores',
                en: 'Updated bundled sing-box-lx to 1.14.11-lx.62, kept Xray-core 26.12.22, and refreshed all 18 Iran GEO .srs rule-sets to 202612271128.',
                fa: 'به‌روزرسانی هسته sing-box به 1.14.11-lx.62، هسته Xray 26.12.22 و بروزرسانی تمام ۱۸ فایل قوانین GEO ایران به نسخه 202612271128.'
            }
        ]
    },
    {
        version: '2.0.62',
        date: '2026-12-27',
        titleEn: 'Universal Wi-Fi VPN Hotspot (LAN & Wi-Fi Repeater) + Default Iran Bypass',
        titleFa: 'هات‌اسپات وای‌فای VPN عمومی (LAN و Wi-Fi Repeater) + بایپس پیش‌فرض ایران',
        items: [
            {
                tag: 'new',
                en: 'Dedicated Hotspot tab in the left sidebar: share your active VPN tunnel directly over Windows Wi-Fi for Smart TVs (LG webOS / Samsung), phones, and consoles — no proxy config required.',
                fa: 'تب اختصاصی هات‌اسپات در نوار سمت چپ برای اشتراک مستقیم اینترنت بدون فیلتر VPN روی وای‌فای برای تلویزیون‌های هوشمند (LG / Samsung)، گوشی و کنسول بدون نیاز به تنظیم پروکسی.'
            },
            {
                tag: 'new',
                en: 'Supports both LAN → Wi-Fi Hotspot and Wi-Fi → Wi-Fi VPN Repeater (no Ethernet cable needed) with anti-loopback protection, offline Wi-Fi QR code, and live connected devices list.',
                fa: 'پشتیبانی همزمان از حالت LAN به Wi-Fi و حالت Wi-Fi Repeater (بدون کابل شبکه) همراه با محافظ ضدلوپ، QR Code آفلاین و لیست زنده دستگاه‌های متصل.'
            },
            {
                tag: 'improved',
                en: 'Zero-leak automatic hotspot shutoff before VPN disconnect, Smart Failover, app close, app/core updates, and zero Windows 11 Location permission prompts.',
                fa: 'خاموش شدن خودکار و بدون نشت هات‌اسپات هنگام قطع VPN، بستن برنامه، آپدیت و Failover بدون هیچ درخواست دسترسی لوکیشن در ویندوز ۱۱.'
            },
            {
                tag: 'improved',
                en: 'Bypass Iranian Websites & Local LAN is now enabled by default on fresh installs, and TUN Stack Mode (System / Mixed / gVisor) applies directly to sing-box.',
                fa: 'فعال شدن پیش‌فرض بایپس سایت‌های ایرانی و شبکه محلی در نصب‌های جدید و اعمال مستقیم تنظیم TUN Stack Mode روی sing-box.'
            }
        ]
    },
    {
        version: '2.0.61',
        date: '2026-12-26',
        titleEn: 'Reliable Elevated Start with Windows & Post-Logon Auto-Connect',
        titleFa: 'اجرای مطمئن هنگام ورود به ویندوز و اتصال خودکار پس از لاگین',
        items: [
            {
                tag: 'fixed',
                en: 'Migrated Start with Windows to an elevated Windows Task Scheduler logon task so UAC no longer silently blocks auto-launch after sign-out/sign-in or reboot.',
                fa: 'انتقال قابلیت Start with Windows به Windows Task Scheduler با سطح دسترسی ادمین تا UAC پس از ریستارت یا ساین‌اوت مانع اجرای خودکار برنامه نشود.'
            },
            {
                tag: 'improved',
                en: 'Added resilient post-logon Auto-Connect retries while Windows finishes bringing up Wi-Fi/DHCP.',
                fa: 'افزودن تلاش مجدد هوشمند برای Auto-Connect هنگام بوت ویندوز تا آماده شدن کامل شبکه.'
            }
        ]
    },
    {
        version: '2.0.60',
        date: '2026-12-26',
        titleEn: 'Sticky Smart Auto-Failover Watchdog & Fresh GEO Rules',
        titleFa: 'بازطراحی Smart Auto-Failover هوشمند و قوانین GEO جدید',
        items: [
            {
                tag: 'fixed',
                en: 'Redesigned Smart Auto-Failover to stay strictly on your chosen server while healthy and switch only after ~10s of real timeouts, with a visible banner and one-click Switch Back button.',
                fa: 'بازطراحی کامل Smart Auto-Failover: روی سرور انتخابی شما ثابت می‌ماند و فقط پس از ~۱۰ ثانیه تایم‌اوت واقعی به سرور سالم سوییچ می‌کند همراه با بنر اطلاع‌رسانی و دکمه بازگشت.'
            },
            {
                tag: 'cores',
                en: 'Updated bundled sing-box-lx to 1.14.11-lx.61, Xray-core to 26.12.22, and all 18 Iran GEO .srs rule-sets to 202612261118.',
                fa: 'به‌روزرسانی هسته sing-box به 1.14.11-lx.61، هسته Xray به 26.12.22 و تمام ۱۸ فایل قوانین GEO ایران به نسخه 202612261118.'
            }
        ]
    },
    {
        version: '2.0.58',
        date: '2026-12-25',
        titleEn: 'Windows Job Object Process Isolation & Installer Reliability',
        titleFa: 'مدیریت پروسه‌ها با Windows Job Object و بهبود پایداری نصب/آپدیت',
        items: [
            {
                tag: 'fixed',
                en: 'Eliminated cache-file lock timeouts and orphaned sing-box/xray processes via Windows Job Objects and writable %LOCALAPPDATA% cache storage.',
                fa: 'رفع خطای قفل شدن cache-file و پروسه‌های جامانده sing-box/xray با Windows Job Object و انتقال فایل کش به LOCALAPPDATA.'
            },
            {
                tag: 'fixed',
                en: 'Hardened NSIS installer upgrades to cleanly stop bundled core binaries before overwriting files.',
                fa: 'بستن خودکار هسته‌های در حال اجرا در نصاب NSIS برای جلوگیری از خطای بازنویسی فایل هنگام آپدیت.'
            }
        ]
    },
    {
        version: '2.0.56',
        date: '2026-12-24',
        titleEn: 'Full Multi-Protocol Suite, Kill Switch, Allow LAN & Split Tunneling',
        titleFa: 'مجموعه کامل پروتکل‌ها، Kill Switch، اشتراک LAN و Split Tunneling',
        items: [
            {
                tag: 'new',
                en: 'Added TUIC v5, AnyTLS, WireGuard/WARP, Native Windows IKEv2, Multi-Hop Relay Chaining, TLS Fragment Anti-DPI, Dynamic WFP Kill Switch, Allow LAN Proxy, Per-App Split Tunneling, and encrypted .svpn backups.',
                fa: 'افزودن پروتکل‌های TUIC v5، AnyTLS، WireGuard/WARP، IKEv2 بومی ویندوز، زنجیره‌سازی Multi-Hop، ضد فیلترینگ TLS Fragment، Kill Switch هسته ویندوز، Allow LAN، Split Tunneling برنامه‌محور و بکاپ رمزنگاری‌شده .svpn.'
            }
        ]
    }
]
