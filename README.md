<p align="center">
  <img src="docs/assets/app_icon.png" width="96" height="96" alt="Pro Image Converter">
</p>

<h1 align="center">Pro Image Converter</h1>

<p align="center">
  <b>Native Rust batch image converter for Windows — instant launch, frameless modern UI, and GitHub auto-updates.</b><br>
  مبدل حرفه‌ای و دسته‌ای تصاویر برای ویندوز (بازنویسی‌شده با Rust)
</p>

<p align="center">
  <a href="https://github.com/mr-shady/ProImageConverter/releases/latest/download/ProImageConverter-Setup.exe"><img alt="Download Installer" src="https://img.shields.io/badge/Installer-Setup.exe-2F6FED?style=for-the-badge&logo=windows&logoColor=white"></a>
  <a href="https://github.com/mr-shady/ProImageConverter/releases/latest/download/ProImageConverter.exe"><img alt="Download Portable" src="https://img.shields.io/badge/Portable-Windows%20x64-1F2937?style=for-the-badge&logo=windows&logoColor=white"></a>
  <a href="https://mr-shady.github.io/ProImageConverter/"><img alt="Website" src="https://img.shields.io/badge/Website-mr--shady.github.io-10141C?style=for-the-badge"></a>
</p>

<p align="center">
  <img alt="Version" src="https://img.shields.io/badge/version-2.1.0-2F6FED">
  <img alt="Platform" src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-5B6577">
  <img alt="Rust" src="https://img.shields.io/badge/built%20with-Rust-B7410E">
  <img alt="License" src="https://img.shields.io/badge/license-MIT-5B6577">
</p>

<p align="center">
  <img src="docs/assets/shots/dark.png" alt="Pro Image Converter 2.0 dark workspace" width="900">
</p>

> **Try it in your browser:** the [GitHub Pages site](https://mr-shady.github.io/ProImageConverter/#playground) includes a quick offline browser converter (WEBP / JPG / PNG).

## ✨ What's new in 2.1.0

- **Google `libwebp` encoder (`method=2`)** — replaces pure-Rust DC-only VP8 encoding with official `libwebp` (preserving `VP8X`/`ICCP`/`EXIF`/`XMP` chunks and lossless Q100 mode), fixing inflated JPG → WebP sizes (e.g. Q90 dropped from `+18.5%` to `-41.4%` on sample photos) while keeping encoding fast.
- **Unlimited Explorer right-click selections** — migrated from static registry commands (capped at 100 files by Windows) to an out-of-process COM `LocalServer32` + `IDropTarget` handler.
- **`.heic` & mixed-selection context menu fix** — switched to `HKCU\Software\Classes\*\shell` with `AppliesTo` (`System.Kind:=picture` plus `.heic`/`.heif`/`.hif`/`.avif`/`.webp` and RAW/vector types), so selecting `.heic` alone or mixed with `.jpg` always shows **Convert with Pro Image Converter**, while non-images stay hidden and are filtered out safely.
- **Continuous scrollable gallery (no pagination)** — shows all images in one smooth scrollable grid using `content-visibility: auto` and lazy image decoding; toggling checkboxes or Select All/None/Invert never reloads loaded thumbnails.
- **Much faster thumbnail loading & fixed vertical lightbox** — serves WebView2-native formats directly without re-encoding, uses WIC embedded thumbnails / scalers for `.heic`/RAW (~14× faster), expands thumbnail cache to 600 entries, and constrains vertical images cleanly inside the preview modal.

## What was in 2.0.0 (Rust rewrite)

- **Native Rust engine & instant launch** — zero Python runtime overhead; parallel multi-threaded batch conversion powered by `rayon` and SIMD-accelerated `fast_image_resize`, with embedded `Vazirmatn` fonts and UI assets. **~14 MB** release binary (down from ~42 MB).
- **Custom frameless titlebar (always LTR)** — bespoke window chrome with integrated Minimize, Maximize/Restore, and Close controls, native Windows 11 rounded corners and drop shadow, and edge/corner resizing. Brand stays left and window controls stay right in both English and Persian.
- **Compact default window** — opens centered at `860×560` on first launch and remembers your resized window dimensions and position automatically.
- **Slide-over Settings panel** — click the Settings gear icon (or press `Ctrl+,`) to open **Output**, **Process**, **Size**, **App**, and **About** tabs. Language (`English` / `فارسی`), Theme (`Dark` / `Light` / `System`), Worker Threads, Explorer integration, Capabilities, and Shortcuts are all neatly tucked inside Settings.
- **Live folder watching** — automatically detects added, removed, or modified images in the active input folder without needing manual refreshes.
- **Rich output filename patterns** — click **Help** next to the rename field to browse clickable tokens with live preview: `{name}`, `{N}`, `{NN}`, `{NNN}`, `{NNNN}`, `{Y}`, `{M}`, `{D}`, `{date}`, `{time}`, `{W}`, `{H}`, `{ext}`, `{fmt}`, `{folder}`, and `*` → `_`.
- **About & GitHub Releases updater** — checks `mr-shady/ProImageConverter` releases automatically or on demand, downloads the new portable `ProImageConverter.exe` with live progress, verifies its PE header, swaps it in place, and relaunches. Includes quick links to the author's website, GitHub Page, repository, and Telegram.
- **Portable & Installer builds** — choose either the portable single-file `ProImageConverter.exe` or the Inno Setup installer (`ProImageConverter-Setup.exe`, installing into `C:\Program Files\Pro Image Converter` with optional desktop shortcut and Explorer right-click integration).
- **Replace original & Explorer right-click Quick Convert** — optionally replace source files in place (deleting the original only after atomic write succeeds, e.g. `image.jpg` → `image.webp`). Toggle **Explorer right-click menu** in **App** settings to select one or multiple images, right-click → **Convert with Pro Image Converter**, and run a compact Quick Convert popup using your saved defaults — showing progress, elapsed time, and space savings, then closing on click or `Esc`.
- **Pro gallery & workflow** — live search/filter, sort by Name/Size/Date, Invert selection, checkerboard transparency preview, lightbox preview with keyboard navigation (`←`/`→`), collapsible filtered activity log, space-saved badge, taskbar progress bar, and drag-and-drop for both files and folders.

## 🖼 Screenshots

| Workspace (Dark) | Output Settings (Light) |
| :---: | :---: |
| ![Workspace dark theme](docs/assets/shots/dark.png) | ![Output settings light theme](docs/assets/shots/light.png) |
| **Process Tab (Replace Original & EXIF)** | **Size Tab** |
| ![Process settings](docs/assets/shots/process.png) | ![Resize settings](docs/assets/shots/size.png) |
| **App Tab (Language, Threads & Context Menu)** | **About & Updates Tab** |
| ![App settings](docs/assets/shots/app.png) | ![About and GitHub updater](docs/assets/shots/about.png) |
| **Explorer Right-Click Quick Convert** | |
| ![Quick Convert popup](docs/assets/shots/quick.png) | |

## 🗂 Formats

| | Formats |
| --- | --- |
| **Output** | WEBP (static & animated), JPG, PNG, AVIF, TIFF (LZW, multi-page), BMP, GIF (static & animated), ICO (multi-size), PDF (multi-page) |
| **Input** | JPG, PNG, WEBP, AVIF, TIFF, BMP, GIF, ICO, TGA, PNM, QOI, HDR, DDS, EXR, Farbfeld, **SVG / SVGZ** (via `resvg`) |
| **Windows WIC input** | HEIC / HEIF / HIF and Camera RAW (DNG, CR2, CR3, NEF, ARW, RAF, ORF, RW2, …) when the corresponding Windows codec extensions are installed |

## ⌨️ Keyboard shortcuts

`Ctrl+Enter` start · `Esc` cancel / close overlay · `Ctrl+,` settings panel · `Ctrl+O` input folder · `Ctrl+Shift+O` output folder · `Ctrl+L` clear log · `←`/`→` navigate preview modal.

## ⚙️ Build from source

Requires **Rust (stable)** on Windows 10/11 (WebView2 runtime is built into modern Windows):

```bash
git clone https://github.com/mr-shady/ProImageConverter.git
cd ProImageConverter
cargo test
cargo build --release
```

Or run `build_exe.bat` (outputs `dist\ProImageConverter.exe`, `dist\ProImageConverter-Portable.zip` on gnullvm builds, and `dist\ProImageConverter-Setup.exe` when Inno Setup 6 is installed). Tagged pushes (`v*`) automatically run tests, build both the portable MSVC binary and Inno Setup installer, and publish them to GitHub Releases via [`.github/workflows/release.yml`](.github/workflows/release.yml).

## Settings compatibility

Settings remain stored at `%APPDATA%\ProImageConverter\settings.json`. Legacy v1.x values (including Persian theme/tab names) are migrated automatically.

---

## 🇮🇷 راهنمای فارسی

**Pro Image Converter 2.1** به‌طور کامل با **Rust** بازنویسی شده است تا روی سیستم‌های ضعیف هم خیلی سریع باز شود و تبدیل گروهی تصاویر را با چند هسته‌ی پردازشی انجام دهد.

- در نسخه `2.1.0`: انکودر رسمی `libwebp` گوگل (حجم واقعی و کوچک‌تر برای WebP با `method=2`)، پشتیبانی نامحدود از تعداد فایل‌ها در منوی کلیک‌راست (COM `IDropTarget`)، نمایش صحیح منوی کلیک‌راست روی فایل‌های `.heic` و انتخاب‌های ترکیبی، حذف صفحه‌بندی و اسکرول یکپارچه با بارگذاری سریع تامبنیل‌ها، و اصلاح بیرون‌زدن عکس‌های عمودی در پیش‌نمایش.

- نوار عنوان و کنترل‌های پنجره (بستن، بزرگ‌کردن و کوچک‌کردن) اختصاصی، هماهنگ با تم برنامه و حتی در حالت فارسی به‌صورت چپ‌به‌راست هستند.
- پنجره در اولین اجرا با ابعاد جمع‌وجور `860×560` باز می‌شود و آخرین اندازه و موقعیت دلخواه شما را به خاطر می‌سپارد.
- اضافه، حذف یا تغییر تصاویر در پوشه‌ی ورودی به‌طور خودکار تشخیص داده می‌شود و لیست بدون نیاز به رفرش دستی به‌روز می‌ماند.
- تمام تنظیمات (فرمت، کیفیت، اندازه، متادیتا، جایگزینی فایل اصلی، **زبان**، **تم**، تعداد رشته‌ها، **منوی کلیک‌راست ویندوز**، **بخش درباره** و **آپدیت از گیتهاب**) در پنل کشویی کناری از طریق آیکن چرخ‌دنده یا `Ctrl+,` باز می‌شوند.
- الگوی نام‌گذاری خروجی از متغیرهای متنوع مثل `{name}`, `{N}`, `{NN}`, `{NNN}`, `{NNNN}`, `{Y}`, `{M}`, `{D}`, `{date}`, `{time}`, `{W}`, `{H}`, `{ext}`, `{fmt}` و `{folder}` به همراه پیش‌نمایش زنده پشتیبانی می‌کند.
- جزئیات کامل فارسی در [README_FA.md](README_FA.md) آمده است.

## 📄 License

Released under the [MIT License](LICENSE).

<p align="center">Designed &amp; developed by <a href="https://reza-nemati.ir">Reza Nemati</a></p>
