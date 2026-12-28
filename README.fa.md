<div align="center">

[English](README.md) · [فارسی](README.fa.md) · [中文](README.zh.md) · [Русский](README.ru.md)

<img src="docs/brand/vesper.svg" width="120" alt="Vesper VPS logo" />

# Vesper VPS Desktop

**مدیر بومی SSH و VPS برای ویندوز، لینوکس و macOS — ناوگان سرور، ترمینال، SFTP، تونل و گاوصندوق رمزنگاری‌شدهٔ اطلاعات ورود، بدون حساب کاربری و بدون ابر.**
- داشبورد شاخص‌های لینوکس که هنگام باز شدن بارگذاری می‌شود و مسیر SFTP به‌صورت breadcrumb قابل کلیک
- اعتبارنامهٔ کلید خصوصی با چسباندن یا انتخاب فایل کلید؛ رمز ورود خزانه در تنظیمات قابل غیرفعال‌کردن است (پیش‌فرض فعال)

[![Latest release](https://img.shields.io/github/v/release/frank-vpl/Vesper-Desktop?style=for-the-badge&label=Latest%20release&color=101719)](https://github.com/frank-vpl/Vesper-Desktop/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/frank-vpl/Vesper-Desktop/total?style=for-the-badge&label=Downloads&color=73E2BE)](https://github.com/frank-vpl/Vesper-Desktop/releases)
[![Platforms](https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-Universal-101719?style=for-the-badge)](https://github.com/frank-vpl/Vesper-Desktop/releases/latest)
[![License](https://img.shields.io/badge/License-GPL--3.0-blue?style=for-the-badge)](LICENSE)

[![Stars](https://img.shields.io/github/stars/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/stargazers)
[![Forks](https://img.shields.io/github/forks/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/forks)
[![Issues](https://img.shields.io/github/issues/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/issues)
[![Last commit](https://img.shields.io/github/last-commit/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/commits)

[دانلود](https://github.com/frank-vpl/Vesper-Desktop/releases/latest) · [شروع کار](docs/Getting-Started.md) · [مستندات](docs/README.md) · [تغییرات](CHANGELOG.md) · [گفتگوها](https://github.com/frank-vpl/Vesper-Desktop/discussions)

</div>

---

## ویژگی‌های برجسته

- **ناوگان سرور در اولویت** — جستجو، علاقه‌مندی، گروه، یادداشت، نشان سیستم‌عامل و تشخیص سریع نشانی SSH
- **نشست‌های واقعی SSH** — چند نشست هم‌زمان، ورود با رمز یا کلید خصوصی و بررسی سخت‌گیرانهٔ کلید میزبان با تأیید اثر انگشت در اولین اتصال
- **ترمینال و SFTP** — ترمینال xterm.js با جستجو و اسنیپت، و مرور، آپلود، دانلود، تغییر نام، کپی، انتقال و حذف فایل با SFTP
- **گاوصندوق رمزنگاری‌شده** — اطلاعات ورود محافظت‌شده با گذرواژه، ساخت کلید RSA و پشتیبان رمزنگاری‌شدهٔ سازگار با Vesper VPS اندروید
- نمایش Toast برای تأیید کپی اسنیپت، کلید عمومی و متن انتخاب‌شدهٔ ترمینال
- **بدون حساب، تبلیغ، آمارگیری و ابر** — سرورها و رازهای شما روی رایانهٔ خودتان می‌مانند
- **8 زبان** — انگلیسی، فارسی و عربی راست‌به‌چپ، چینی ساده‌شده، روسی، ترکی، آلمانی و فرانسوی
- **43 تم ترمینال** — پالت‌های روشن و تیره، تنظیم زندهٔ ظاهر و پنهان‌کردن IP در فهرست سرورها

## اسکرین‌شات‌ها

|  |  |
| --- | --- |
| ![ناوگان سرورها در تم تیره](docs/screenshots/fleet-dark.jpg) | ![ترمینال SSH در تم تیره](docs/screenshots/terminal-dark.jpg) |
| **ناوگان — تیره** | **ترمینال — تیره** |
| ![مدیر فایل SFTP](docs/screenshots/sftp.jpg) | ![داشبورد Metrics لینوکس](docs/screenshots/metrics.jpg) |
| **مدیر فایل SFTP** | **داشبورد Metrics** |
| ![ناوگان سرورها در تم روشن](docs/screenshots/fleet-light.jpg) | ![ترمینال تمام‌صفحه در تم روشن](docs/screenshots/terminal-light.jpg) |
| **ناوگان — روشن** | **ترمینال — روشن** |

## قابلیت‌ها

### ناوگان و اتصال

- ساخت، ویرایش و حذف سرور با جستجو، علاقه‌مندی، گروه‌بندی، مرتب‌سازی و یادداشت
- اتصال سریع با چسباندن فرمان یا نشانی SSH
- چند نشست SSH با رمز عبور یا کلید SSH
- تأیید اثر انگشت SHA-256 در اولین اتصال و بررسی سخت‌گیرانه پس از آن؛ کلید تغییرکرده مسدود می‌شود و هرگز بی‌صدا جایگزین نمی‌شود
- مدیریت میزبان‌های شناخته‌شده و تاریخچهٔ فعالیت محدود بدون ثبت فرمان‌ها

### ترمینال، فایل و تونل

- نشست‌های کامل ترمینال با جستجو در خروجی، تکمیل فرمان از تاریخچه با امکان خاموش‌کردن، اسنیپت و 43 تم
- مرور و جستجوی SFTP، ساخت پوشه، آپلود و دانلود چندفایله با پیشرفت و لغو
- تغییر نام، کپی، انتقال و حذف فایل و پوشهٔ راه دور با تأیید برای کارهای مخرب
- Metrics لینوکس هنگام نیاز برای توزیع، کرنل، معماری، آپتایم، CPU، بار، حافظه، swap، دیسک و شبکه
- فوروارد محلی TCP از راه SSH هنگام اتصال، با امکان افزودن و حذف

### گاوصندوق، پشتیبان و حریم خصوصی

- گاوصندوق محلی با گذرواژهٔ دست‌کم 12 نویسه؛ رمزها و کلیدهای خصوصی در حالت ذخیره رمزنگاری‌شده می‌مانند
- ساخت کلید RSA با کلید عمومی قابل کپی و پشتیبانی از اطلاعات ورود رمز و کلید خصوصی
- خروجی و بازیابی پشتیبان رمزنگاری‌شده با گذرواژه، از جمله ورود پشتیبان Vesper اندروید
- پنهان‌کردن IP در فهرست سرورها، محافظت اختیاری از محتوای صفحه و قفل گاوصندوق
- بدون حساب کاربری، تبلیغ، آمارگیری و وابستگی ابری

### تجربهٔ کاربری

- ناوگان، نشست‌ها، ابزارها و تنظیمات دسکتاپ در یک فضای کاری متمرکز
- پشتیبانی رابط راست‌به‌چپ فارسی و عربی؛ نشانی و خروجی ترمینال چپ‌به‌راست می‌مانند
- ساخت‌های Windows x64، Linux x86_64 و macOS Universal برای Apple Silicon و Intel
- همراه [Vesper VPS اندروید](https://github.com/frank-vpl/Vesper-VPS) با هویت، تم‌ها و قالب پشتیبان یکسان

## دانلود

آخرین ساخت را از [GitHub Releases](https://github.com/frank-vpl/Vesper-Desktop/releases/latest) بگیرید. ساخت ویندوز بدون امضای تجاری و ساخت macOS با امضای ad-hoc است، پس سیستم‌عامل ممکن است در اولین اجرا تأیید بخواهد.

| Build |  |
| --- | --- |
| **Windows x64 Setup** | نصب‌کننده با میانبر اختیاری دسکتاپ برای ویندوز 64 بیتی |
| **Windows x64 Portable** | ZIP قابل حمل برای ویندوز 64 بیتی |
| **Linux x86_64 AppImage** | AppImage قابل حمل برای لینوکس 64 بیتی |
| **Linux x86_64 .deb** | بستهٔ Debian و Ubuntu |
| **Linux x86_64 .rpm** | بستهٔ Fedora و RHEL و openSUSE |
| **Linux x86_64 .tar.gz** | آرشیو قابل حمل؛ کتابخانه‌های GTK و WebKitGTK لازم‌اند |
| **macOS Universal .dmg** | ایمیج دیسک شامل Apple Silicon و Intel |
| **macOS Universal .zip** | ZIP شامل برنامهٔ Universal |

> پیش از نصب، دانلود را با `SHA256SUMS.txt` منتشرشده همراه هر ریلیز بررسی کنید.

## شروع کار

1. **دانلود** ساخت مناسب پلتفرم خود از [آخرین ریلیز](https://github.com/frank-vpl/Vesper-Desktop/releases/latest).
2. **ساخت گاوصندوق** با گذرواژهٔ محلی دست‌کم 12 نویسه و نگه‌داری امن آن؛ گذرواژه قابل بازیابی نیست.
3. **افزودن اطلاعات ورود و سرور** و بررسی مستقل اثر انگشت SHA-256 میزبان در اولین اتصال پیش از پذیرفتن آن.

## وضعیت پروژه

Vesper VPS Desktop در توسعهٔ عمومی فعال است. ابتدا با سرورهای غیرحیاتی آزمایش کنید و مشکل را همراه سیستم‌عامل، نسخه و معماری گزارش دهید. سازگاری کامل ترمینال به پوسته و برنامهٔ راه دور بستگی دارد و رفتار برنامه‌های پیشرفتهٔ TUI باید در گردش کار خودتان بررسی شود.

## ساخت از سورس

نیازمندی: Rust پایدار. لینوکس به بسته‌های توسعهٔ GTK 3، WebKitGTK 4.1، OpenSSL، libxdo، Ayatana AppIndicator و D-Bus نیاز دارد. ویندوز از MSVC و WebView2 و برای نصب‌کننده از NSIS استفاده می‌کند. بسته‌بندی macOS با ابزار خط فرمان Xcode برنامهٔ Universal می‌سازد.

```bash
cargo test --locked
cargo build --release --locked
```

## فناوری‌ها

- **رابط کاربری** — Rust · Dioxus Desktop · xterm.js
- **SSH** — libssh2 با ssh2 · SFTP · فوروارد محلی پورت
- **ذخیره‌سازی** — گاوصندوق محلی رمزنگاری‌شده · کلید مشتق از گذرواژه · پشتیبان سازگار با اندروید
- **ساخت** — Cargo · GitHub Actions · NSIS · بسته‌بندی Universal macOS

## توسعه‌دهنده

**Hossein Pira** — Telegram [@h3dev](https://t.me/h3dev) · GitHub [@frank-vpl](https://github.com/frank-vpl) · h3dev.pira@gmail.com

## مجوز

Vesper VPS Desktop نرم‌افزار آزاد با مجوز [GNU General Public License v3.0](LICENSE) است. مؤلفه‌های شخص ثالث و مجوزهایشان در [licenses/README.md](licenses/README.md) آمده‌اند.
