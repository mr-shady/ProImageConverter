(() => {
  "use strict";

  const I18N = {
    en: {
      inputFolder: "Input",
      outputFolder: "Output",
      browse: "Browse",
      total: "Total",
      done: "Done",
      skipped: "Skipped",
      errors: "Errors",
      renameOutput: "Rename",
      help: "Help",
      filterPlaceholder: "Filter images…",
      sortName: "Name",
      sortSize: "Size",
      sortDate: "Date",
      all: "All",
      none: "None",
      invert: "Invert",
      emptyTitle: "Choose a folder or drop images here",
      emptySub: "Supports JPG, PNG, WEBP, AVIF, TIFF, BMP, GIF, ICO, SVG, and RAW/HEIC via Windows codecs",
      chooseInputFolder: "Choose input folder",
      processingLog: "Activity log",
      clear: "Clear",
      log: "Log",
      openOutput: "Open output",
      cancel: "Cancel",
      convert: "Convert",
      ready: "Ready",
      settingsTitle: "Settings",
      autosaved: "Autosaved",
      tabOutput: "Output",
      tabProcess: "Process",
      tabSize: "Size",
      tabApp: "App",
      tabAbout: "About",
      aboutTagline: "Fast, native Windows batch image converter — instant launch, zero freezing.",
      aboutStatSize: "Rust binary",
      aboutStatEngine: "Native engine",
      aboutStatLicense: "Open source",
      developerTitle: "Developer & links",
      developerCredit: "Developed by Reza Nemati · Free & open-source under MIT License.",
      linkWebsite: "Website",
      linkGhPage: "GitHub Page",
      linkGithub: "GitHub",
      linkTelegram: "Telegram",
      patternPreview: "Preview",
      tokenHint: "Click any variable to insert it into your filename pattern. Each * becomes an underscore. Duplicates receive -2, -3, etc.",
      tokDesc: {
        "{name}": "Original filename",
        "{N}": "Index (1, 2, 3)",
        "{NN}": "Padded index (01)",
        "{NNN}": "Padded index (001)",
        "{NNNN}": "Padded index (0001)",
        "{Y}": "Year (2026)",
        "{M}": "Month (01–12)",
        "{D}": "Day (01–31)",
        "{date}": "Date (YYYY-MM-DD)",
        "{time}": "Time (HH-MM-SS)",
        "{W}": "Output width (px)",
        "{H}": "Output height (px)",
        "{ext}": "Source extension",
        "{fmt}": "Output format",
        "{folder}": "Parent folder name",
        "*": "Becomes underscore _",
      },
      outputFormat: "Output format",
      qualityLabel: "Quality / compression",
      transparencyFill: "Transparency fill",
      folderStructure: "Folder structure",
      includeSubfolders: "Include subfolders",
      keepStructure: "Keep folder structure",
      keepStructureHint: "Mirror input folders in the output.",
      metadataTitle: "Metadata (EXIF)",
      keep: "Keep",
      stripAll: "Remove all",
      metadataHint: "Remove EXIF, XMP and color profiles after correcting orientation.",
      preserveTimestamps: "Preserve timestamps",
      conversionOptions: "Conversion options",
      keepAnimation: "Keep animation",
      keepAnimationHint: "For supported formats such as WebP and GIF.",
      overwriteExisting: "Overwrite existing files",
      overwriteHint: "Skip existing files when turned off.",
      replaceOriginal: "Replace original files",
      replaceOriginalHint: "Delete the source file after conversion succeeds. Cannot be undone.",
      replaceShort: "Replace",
      windowsIntegration: "Windows integration",
      contextMenuTitle: "Explorer right-click menu",
      contextMenuHint: "Right-click images → Convert using your saved settings.",
      contextMenuEnabled: "Right-click menu enabled",
      contextMenuDisabled: "Right-click menu removed",
      contextMenuError: "Failed to update right-click menu",
      resizeImages: "Resize images",
      resizeDesc: "Fit within bounds and keep the aspect ratio.",
      widthPresets: "Width presets",
      widthPx: "Width (px)",
      heightPx: "Height (px)",
      auto: "Auto",
      resizeHint: "Leave one field blank to calculate it automatically.",
      allowUpscale: "Allow upscaling",
      appearance: "Appearance",
      theme: "Theme",
      themeSystem: "System",
      themeLight: "Light",
      themeDark: "Dark",
      language: "Language",
      performance: "Performance",
      workerThreads: "Worker threads",
      workerThreadsHint: "Lower values keep older PCs responsive during large batches.",
      updatesTitle: "Updates (GitHub)",
      updateIdle: "Ready to check GitHub Releases.",
      checkUpdates: "Check for updates",
      checkingUpdates: "Checking GitHub…",
      installUpdate: "Install & restart",
      releasesPage: "GitHub",
      autoCheckUpdates: "Check automatically on start",
      shortcutsTitle: "Keyboard shortcuts",
      scConvert: "Start conversion",
      scCancel: "Cancel / close overlay",
      scSettings: "Toggle settings",
      scInput: "Input folder",
      scOutput: "Output folder",
      scClear: "Clear log",
      dropHere: "Drop images or a folder here",
      namingHelpTitle: "Output filename guide",
      exitTitle: "Exit application",
      exitConfirm: "Stop the current conversion and exit?",
      keepRunning: "Keep running",
      stopAndExit: "Stop & exit",
      droppedFiles: "Dropped files",
      selectedCount: (sel, total) => `${sel} / ${total} selected`,
      readyCount: (n) => (n ? `Ready to convert ${n} image${n === 1 ? "" : "s"}` : "No images selected"),
      qualityShort: (q) => `Q${q}`,
      originalSize: "Original",
      autoSize: "Auto size",
      keepMetaShort: "Keep EXIF",
      stripMetaShort: "Strip EXIF",
      lossyHint: "Lower values reduce size. Higher values preserve detail.",
      pngHint: "Lower values increase lossless PNG compression.",
      noQualityHint: "This format has no numeric quality setting.",
      bgHint: (fmt) => `Transparent areas in ${fmt} use this color.`,
      pathCopied: "Path copied",
      noInputTitle: "Choose an input folder",
      noInputMsg: "Use Browse or drop images into the window.",
      noOutputTitle: "Choose an output folder",
      noOutputMsg: "Select a destination for converted images.",
      noImagesTitle: "No images selected",
      noImagesMsg: "Select at least one image to convert.",
      invalidDimTitle: "Invalid dimensions",
      invalidDimMsg: "Enter positive whole numbers or leave fields blank.",
      missingDimTitle: "Missing dimensions",
      missingDimMsg: "Enter a width or height to resize images.",
      invalidPatternTitle: "Invalid filename pattern",
      converting: (i, t, name) => `Converting ${i}/${t}: ${name}`,
      stopping: "Stopping safely…",
      speedLeft: (spd, eta) => `${spd} files/s · ${eta} left`,
      speedOnly: (spd) => `${spd} files/s`,
      elapsed: (d) => `Elapsed ${d}`,
      canceledTitle: "Conversion canceled",
      canceledBody: (p, t) => `Processed ${p} of ${t} files.`,
      doneTitle: "Conversion complete",
      doneErrTitle: "Conversion finished with errors",
      doneSummary: (ok, sk, err, dur) => `${ok} done · ${sk} skipped · ${err} errors · ${dur}`,
      savedBadge: (pct, bytes) => `-${pct}% · ${bytes} saved`,
      biggerBadge: (pct, bytes) => `+${pct}% · ${bytes}`,
      upToDate: (v) => `You're on the latest version (v${v}).`,
      updateAvailable: (v) => `Version v${v} is available on GitHub.`,
      updateNoExe: (v) => `Version v${v} is available — download it from GitHub Releases.`,
      updateDownloading: (pct) => `Downloading update… ${pct}%`,
      updateInstalling: "Installing update and restarting…",
      include: "Include",
      exclude: "Exclude",
      animated: "Animated",
      frames: (n) => `${n} frames`,
      noMatches: "No images match your filter",
      fmtNotes: {
        JPG: "Widely compatible • No transparency",
        PNG: "Lossless • Full transparency",
        WEBP: "Best size/quality balance for the web",
        AVIF: "Next-gen compression • Very small files",
        TIFF: "Archival quality • LZW compression",
        BMP: "Uncompressed • Legacy compatibility",
        GIF: "Simple animation • 256 colors",
        ICO: "Multi-size Windows icons (16–256px)",
        PDF: "Printable image document (multi-page)",
      },
      patternErrors: {
        "Unknown placeholder. Click Help to see supported tokens.": "Unknown placeholder. Click Help to see supported tokens.",
        "The pattern contains an invalid filename character.": "The pattern contains an invalid filename character.",
        "Choose a valid, nonempty filename.": "Choose a valid, nonempty filename.",
      },
    },
    fa: {
      inputFolder: "ورودی",
      outputFolder: "خروجی",
      browse: "انتخاب",
      total: "کل",
      done: "موفق",
      skipped: "ردشده",
      errors: "خطا",
      renameOutput: "نام‌گذاری",
      help: "راهنما",
      filterPlaceholder: "فیلتر نام فایل…",
      sortName: "نام",
      sortSize: "حجم",
      sortDate: "تاریخ",
      all: "همه",
      none: "هیچ",
      invert: "معکوس",
      emptyTitle: "پوشه انتخاب کنید یا تصاویر را اینجا رها کنید",
      emptySub: "پشتیبانی از JPG، PNG، WEBP، AVIF، TIFF، BMP، GIF، ICO، SVG و RAW/HEIC از طریق کدک‌های ویندوز",
      chooseInputFolder: "انتخاب پوشه ورودی",
      processingLog: "گزارش پردازش",
      clear: "پاک کردن",
      log: "گزارش",
      openOutput: "باز کردن خروجی",
      cancel: "لغو",
      convert: "شروع تبدیل",
      ready: "آماده",
      settingsTitle: "تنظیمات",
      autosaved: "ذخیره خودکار",
      tabOutput: "خروجی",
      tabProcess: "پردازش",
      tabSize: "اندازه",
      tabApp: "برنامه",
      tabAbout: "درباره",
      aboutTagline: "مبدل سریع و بومی تصاویر برای ویندوز — اجرای فوری، بدون قفل‌شدن.",
      aboutStatSize: "فایل اجرایی Rust",
      aboutStatEngine: "موتور بومی",
      aboutStatLicense: "متن‌باز",
      developerTitle: "توسعه‌دهنده و لینک‌ها",
      developerCredit: "طراحی و توسعه توسط رضا نعمتی · رایگان و متن‌باز تحت مجوز MIT.",
      linkWebsite: "وب‌سایت",
      linkGhPage: "گیتهاب پیج",
      linkGithub: "گیتهاب",
      linkTelegram: "تلگرام",
      patternPreview: "پیش‌نمایش",
      tokenHint: "روی هر متغیر کلیک کنید تا به الگوی نام اضافه شود. هر ستاره (*) به زیرخط تبدیل می‌شود. نام‌های تکراری پسوند ‎-2، ‎-3 و… می‌گیرند.",
      tokDesc: {
        "{name}": "نام اصلی فایل",
        "{N}": "شماره (۱، ۲، ۳)",
        "{NN}": "شماره دورقمی (01)",
        "{NNN}": "شماره سه‌رقمی (001)",
        "{NNNN}": "شماره چهاررقمی (0001)",
        "{Y}": "سال میلادی (2026)",
        "{M}": "ماه (01–12)",
        "{D}": "روز (01–31)",
        "{date}": "تاریخ (YYYY-MM-DD)",
        "{time}": "ساعت (HH-MM-SS)",
        "{W}": "عرض خروجی (پیکسل)",
        "{H}": "ارتفاع خروجی (پیکسل)",
        "{ext}": "پسوند فایل ورودی",
        "{fmt}": "فرمت فایل خروجی",
        "{folder}": "نام پوشه والد",
        "*": "تبدیل به زیرخط _",
      },
      outputFormat: "فرمت خروجی",
      qualityLabel: "کیفیت / فشرده‌سازی",
      transparencyFill: "رنگ جایگزین شفافیت",
      folderStructure: "ساختار پوشه‌ها",
      includeSubfolders: "پردازش زیرپوشه‌ها",
      keepStructure: "حفظ ساختار پوشه‌ای",
      keepStructureHint: "پوشه‌های خروجی مانند ورودی ساخته می‌شوند.",
      metadataTitle: "متادیتا (EXIF)",
      keep: "حفظ",
      stripAll: "حذف کامل",
      metadataHint: "پس از اصلاح چرخش، EXIF/XMP و پروفایل رنگ پاک می‌شوند.",
      preserveTimestamps: "حفظ تاریخ فایل‌ها",
      conversionOptions: "رفتار تبدیل",
      keepAnimation: "حفظ انیمیشن",
      keepAnimationHint: "برای فرمت‌های سازگار مانند WEBP و GIF.",
      overwriteExisting: "بازنویسی فایل‌های موجود",
      overwriteHint: "اگر خاموش باشد، فایل‌های قبلی رد می‌شوند.",
      replaceOriginal: "جایگزینی فایل اصلی",
      replaceOriginalHint: "پس از تبدیل موفق، فایل اصلی حذف و فایل جدید جایگزین می‌شود. غیرقابل بازگشت.",
      replaceShort: "جایگزینی",
      windowsIntegration: "یکپارچه‌سازی با ویندوز",
      contextMenuTitle: "منوی کلیک‌راست ویندوز",
      contextMenuHint: "کلیک راست روی عکس‌ها ← Convert با تنظیمات ذخیره‌شده.",
      contextMenuEnabled: "منوی کلیک‌راست فعال شد",
      contextMenuDisabled: "منوی کلیک‌راست غیرفعال شد",
      contextMenuError: "خطا در به‌روزرسانی منوی کلیک‌راست",
      resizeImages: "تغییر اندازه تصاویر",
      resizeDesc: "ابعاد بزرگ‌تر متناسب با نسبت تصویر کوچک می‌شوند.",
      widthPresets: "عرض‌های آماده",
      widthPx: "عرض (پیکسل)",
      heightPx: "ارتفاع (پیکسل)",
      auto: "خودکار",
      resizeHint: "یک مقدار را خالی بگذارید تا بُعد دیگر خودکار محاسبه شود.",
      allowUpscale: "اجازه بزرگ‌کردن تصاویر کوچک",
      appearance: "ظاهر و زبان",
      theme: "تم",
      themeSystem: "سیستم",
      themeLight: "روشن",
      themeDark: "تیره",
      language: "زبان",
      performance: "عملکرد",
      workerThreads: "تعداد رشته‌های پردازشی",
      workerThreadsHint: "مقدار کمتر، سیستم‌های ضعیف‌تر را هنگام تبدیل روان نگه می‌دارد.",
      updatesTitle: "آپدیت از گیتهاب",
      updateIdle: "آماده بررسی آخرین نسخه در گیتهاب.",
      checkUpdates: "بررسی آپدیت",
      checkingUpdates: "در حال بررسی گیتهاب…",
      installUpdate: "نصب و راه‌اندازی مجدد",
      releasesPage: "گیتهاب",
      autoCheckUpdates: "بررسی خودکار هنگام اجرا",
      shortcutsTitle: "میان‌برهای صفحه‌کلید",
      scConvert: "شروع تبدیل",
      scCancel: "لغو / بستن پنل",
      scSettings: "باز و بستن تنظیمات",
      scInput: "پوشه ورودی",
      scOutput: "پوشه خروجی",
      scClear: "پاک کردن گزارش",
      dropHere: "تصاویر یا یک پوشه را اینجا رها کنید",
      namingHelpTitle: "راهنمای نام‌گذاری خروجی",
      exitTitle: "خروج از برنامه",
      exitConfirm: "تبدیل هنوز در حال انجام است. پردازش متوقف و برنامه بسته شود؟",
      keepRunning: "ادامه دهد",
      stopAndExit: "توقف و خروج",
      droppedFiles: "فایل‌های رهاشده",
      selectedCount: (sel, total) => `${sel} از ${total} انتخاب شده`,
      readyCount: (n) => (n ? `${n} تصویر آماده تبدیل است` : "تصویری انتخاب نشده"),
      qualityShort: (q) => `کیفیت ${q}`,
      originalSize: "اندازه اصلی",
      autoSize: "اندازه خودکار",
      keepMetaShort: "حفظ EXIF",
      stripMetaShort: "حذف EXIF",
      lossyHint: "مقدار کمتر = فایل سبک‌تر، مقدار بیشتر = کیفیت بالاتر.",
      pngHint: "برای PNG، عدد کمتر یعنی فشرده‌سازی بیشتر (بدون افت کیفیت).",
      noQualityHint: "این فرمت تنظیم کیفیت عددی ندارد.",
      bgHint: (fmt) => `شفافیت در ${fmt} با این رنگ پر می‌شود.`,
      pathCopied: "مسیر کپی شد",
      noInputTitle: "پوشه ورودی انتخاب نشده",
      noInputMsg: "با دکمه انتخاب یا رها کردن فایل‌ها، تصاویر را اضافه کنید.",
      noOutputTitle: "پوشه خروجی انتخاب نشده",
      noOutputMsg: "پوشه ذخیره فایل‌های خروجی را مشخص کنید.",
      noImagesTitle: "تصویری انتخاب نشده",
      noImagesMsg: "حداقل یک تصویر برای تبدیل انتخاب کنید.",
      invalidDimTitle: "اندازه نامعتبر",
      invalidDimMsg: "عرض و ارتفاع باید خالی یا عدد صحیح بزرگ‌تر از صفر باشند.",
      missingDimTitle: "اندازه وارد نشده",
      missingDimMsg: "برای تغییر اندازه، حداقل عرض یا ارتفاع را وارد کنید.",
      invalidPatternTitle: "الگوی نام نامعتبر است",
      converting: (i, t, name) => `در حال تبدیل ${i} از ${t}: ${name}`,
      stopping: "در حال توقف امن…",
      speedLeft: (spd, eta) => `${spd} فایل/ثانیه · ${eta} باقی‌مانده`,
      speedOnly: (spd) => `${spd} فایل/ثانیه`,
      elapsed: (d) => `زمان کل: ${d}`,
      canceledTitle: "عملیات لغو شد",
      canceledBody: (p, t) => `${p} از ${t} فایل پردازش شد.`,
      doneTitle: "تبدیل کامل شد",
      doneErrTitle: "تبدیل با خطا تمام شد",
      doneSummary: (ok, sk, err, dur) => `${ok} موفق · ${sk} ردشده · ${err} خطا · ${dur}`,
      savedBadge: (pct, bytes) => `${pct}%- · ${bytes} صرفه‌جویی`,
      biggerBadge: (pct, bytes) => `${pct}%+ · ${bytes}`,
      upToDate: (v) => `شما آخرین نسخه (v${v}) را دارید.`,
      updateAvailable: (v) => `نسخه جدید v${v} در گیتهاب موجود است.`,
      updateNoExe: (v) => `نسخه جدید v${v} موجود است — از صفحه گیتهاب دانلود کنید.`,
      updateDownloading: (pct) => `در حال دانلود آپدیت… ${pct}%`,
      updateInstalling: "در حال نصب و اجرای مجدد…",
      include: "انتخاب",
      exclude: "حذف از لیست",
      animated: "متحرک",
      frames: (n) => `${n} فریم`,
      noMatches: "تصویری با این فیلتر پیدا نشد",
      fmtNotes: {
        JPG: "سازگار با همه دستگاه‌ها • شفافیت ندارد",
        PNG: "بدون افت کیفیت • پشتیبانی کامل از شفافیت",
        WEBP: "تعادل عالی حجم و کیفیت برای وب",
        AVIF: "فشرده‌سازی نسل جدید • حجم بسیار کم",
        TIFF: "کیفیت آرشیوی • فشرده‌سازی LZW",
        BMP: "بدون فشرده‌سازی • سازگاری قدیمی",
        GIF: "انیمیشن ساده با ۲۵۶ رنگ",
        ICO: "آیکن ویندوز چندسایز (۱۶ تا ۲۵۶ پیکسل)",
        PDF: "سند تصویری قابل چاپ (چندصفحه‌ای)",
      },
      patternErrors: {
        "Unknown placeholder. Click Help to see supported tokens.": "متغیر ناشناخته است. برای دیدن لیست متغیرها روی راهنما بزنید.",
        "The pattern contains an invalid filename character.": "الگو نویسه‌ای دارد که در نام فایل مجاز نیست.",
        "Choose a valid, nonempty filename.": "یک نام معتبر و غیرخالی انتخاب کنید.",
      },
    },
  };

  const FORMATS = ["JPG", "PNG", "WEBP", "AVIF", "TIFF", "BMP", "GIF", "ICO", "PDF"];
  const LOSSY_FORMATS = new Set(["JPG", "WEBP", "AVIF"]);
  const NO_ALPHA_FORMATS = new Set(["JPG", "BMP", "PDF"]);
  const WINDOWS_RESERVED = new Set([
    "CON", "PRN", "AUX", "NUL",
    "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9",
    "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
  ]);

  const $ = (id) => document.getElementById(id);

  const state = {
    version: "2.0.0",
    settings: {
      input_folder: "",
      output_folder: "",
      output_format: "WEBP",
      quality: 90,
      include_subfolders: true,
      preserve_structure: true,
      overwrite: false,
      replace_original: false,
      preserve_metadata: true,
      strip_metadata: false,
      preserve_timestamps: true,
      preserve_animation: true,
      resize_enabled: false,
      allow_upscale: false,
      max_width: "1920",
      max_height: "",
      background_color: "#FFFFFF",
      theme: "dark",
      settings_tab: "output",
      language: "en",
      rename_enabled: false,
      name_pattern: "{name}_{N}",
      worker_threads: 0,
      check_updates_on_start: true,
      context_menu_enabled: false,
      sort_by: "name",
    },
    capabilities: {},
    files: [],
    filtered: [],
    selected: new Set(),
    droppedMode: false,
    filterText: "",
    page: 0,
    pageSize: 24,
    runActive: false,
    settingsOpen: false,
    logOpen: false,
    logFilter: "all",
    logs: [],
    logErrors: 0,
    previewIndex: -1,
    latestUpdate: null,
    updateBusy: false,
    saveTimer: null,
    scanTimer: null,
    lastStats: { total: 0, success: 0, skipped: 0, errors: 0 },
  };

  function post(cmd, payload = {}) {
    if (window.ipc && typeof window.ipc.postMessage === "function") {
      window.ipc.postMessage(JSON.stringify({ cmd, ...payload }));
    }
  }

  function t() {
    return I18N[state.settings.language === "fa" ? "fa" : "en"];
  }

  function formatBytes(bytes) {
    if (!bytes || bytes <= 0) return "0 B";
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1048576) return `${(bytes / 1024).toFixed(bytes < 10240 ? 1 : 0)} KB`;
    if (bytes < 1073741824) return `${(bytes / 1048576).toFixed(1)} MB`;
    return `${(bytes / 1073741824).toFixed(2)} GB`;
  }

  function formatDuration(sec) {
    const s = Math.max(0, Number(sec) || 0);
    if (s < 60) return `${s < 10 ? s.toFixed(1) : Math.round(s)}s`;
    if (s < 3600) return `${Math.floor(s / 60)}m ${Math.round(s % 60)}s`;
    return `${Math.floor(s / 3600)}h ${Math.floor((s % 3600) / 60)}m`;
  }

  function shortPath(p, limit = 54) {
    const s = String(p || "").trim();
    if (!s) return "—";
    if (s.length <= limit) return s;
    const head = s.slice(0, 14);
    const tail = s.slice(-(limit - 17));
    return `${head}…${tail}`;
  }

  const NAMING_TOKENS = [
    "{name}", "{N}", "{NN}", "{NNN}", "{NNNN}",
    "{Y}", "{M}", "{D}", "{date}", "{time}",
    "{W}", "{H}", "{ext}", "{fmt}", "{folder}", "*",
  ];

  function localTimestamp() {
    const d = new Date();
    return {
      year: d.getFullYear(),
      month: d.getMonth() + 1,
      day: d.getDate(),
      hour: d.getHours(),
      minute: d.getMinutes(),
      second: d.getSeconds(),
    };
  }

  function expandPatternSample(pattern, ts = localTimestamp()) {
    const pad = (n, len = 2) => String(n).padStart(len, "0");
    const fmtExt = (state.settings.output_format || "WEBP").toLowerCase();
    const map = {
      "{Y}": pad(ts.year, 4),
      "{M}": pad(ts.month),
      "{D}": pad(ts.day),
      "{date}": `${pad(ts.year, 4)}-${pad(ts.month)}-${pad(ts.day)}`,
      "{time}": `${pad(ts.hour)}-${pad(ts.minute)}-${pad(ts.second)}`,
      "{N}": "1",
      "{NN}": "01",
      "{NNN}": "001",
      "{NNNN}": "0001",
      "{name}": "photo",
      "{ext}": "png",
      "{fmt}": fmtExt,
      "{folder}": "Studio",
      "{W}": state.settings.resize_enabled && state.settings.max_width ? state.settings.max_width : "1920",
      "{H}": state.settings.resize_enabled && state.settings.max_height ? state.settings.max_height : "1080",
    };
    let literal = "";
    let out = "";
    let i = 0;
    while (i < pattern.length) {
      if (pattern[i] === "{") {
        let matched = null;
        for (const tok of Object.keys(map)) {
          if (pattern.startsWith(tok, i)) { matched = tok; break; }
        }
        if (!matched) return { error: "Unknown placeholder. Click Help to see supported tokens." };
        out += map[matched];
        i += matched.length;
        continue;
      }
      if (pattern[i] === "}") return { error: "Unknown placeholder. Click Help to see supported tokens." };
      literal += pattern[i];
      out += pattern[i] === "*" ? "_" : pattern[i];
      i++;
    }
    if (/[<>:"/\\|?\x00-\x1f]/.test(literal)) {
      return { error: "The pattern contains an invalid filename character." };
    }
    const stem = out.trim();
    const base = stem.split(".")[0].trim().toUpperCase();
    if (!stem || stem.endsWith(".") || WINDOWS_RESERVED.has(base)) {
      return { error: "Choose a valid, nonempty filename." };
    }
    return { name: `${stem}.${fmtExt}` };
  }

  function validatePattern(pattern) {
    return expandPatternSample(pattern).error || null;
  }

  function renderTokenGrid() {
    const grid = $("tokenGrid");
    if (!grid) return;
    const dict = t();
    grid.textContent = "";
    for (const tok of NAMING_TOKENS) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "token-item";
      const code = document.createElement("span");
      code.className = "token-code";
      code.textContent = tok;
      const desc = document.createElement("span");
      desc.className = "token-desc";
      desc.textContent = dict.tokDesc[tok] || "";
      btn.append(code, desc);
      btn.addEventListener("click", () => {
        const input = $("patternInput");
        if (!state.settings.rename_enabled) {
          state.settings.rename_enabled = true;
          $("renameToggle").checked = true;
          input.disabled = false;
        }
        const start = input.selectionStart ?? input.value.length;
        const end = input.selectionEnd ?? input.value.length;
        const cur = input.value;
        input.value = cur.slice(0, start) + tok + cur.slice(end);
        state.settings.name_pattern = input.value;
        scheduleSave();
        updatePatternPreview();
      });
      grid.appendChild(btn);
    }
    updatePatternPreview();
  }

  function updatePatternPreview() {
    const el = $("patternPreviewOut");
    if (!el) return;
    const res = expandPatternSample(state.settings.name_pattern || "");
    if (res.error) {
      el.textContent = t().patternErrors[res.error] || res.error;
      el.classList.add("is-error");
    } else {
      el.textContent = res.name;
      el.classList.remove("is-error");
    }
  }

  function resolveTheme(mode) {
    if (mode === "system") {
      return window.matchMedia("(prefers-color-scheme: light)").matches ? "light" : "dark";
    }
    return mode === "light" ? "light" : "dark";
  }

  function applyTheme() {
    const resolved = resolveTheme(state.settings.theme);
    document.documentElement.setAttribute("data-theme", resolved);
    setSegActive($("themeControl"), state.settings.theme);
  }

  function applyLanguage() {
    const dict = t();
    const isFa = state.settings.language === "fa";
    document.documentElement.lang = isFa ? "fa" : "en";
    document.documentElement.dir = isFa ? "rtl" : "ltr";

    document.querySelectorAll("[data-i18n]").forEach((el) => {
      const key = el.getAttribute("data-i18n");
      if (typeof dict[key] === "string") el.textContent = dict[key];
    });
    document.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
      const key = el.getAttribute("data-i18n-placeholder");
      if (typeof dict[key] === "string") el.setAttribute("placeholder", dict[key]);
    });
    renderTokenGrid();
    setSegActive($("langControl"), state.settings.language);
    updateFormatUI();
    updatePathsUI();
    updateSummary();
    updateSelectionUI();
    renderEmptyState();
    renderCapabilities();
  }

  function setSegActive(container, val) {
    if (!container) return;
    container.querySelectorAll("button").forEach((btn) => {
      const match = (btn.dataset.val ?? btn.dataset.tab ?? btn.dataset.filter) === val;
      btn.classList.toggle("is-active", match);
    });
  }

  function scheduleSave() {
    clearTimeout(state.saveTimer);
    state.saveTimer = setTimeout(() => {
      post("save_settings", { settings: state.settings });
    }, 300);
  }

  function scheduleScan() {
    if (state.runActive || state.droppedMode) return;
    clearTimeout(state.scanTimer);
    state.scanTimer = setTimeout(() => {
      post("scan", {
        inputFolder: state.settings.input_folder,
        outputFolder: state.settings.output_folder,
        includeSubfolders: state.settings.include_subfolders,
        droppedMode: false,
      });
    }, 120);
  }

  function toast(title, message = "", kind = "info", action = null, duration = 4500) {
    const stack = $("toastStack");
    const node = document.createElement("div");
    node.className = `toast ${kind}`;

    const badge = document.createElement("div");
    badge.className = "toast-badge";
    badge.textContent = kind === "success" ? "✓" : kind === "error" ? "!" : kind === "warning" ? "!" : "i";

    const content = document.createElement("div");
    content.className = "toast-content";
    const tEl = document.createElement("div");
    tEl.className = "toast-title";
    tEl.textContent = title;
    content.appendChild(tEl);
    if (message) {
      const mEl = document.createElement("div");
      mEl.className = "toast-msg";
      mEl.textContent = message;
      content.appendChild(mEl);
    }
    if (action) {
      const aBtn = document.createElement("button");
      aBtn.type = "button";
      aBtn.className = "btn btn-xs btn-outline toast-action";
      aBtn.textContent = action.label;
      aBtn.addEventListener("click", () => {
        action.onClick();
        node.remove();
      });
      content.appendChild(aBtn);
    }

    const closeBtn = document.createElement("button");
    closeBtn.type = "button";
    closeBtn.className = "toast-close";
    closeBtn.textContent = "✕";
    closeBtn.addEventListener("click", () => node.remove());

    node.append(badge, content, closeBtn);
    stack.appendChild(node);

    setTimeout(() => {
      if (node.isConnected) node.remove();
    }, duration);
  }

  function appendLog(kind, text) {
    state.logs.push({ kind, text });
    if (state.logs.length > 2500) {
      state.logs.splice(0, state.logs.length - 2000);
    }
    if (kind === "error") {
      state.logErrors += 1;
      const badge = $("logErrorBadge");
      badge.hidden = false;
      badge.textContent = String(state.logErrors);
    }
    if (state.logOpen && (state.logFilter === "all" || state.logFilter === kind)) {
      appendLogDom({ kind, text });
    }
  }

  function appendLogDom(entry) {
    const body = $("logBody");
    const nearBottom = body.scrollHeight - body.scrollTop - body.clientHeight < 40;
    const div = document.createElement("div");
    div.className = `log-line ${entry.kind}`;
    div.textContent = entry.text;
    body.appendChild(div);
    if (body.childElementCount > 1500) body.firstElementChild.remove();
    if (nearBottom) body.scrollTop = body.scrollHeight;
  }

  function rerenderLog() {
    const body = $("logBody");
    body.textContent = "";
    const filtered = state.logFilter === "all"
      ? state.logs
      : state.logs.filter((l) => l.kind === state.logFilter);
    const slice = filtered.slice(-1000);
    const frag = document.createDocumentFragment();
    for (const entry of slice) {
      const div = document.createElement("div");
      div.className = `log-line ${entry.kind}`;
      div.textContent = entry.text;
      frag.appendChild(div);
    }
    body.appendChild(frag);
    body.scrollTop = body.scrollHeight;
  }

  function updatePathsUI() {
    const dict = t();
    $("inputPathText").textContent = state.droppedMode
      ? dict.droppedFiles
      : shortPath(state.settings.input_folder);
    $("inputPathBtn").title = state.droppedMode ? dict.droppedFiles : state.settings.input_folder;
    $("outputPathText").textContent = shortPath(state.settings.output_folder);
    $("outputPathBtn").title = state.settings.output_folder;
  }

  function updateSummary() {
    const dict = t();
    const s = state.settings;
    const parts = [s.output_format];
    if (LOSSY_FORMATS.has(s.output_format) || s.output_format === "PNG") {
      parts.push(dict.qualityShort(s.quality));
    }
    if (s.resize_enabled) {
      const w = s.max_width.trim();
      const h = s.max_height.trim();
      if (w && h) parts.push(`${w}×${h}`);
      else if (w) parts.push(`${w}w`);
      else if (h) parts.push(`${h}h`);
      else parts.push(dict.autoSize);
    } else {
      parts.push(dict.originalSize);
    }
    parts.push(s.strip_metadata ? dict.stripMetaShort : dict.keepMetaShort);
    if (s.replace_original) parts.push(dict.replaceShort);
    $("summaryText").textContent = parts.join(" · ");
  }

  function updateFormatUI() {
    const dict = t();
    const fmt = state.settings.output_format;
    $("formatGrid").querySelectorAll(".fmt-btn").forEach((b) => {
      b.classList.toggle("is-active", b.dataset.fmt === fmt);
    });
    $("formatNote").textContent = dict.fmtNotes[fmt] || "";

    const slider = $("qualitySlider");
    const presets = $("qualityPresets");
    if (LOSSY_FORMATS.has(fmt)) {
      slider.disabled = false;
      presets.classList.remove("is-disabled");
      $("qualityHint").textContent = dict.lossyHint;
    } else if (fmt === "PNG") {
      slider.disabled = false;
      presets.classList.remove("is-disabled");
      $("qualityHint").textContent = dict.pngHint;
    } else {
      slider.disabled = true;
      presets.classList.add("is-disabled");
      $("qualityHint").textContent = dict.noQualityHint;
    }
    $("qualityValue").textContent = String(state.settings.quality);
    slider.value = String(state.settings.quality);
    presets.querySelectorAll(".chip").forEach((c) => {
      c.classList.toggle("is-active", Number(c.dataset.q) === Number(state.settings.quality));
    });

    const hideBg = !NO_ALPHA_FORMATS.has(fmt);
    $("bgColorCard").hidden = hideBg;
    if (!hideBg) $("bgHint").textContent = dict.bgHint(fmt);
    updatePatternPreview();
  }

  function updateReplaceUI() {
    const rep = !!state.settings.replace_original;
    $("outputRow").classList.toggle("is-disabled", rep);
    $("openOutputBtn").disabled = rep;
    $("preserveStructureToggle").disabled = rep || !state.settings.include_subfolders;
  }

  function syncSettingsControls() {
    const s = state.settings;
    $("renameToggle").checked = !!s.rename_enabled;
    $("patternInput").value = s.name_pattern || "{name}_{N}";
    $("patternInput").disabled = !s.rename_enabled;
    $("sortSelect").value = s.sort_by || "name";

    $("bgColorInput").value = /^#[0-9a-fA-F]{6}$/.test(s.background_color) ? s.background_color : "#FFFFFF";
    $("bgColorLabel").textContent = $("bgColorInput").value.toUpperCase();

    $("includeSubfoldersToggle").checked = !!s.include_subfolders;
    $("preserveStructureToggle").checked = !!s.preserve_structure;
    $("preserveStructureToggle").disabled = !s.include_subfolders;

    setSegActive($("metadataControl"), s.strip_metadata ? "strip" : "keep");
    $("preserveTimestampsToggle").checked = !!s.preserve_timestamps;
    $("preserveAnimationToggle").checked = !!s.preserve_animation;
    $("overwriteToggle").checked = !!s.overwrite;
    $("replaceOriginalToggle").checked = !!s.replace_original;
    updateReplaceUI();

    $("resizeEnabledToggle").checked = !!s.resize_enabled;
    $("resizeControls").classList.toggle("is-disabled", !s.resize_enabled);
    $("maxWidthInput").value = s.max_width || "";
    $("maxHeightInput").value = s.max_height || "";
    $("allowUpscaleToggle").checked = !!s.allow_upscale;
    updateSizePresetActive();

    $("workerThreadsSelect").value = String(s.worker_threads || 0);
    $("autoUpdateToggle").checked = !!s.check_updates_on_start;
    $("contextMenuToggle").checked = !!s.context_menu_enabled;

    switchSettingsTab(s.settings_tab || "output", false);
    applyTheme();
    applyLanguage();
  }

  function updateSizePresetActive() {
    const w = state.settings.max_width.trim();
    $("sizePresets").querySelectorAll(".chip").forEach((c) => {
      c.classList.toggle("is-active", c.dataset.w === w);
    });
  }

  function renderCapabilities() {
    const caps = state.capabilities || {};
    const row = $("capsRow");
    row.textContent = "";
    const items = [
      ["Core", true],
      ["SVG", !!caps.svg],
      ["AVIF", !!caps.avif_encode],
      ["HEIC (WIC)", !!caps.wic_heic],
      ["RAW (WIC)", !!caps.wic_raw],
    ];
    for (const [label, on] of items) {
      const pill = document.createElement("span");
      pill.className = `cap-pill${on ? " is-on" : ""}`;
      pill.textContent = `${on ? "✓" : "—"} ${label}`;
      row.appendChild(pill);
    }
  }

  function setDrawerOpen(open) {
    state.settingsOpen = open;
    $("settingsDrawer").classList.toggle("is-open", open);
    $("settingsDrawer").setAttribute("aria-hidden", open ? "false" : "true");
    $("drawerBackdrop").hidden = !open;
    $("openSettingsBtn").classList.toggle("is-active", open);
  }

  function switchSettingsTab(tab, persist = true) {
    state.settings.settings_tab = tab;
    $("settingsTabs").querySelectorAll("button").forEach((b) => {
      b.classList.toggle("is-active", b.dataset.tab === tab);
    });
    document.querySelectorAll(".tab-pane").forEach((p) => {
      p.classList.toggle("is-active", p.dataset.pane === tab);
    });
    if (persist) scheduleSave();
  }

  function computePageSize() {
    const body = $("galleryBody");
    const w = Math.max(300, body.clientWidth - 24);
    const h = Math.max(200, body.clientHeight - 24);
    const cols = Math.max(2, Math.floor((w + 10) / 146));
    const rows = Math.max(2, Math.ceil((h + 10) / 142) + 1);
    return Math.min(60, Math.max(12, cols * rows));
  }

  function applyFilterAndSort() {
    const q = state.filterText.trim().toLowerCase();
    let list = q
      ? state.files.filter((f) => f.name.toLowerCase().includes(q))
      : state.files.slice();

    const sortBy = state.settings.sort_by || "name";
    if (sortBy === "size") {
      list.sort((a, b) => b.size - a.size || a.name.localeCompare(b.name));
    } else if (sortBy === "date") {
      list.sort((a, b) => (b.modified_ns || 0) - (a.modified_ns || 0) || a.name.localeCompare(b.name));
    } else {
      list.sort((a, b) => a.path.toLowerCase().localeCompare(b.path.toLowerCase()));
    }
    state.filtered = list;
  }

  function renderEmptyState() {
    const empty = $("emptyState");
    const dict = t();
    if (state.filtered.length > 0) {
      empty.hidden = true;
      return;
    }
    empty.hidden = false;
    $("emptyTitle").textContent = state.files.length > 0 ? dict.noMatches : dict.emptyTitle;
  }

  function updateSelectionUI() {
    const dict = t();
    let selCount = 0;
    for (const f of state.files) {
      if (state.selected.has(f.path)) selCount++;
    }
    $("selectionCount").textContent = dict.selectedCount(selCount, state.files.length);
    if (!state.runActive && state.lastStats.success === 0 && state.lastStats.errors === 0 && state.lastStats.skipped === 0) {
      $("statusLabel").textContent = state.files.length ? dict.readyCount(selCount) : dict.ready;
    }
  }

  function renderGallery() {
    applyFilterAndSort();
    state.pageSize = computePageSize();
    const total = state.filtered.length;
    const pages = Math.max(1, Math.ceil(total / state.pageSize));
    state.page = Math.min(Math.max(0, state.page), pages - 1);

    $("pageLabel").textContent = `${state.page + 1} / ${pages}`;
    $("prevPageBtn").disabled = state.page === 0;
    $("nextPageBtn").disabled = state.page + 1 >= pages;

    const grid = $("galleryGrid");
    grid.textContent = "";
    renderEmptyState();
    updateSelectionUI();

    const start = state.page * state.pageSize;
    const slice = state.filtered.slice(start, start + state.pageSize);
    const frag = document.createDocumentFragment();

    slice.forEach((file, idx) => {
      const checked = state.selected.has(file.path);
      const tile = document.createElement("div");
      tile.className = `tile${checked ? " is-selected" : ""}`;

      const checkBtn = document.createElement("button");
      checkBtn.type = "button";
      checkBtn.className = `tile-check${checked ? " is-checked" : ""}`;
      checkBtn.setAttribute("aria-label", file.name);
      checkBtn.innerHTML = checked
        ? '<svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2.2 6.3l2.5 2.5 5.1-5.4"/></svg>'
        : "";
      checkBtn.addEventListener("click", (e) => {
        e.stopPropagation();
        if (state.selected.has(file.path)) state.selected.delete(file.path);
        else state.selected.add(file.path);
        const nowChecked = state.selected.has(file.path);
        tile.classList.toggle("is-selected", nowChecked);
        checkBtn.classList.toggle("is-checked", nowChecked);
        checkBtn.innerHTML = nowChecked
          ? '<svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2.2 6.3l2.5 2.5 5.1-5.4"/></svg>'
          : "";
        updateSelectionUI();
      });

      const thumbBtn = document.createElement("button");
      thumbBtn.type = "button";
      thumbBtn.className = "tile-thumb";
      const img = document.createElement("img");
      img.decoding = "async";
      img.alt = file.name;
      img.src = `/thumb?path=${encodeURIComponent(file.path)}&size=220&v=${file.size}-${file.modified_ns || 0}`;
      img.addEventListener("error", () => {
        img.remove();
        const fb = document.createElement("span");
        fb.className = "thumb-fallback";
        fb.textContent = "—";
        thumbBtn.appendChild(fb);
      });
      thumbBtn.appendChild(img);

      const dotIdx = file.name.lastIndexOf(".");
      if (dotIdx > 0) {
        const ext = document.createElement("span");
        ext.className = "tile-ext";
        ext.textContent = file.name.slice(dotIdx + 1).toUpperCase();
        thumbBtn.appendChild(ext);
      }

      thumbBtn.addEventListener("click", () => openPreview(start + idx));

      const foot = document.createElement("div");
      foot.className = "tile-foot";
      const nm = document.createElement("span");
      nm.className = "tile-name";
      nm.textContent = file.name;
      nm.title = file.name;
      const sz = document.createElement("span");
      sz.className = "tile-size";
      sz.textContent = formatBytes(file.size);
      foot.append(nm, sz);

      tile.append(checkBtn, thumbBtn, foot);
      frag.appendChild(tile);
    });

    grid.appendChild(frag);
  }

  function openPreview(filteredIndex) {
    if (filteredIndex < 0 || filteredIndex >= state.filtered.length) return;
    state.previewIndex = filteredIndex;
    const file = state.filtered[filteredIndex];
    $("previewModal").hidden = false;
    $("previewName").textContent = file.name;
    $("previewMeta").textContent = formatBytes(file.size);
    $("previewImg").src = `/thumb?path=${encodeURIComponent(file.path)}&size=1400&v=${file.size}-${file.modified_ns || 0}`;
    updatePreviewButtons();
    post("inspect_image", { path: file.path });
  }

  function updatePreviewButtons() {
    const file = state.filtered[state.previewIndex];
    if (!file) return;
    const dict = t();
    const sel = state.selected.has(file.path);
    $("previewToggleSelectBtn").textContent = sel ? dict.exclude : dict.include;
    $("previewPrevBtn").disabled = state.previewIndex <= 0;
    $("previewNextBtn").disabled = state.previewIndex >= state.filtered.length - 1;
  }

  function closePreview() {
    $("previewModal").hidden = true;
    $("previewImg").removeAttribute("src");
    state.previewIndex = -1;
  }

  function updateStats(total, success, skipped, errors) {
    state.lastStats = { total, success, skipped, errors };
    $("statTotal").textContent = String(total);
    $("statSuccess").textContent = String(success);
    $("statSkipped").textContent = String(skipped);
    $("statError").textContent = String(errors);
  }

  function updateSavingsBadge(srcBytes, outBytes) {
    const badge = $("savingsBadge");
    if (!srcBytes || !outBytes) {
      badge.hidden = true;
      return;
    }
    const dict = t();
    const diff = srcBytes - outBytes;
    const pct = Math.abs(Math.round((diff / srcBytes) * 100));
    badge.hidden = false;
    badge.classList.toggle("is-bigger", diff < 0);
    badge.textContent = diff >= 0
      ? dict.savedBadge(pct, formatBytes(diff))
      : dict.biggerBadge(pct, formatBytes(-diff));
  }

  function startConversion() {
    if (state.runActive) return;
    const dict = t();
    const s = state.settings;

    if (!state.droppedMode && !s.input_folder.trim()) {
      toast(dict.noInputTitle, dict.noInputMsg, "error");
      return;
    }
    if (!s.replace_original && !s.output_folder.trim()) {
      toast(dict.noOutputTitle, dict.noOutputMsg, "error");
      return;
    }

    const selectedPaths = state.files
      .filter((f) => state.selected.has(f.path))
      .map((f) => f.path);
    if (!selectedPaths.length) {
      toast(dict.noImagesTitle, dict.noImagesMsg, "warning");
      return;
    }

    let maxW = null;
    let maxH = null;
    if (s.resize_enabled) {
      const ws = s.max_width.trim();
      const hs = s.max_height.trim();
      if (ws) {
        const n = Number(ws);
        if (!Number.isInteger(n) || n <= 0) {
          toast(dict.invalidDimTitle, dict.invalidDimMsg, "error");
          return;
        }
        maxW = n;
      }
      if (hs) {
        const n = Number(hs);
        if (!Number.isInteger(n) || n <= 0) {
          toast(dict.invalidDimTitle, dict.invalidDimMsg, "error");
          return;
        }
        maxH = n;
      }
      if (maxW === null && maxH === null) {
        toast(dict.missingDimTitle, dict.missingDimMsg, "error");
        return;
      }
    }

    let namePattern = null;
    if (s.rename_enabled) {
      const err = validatePattern(s.name_pattern || "");
      if (err) {
        toast(dict.invalidPatternTitle, dict.patternErrors[err] || err, "error");
        return;
      }
      namePattern = s.name_pattern;
    }

    setDrawerOpen(false);
    post("save_settings", { settings: s });
    updateStats(selectedPaths.length, 0, 0, 0);
    $("progressFill").style.width = "0%";
    $("progressPercent").textContent = "0%";
    $("progressDetail").textContent = `0 / ${selectedPaths.length}`;
    $("progressMeta").textContent = "";
    $("savingsBadge").hidden = true;
    $("startBtn").disabled = true;
    $("cancelBtn").hidden = false;
    $("cancelBtn").disabled = false;
    state.runActive = true;

    appendLog("meta", `[START] ${s.output_format} · Q${s.quality} · ${selectedPaths.length} files`);
    post("start_conversion", {
      options: {
        ...s,
        max_width_num: maxW,
        max_height_num: maxH,
        name_pattern: namePattern,
        timestamp: localTimestamp(),
      },
      files: selectedPaths,
    });
  }

  function updateMaximizeIcon(maximized) {
    document.body.classList.toggle("maximized", !!maximized);
    const svg = $("winMaxIcon");
    if (maximized) {
      svg.innerHTML =
        '<path d="M3.5 3.6V2.2h6.3v6.3H8.4" fill="none" stroke="currentColor" stroke-width="1.1"/><rect x="2" y="3.7" width="6.3" height="6.3" rx="0.8" fill="none" stroke="currentColor" stroke-width="1.1"/>';
    } else {
      svg.innerHTML =
        '<rect x="2.1" y="2.1" width="7.8" height="7.8" rx="1" fill="none" stroke="currentColor" stroke-width="1.15"/>';
    }
  }

  // Build format buttons once.
  function buildFormatButtons() {
    const grid = $("formatGrid");
    for (const fmt of FORMATS) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "fmt-btn";
      btn.dataset.fmt = fmt;
      btn.textContent = fmt;
      btn.addEventListener("click", () => {
        state.settings.output_format = fmt;
        updateFormatUI();
        updateSummary();
        scheduleSave();
      });
      grid.appendChild(btn);
    }
  }

  // Event handler invoked by Rust via evaluate_script.
  window.__PIC_ON_EVENT__ = (ev) => {
    if (!ev || !ev.type) return;
    const dict = t();

    switch (ev.type) {
      case "init": {
        state.version = ev.version || "2.0.0";
        state.settings = { ...state.settings, ...(ev.settings || {}) };
        if (!state.settings.input_folder) state.settings.input_folder = ev.defaultInput || "";
        if (!state.settings.output_folder) state.settings.output_folder = ev.defaultOutput || "";
        state.capabilities = ev.capabilities || {};
        $("versionText").textContent = `v${state.version}`;
        $("aboutVersion").textContent = `v${state.version} · Rust`;
        if ($("updateCurrentBadge")) $("updateCurrentBadge").textContent = `v${state.version}`;
        updateMaximizeIcon(ev.isMaximized);
        syncSettingsControls();
        scheduleScan();
        break;
      }

      case "window_state":
        updateMaximizeIcon(ev.maximized);
        break;

      case "folder_picked":
        if (ev.kind === "input") {
          const prev = state.settings.input_folder;
          state.droppedMode = false;
          state.settings.input_folder = ev.path;
          if (!state.settings.output_folder || state.settings.output_folder.endsWith("converted_images") || state.settings.output_folder === `${prev}\\converted_images`) {
            state.settings.output_folder = `${ev.path}\\converted_images`;
          }
          state.selected.clear();
          state.page = 0;
          updatePathsUI();
          updateStats(0, 0, 0, 0);
          scheduleSave();
          scheduleScan();
        } else {
          state.settings.output_folder = ev.path;
          updatePathsUI();
          scheduleSave();
        }
        break;

      case "scan_done": {
        if (ev.auto && state.droppedMode) break;
        if (ev.error) {
          appendLog("error", `[SCAN] ${ev.error}`);
          break;
        }
        const prevSet = new Set(state.files.map((f) => f.path));
        const hadFiles = state.files.length > 0;
        if (ev.dropped) {
          state.droppedMode = true;
          state.selected = new Set((ev.files || []).map((f) => f.path));
          state.page = 0;
          updatePathsUI();
        } else {
          state.droppedMode = false;
          const next = new Set();
          for (const f of ev.files || []) {
            if (!hadFiles || state.selected.has(f.path) || !prevSet.has(f.path)) {
              next.add(f.path);
            }
          }
          state.selected = next;
          updatePathsUI();
        }
        state.files = ev.files || [];
        if (!state.runActive && state.lastStats.success === 0 && state.lastStats.errors === 0 && state.lastStats.skipped === 0) {
          updateStats(state.files.length, 0, 0, 0);
        }
        renderGallery();
        break;
      }

      case "batch_started":
        updateStats(ev.total, 0, 0, 0);
        $("progressDetail").textContent = `0 / ${ev.total}`;
        break;

      case "batch_progress": {
        const pct = ev.total ? Math.round((ev.index / ev.total) * 100) : 0;
        updateStats(ev.total, ev.success, ev.skipped, ev.errors);
        $("progressFill").style.width = `${pct}%`;
        $("progressPercent").textContent = `${pct}%`;
        $("progressDetail").textContent = `${ev.index} / ${ev.total}`;
        $("progressMeta").textContent = ev.etaSec > 0 && ev.index < ev.total
          ? dict.speedLeft(ev.speed.toFixed(1), formatDuration(ev.etaSec))
          : dict.speedOnly(ev.speed.toFixed(1));
        if (ev.latest) {
          $("statusLabel").textContent = dict.converting(ev.index, ev.total, ev.latest.file_name);
        }
        updateSavingsBadge(ev.sourceBytes, ev.outputBytes);
        for (const entry of ev.logs || []) {
          appendLog(entry.kind, entry.text);
        }
        break;
      }

      case "batch_done": {
        state.runActive = false;
        $("startBtn").disabled = false;
        $("cancelBtn").hidden = true;
        updateStats(ev.total, ev.success, ev.skipped, ev.errors);
        const dur = formatDuration(ev.elapsedSec);
        $("progressMeta").textContent = dict.elapsed(dur);
        updateSavingsBadge(ev.sourceBytes, ev.outputBytes);

        if (ev.cancelled) {
          const processed = ev.success + ev.skipped + ev.errors;
          $("statusLabel").textContent = dict.canceledBody(processed, ev.total);
          appendLog("skip", `[CANCEL] Processed ${processed} / ${ev.total}`);
          toast(dict.canceledTitle, dict.canceledBody(processed, ev.total), "info");
        } else {
          $("progressFill").style.width = "100%";
          $("progressPercent").textContent = "100%";
          $("progressDetail").textContent = `${ev.total} / ${ev.total}`;
          const sum = dict.doneSummary(ev.success, ev.skipped, ev.errors, dur);
          $("statusLabel").textContent = sum;
          appendLog("meta", `[DONE] ${sum}`);
          toast(
            ev.errors > 0 ? dict.doneErrTitle : dict.doneTitle,
            sum,
            ev.errors > 0 ? "warning" : "success",
            state.settings.replace_original
              ? null
              : { label: dict.openOutput, onClick: () => post("open_output", { path: state.settings.output_folder }) },
            7000
          );
        }
        scheduleScan();
        break;
      }

      case "batch_fatal":
        state.runActive = false;
        $("startBtn").disabled = false;
        $("cancelBtn").hidden = true;
        appendLog("error", `[FATAL] ${ev.message}`);
        toast(dict.doneErrTitle, ev.message, "error", null, 8000);
        break;

      case "drag_state":
        $("dropOverlay").hidden = !ev.active || state.runActive;
        break;

      case "inspect_done":
        if (state.previewIndex >= 0 && state.filtered[state.previewIndex]?.path === ev.path) {
          if (ev.error) break;
          const parts = [`${ev.width}×${ev.height}`, ev.format, formatBytes(ev.file_size)];
          if (ev.animated && ev.frames > 1) parts.push(`${dict.animated} · ${dict.frames(ev.frames)}`);
          $("previewMeta").textContent = parts.join("  •  ");
        }
        break;

      case "update_checked": {
        state.updateBusy = false;
        $("checkUpdateBtn").disabled = false;
        if (ev.error) {
          $("updateStatus").textContent = ev.error;
          if (ev.manual) toast(dict.updatesTitle, ev.error, "error");
          break;
        }
        const info = ev.info;
        state.latestUpdate = info;
        if (info.has_update) {
          $("updateDot").hidden = false;
          $("updateStatus").textContent = info.download_url
            ? dict.updateAvailable(info.latest_version)
            : dict.updateNoExe(info.latest_version);
          $("installUpdateBtn").hidden = !info.download_url;
            toast(
              dict.updatesTitle,
              dict.updateAvailable(info.latest_version),
              "info",
              {
                label: dict.settingsTitle,
                onClick: () => { setDrawerOpen(true); switchSettingsTab("about"); },
              },
              7000
            );
        } else {
          $("updateDot").hidden = true;
          $("installUpdateBtn").hidden = true;
          $("updateStatus").textContent = dict.upToDate(info.current_version);
          if (ev.manual) toast(dict.updatesTitle, dict.upToDate(info.current_version), "success");
        }
        break;
      }

      case "update_progress": {
        const pct = ev.total ? Math.min(100, Math.round((ev.downloaded / ev.total) * 100)) : 0;
        $("updateProgress").hidden = false;
        $("updateProgressFill").style.width = `${pct}%`;
        $("updateProgressText").textContent = dict.updateDownloading(pct);
        break;
      }

      case "update_done":
        state.updateBusy = false;
        $("installUpdateBtn").disabled = false;
        if (ev.error) {
          $("updateProgress").hidden = true;
          $("updateStatus").textContent = ev.error;
          toast(dict.updatesTitle, ev.error, "error", null, 7000);
        } else {
          $("updateStatus").textContent = dict.updateInstalling;
        }
        break;

      case "context_menu_state":
        state.settings.context_menu_enabled = !!ev.enabled;
        $("contextMenuToggle").checked = !!ev.enabled;
        if (ev.error) {
          toast(dict.contextMenuError, ev.error, "error");
        } else {
          toast(ev.enabled ? dict.contextMenuEnabled : dict.contextMenuDisabled, "", "success", null, 2600);
        }
        break;

      case "request_close_confirm":
        $("closeConfirmModal").hidden = false;
        break;
    }
  };

  function bindEvents() {
    // Custom frameless titlebar drag + double-click maximize
    const titlebar = $("titlebar");
    titlebar.addEventListener("mousedown", (e) => {
      if (e.button !== 0 || e.target.closest("[data-no-drag]")) return;
      if (e.detail === 2) {
        post("toggle_maximize");
      } else {
        post("drag_window");
      }
    });

    // Edge/corner resize handles
    document.querySelectorAll("[data-resize]").forEach((el) => {
      el.addEventListener("mousedown", (e) => {
        if (e.button !== 0) return;
        post("drag_resize", { dir: el.dataset.resize });
      });
    });

    $("winMinBtn").addEventListener("click", () => post("minimize"));
    $("winMaxBtn").addEventListener("click", () => post("toggle_maximize"));
    $("winCloseBtn").addEventListener("click", () => {
      if (state.runActive) $("closeConfirmModal").hidden = false;
      else post("close", { force: true });
    });

    $("cancelCloseBtn").addEventListener("click", () => ($("closeConfirmModal").hidden = true));
    $("confirmCloseBtn").addEventListener("click", () => post("close", { force: true }));

    // Settings side panel
    $("openSettingsBtn").addEventListener("click", () => setDrawerOpen(!state.settingsOpen));
    $("closeSettingsBtn").addEventListener("click", () => setDrawerOpen(false));
    $("drawerBackdrop").addEventListener("click", () => setDrawerOpen(false));
    $("summaryChip").addEventListener("click", () => { setDrawerOpen(true); switchSettingsTab("output"); });
    $("versionBtn").addEventListener("click", () => { setDrawerOpen(true); switchSettingsTab("about"); });

    $("settingsTabs").querySelectorAll("button").forEach((btn) => {
      btn.addEventListener("click", () => switchSettingsTab(btn.dataset.tab));
    });

    // Paths
    $("browseInputBtn").addEventListener("click", () => post("pick_folder", { kind: "input", current: state.settings.input_folder }));
    $("emptyBrowseBtn").addEventListener("click", () => post("pick_folder", { kind: "input", current: state.settings.input_folder }));
    $("browseOutputBtn").addEventListener("click", () => post("pick_folder", { kind: "output", current: state.settings.output_folder }));
    $("rescanBtn").addEventListener("click", () => {
      state.droppedMode = false;
      scheduleScan();
    });
    const openOut = () => post("open_output", { path: state.settings.output_folder });
    $("openOutputBtn").addEventListener("click", openOut);
    $("openOutputSmallBtn").addEventListener("click", openOut);

    const copyPath = (text) => {
      if (!text) return;
      if (navigator.clipboard?.writeText) {
        navigator.clipboard.writeText(text).then(() => toast(t().pathCopied, text, "info", null, 2200));
      }
    };
    $("inputPathBtn").addEventListener("click", () => { if (!state.droppedMode) copyPath(state.settings.input_folder); });
    $("outputPathBtn").addEventListener("click", () => copyPath(state.settings.output_folder));

    // Rename pattern
    $("renameToggle").addEventListener("change", (e) => {
      state.settings.rename_enabled = e.target.checked;
      $("patternInput").disabled = !e.target.checked;
      scheduleSave();
    });
    $("patternInput").addEventListener("input", (e) => {
      state.settings.name_pattern = e.target.value;
      updatePatternPreview();
      scheduleSave();
    });
    $("namingHelpBtn").addEventListener("click", () => {
      renderTokenGrid();
      $("helpModal").hidden = false;
    });
    $("closeHelpBtn").addEventListener("click", () => ($("helpModal").hidden = true));
    $("helpModal").addEventListener("click", (e) => { if (e.target === $("helpModal")) $("helpModal").hidden = true; });

    // Gallery controls
    $("searchInput").addEventListener("input", (e) => {
      state.filterText = e.target.value;
      state.page = 0;
      renderGallery();
    });
    $("sortSelect").addEventListener("change", (e) => {
      state.settings.sort_by = e.target.value;
      state.page = 0;
      scheduleSave();
      renderGallery();
    });
    $("selectAllBtn").addEventListener("click", () => {
      state.filtered.forEach((f) => state.selected.add(f.path));
      renderGallery();
    });
    $("selectNoneBtn").addEventListener("click", () => {
      state.filtered.forEach((f) => state.selected.delete(f.path));
      renderGallery();
    });
    $("selectInvertBtn").addEventListener("click", () => {
      state.filtered.forEach((f) => {
        if (state.selected.has(f.path)) state.selected.delete(f.path);
        else state.selected.add(f.path);
      });
      renderGallery();
    });
    $("prevPageBtn").addEventListener("click", () => { state.page--; renderGallery(); });
    $("nextPageBtn").addEventListener("click", () => { state.page++; renderGallery(); });

    // Output tab settings
    $("qualitySlider").addEventListener("input", (e) => {
      state.settings.quality = Number(e.target.value);
      $("qualityValue").textContent = String(state.settings.quality);
      $("qualityPresets").querySelectorAll(".chip").forEach((c) => {
        c.classList.toggle("is-active", Number(c.dataset.q) === state.settings.quality);
      });
      updateSummary();
      scheduleSave();
    });
    $("qualityPresets").querySelectorAll(".chip").forEach((c) => {
      c.addEventListener("click", () => {
        state.settings.quality = Number(c.dataset.q);
        updateFormatUI();
        updateSummary();
        scheduleSave();
      });
    });
    $("bgColorInput").addEventListener("input", (e) => {
      state.settings.background_color = e.target.value.toUpperCase();
      $("bgColorLabel").textContent = state.settings.background_color;
      scheduleSave();
    });

    // Process tab settings
    $("includeSubfoldersToggle").addEventListener("change", (e) => {
      state.settings.include_subfolders = e.target.checked;
      if (!e.target.checked) {
        state.settings.preserve_structure = false;
        $("preserveStructureToggle").checked = false;
      }
      $("preserveStructureToggle").disabled = !e.target.checked || !!state.settings.replace_original;
      scheduleSave();
      scheduleScan();
    });
    $("preserveStructureToggle").addEventListener("change", (e) => {
      state.settings.preserve_structure = e.target.checked;
      scheduleSave();
    });
    $("metadataControl").querySelectorAll("button").forEach((btn) => {
      btn.addEventListener("click", () => {
        const strip = btn.dataset.val === "strip";
        state.settings.strip_metadata = strip;
        state.settings.preserve_metadata = !strip;
        setSegActive($("metadataControl"), btn.dataset.val);
        updateSummary();
        scheduleSave();
      });
    });
    $("preserveTimestampsToggle").addEventListener("change", (e) => {
      state.settings.preserve_timestamps = e.target.checked;
      scheduleSave();
    });
    $("preserveAnimationToggle").addEventListener("change", (e) => {
      state.settings.preserve_animation = e.target.checked;
      scheduleSave();
    });
    $("overwriteToggle").addEventListener("change", (e) => {
      state.settings.overwrite = e.target.checked;
      scheduleSave();
    });
    $("replaceOriginalToggle").addEventListener("change", (e) => {
      state.settings.replace_original = e.target.checked;
      updateReplaceUI();
      updateSummary();
      scheduleSave();
    });

    // Size tab settings
    $("resizeEnabledToggle").addEventListener("change", (e) => {
      state.settings.resize_enabled = e.target.checked;
      $("resizeControls").classList.toggle("is-disabled", !e.target.checked);
      updateSummary();
      scheduleSave();
    });
    $("sizePresets").querySelectorAll(".chip").forEach((c) => {
      c.addEventListener("click", () => {
        state.settings.max_width = c.dataset.w;
        state.settings.max_height = "";
        state.settings.resize_enabled = true;
        $("resizeEnabledToggle").checked = true;
        $("resizeControls").classList.remove("is-disabled");
        $("maxWidthInput").value = c.dataset.w;
        $("maxHeightInput").value = "";
        updateSizePresetActive();
        updateSummary();
        scheduleSave();
      });
    });
    $("maxWidthInput").addEventListener("input", (e) => {
      state.settings.max_width = e.target.value.trim();
      updateSizePresetActive();
      updateSummary();
      scheduleSave();
    });
    $("maxHeightInput").addEventListener("input", (e) => {
      state.settings.max_height = e.target.value.trim();
      updateSummary();
      scheduleSave();
    });
    $("allowUpscaleToggle").addEventListener("change", (e) => {
      state.settings.allow_upscale = e.target.checked;
      scheduleSave();
    });

    // App tab settings (Theme, Language, Workers, Updates)
    $("themeControl").querySelectorAll("button").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.settings.theme = btn.dataset.val;
        applyTheme();
        scheduleSave();
      });
    });
    $("langControl").querySelectorAll("button").forEach((btn) => {
      btn.addEventListener("click", () => {
        state.settings.language = btn.dataset.val;
        applyLanguage();
        scheduleSave();
      });
    });
    $("workerThreadsSelect").addEventListener("change", (e) => {
      state.settings.worker_threads = Number(e.target.value) || 0;
      scheduleSave();
    });
    $("autoUpdateToggle").addEventListener("change", (e) => {
      state.settings.check_updates_on_start = e.target.checked;
      scheduleSave();
    });
    $("contextMenuToggle").addEventListener("change", (e) => {
      post("set_context_menu", { enabled: e.target.checked });
    });
    $("checkUpdateBtn").addEventListener("click", () => {
      if (state.updateBusy) return;
      state.updateBusy = true;
      $("checkUpdateBtn").disabled = true;
      $("updateStatus").textContent = t().checkingUpdates;
      post("check_updates", { manual: true });
    });
    $("installUpdateBtn").addEventListener("click", () => {
      if (state.updateBusy || !state.latestUpdate?.download_url) return;
      state.updateBusy = true;
      $("installUpdateBtn").disabled = true;
      post("install_update", {
        url: state.latestUpdate.download_url,
        size: state.latestUpdate.asset_size || 0,
      });
    });
    $("openReleaseBtn").addEventListener("click", () => {
      const url = state.latestUpdate?.release_url || "https://github.com/mr-shady/ProImageConverter/releases/latest";
      post("open_url", { url });
    });
    document.querySelectorAll(".link-card[data-url]").forEach((card) => {
      card.addEventListener("click", () => {
        post("open_url", { url: card.dataset.url });
      });
    });

    // Log drawer
    $("toggleLogBtn").addEventListener("click", () => {
      state.logOpen = !state.logOpen;
      $("logPanel").hidden = !state.logOpen;
      if (state.logOpen) rerenderLog();
    });
    $("clearLogBtn").addEventListener("click", () => {
      state.logs = [];
      state.logErrors = 0;
      $("logErrorBadge").hidden = true;
      $("logBody").textContent = "";
    });
    $("logFilters").querySelectorAll(".chip").forEach((c) => {
      c.addEventListener("click", () => {
        state.logFilter = c.dataset.filter;
        setSegActive($("logFilters"), state.logFilter);
        rerenderLog();
      });
    });

    // Primary conversion actions
    $("startBtn").addEventListener("click", startConversion);
    $("cancelBtn").addEventListener("click", () => {
      if (!state.runActive) return;
      $("cancelBtn").disabled = true;
      $("statusLabel").textContent = t().stopping;
      post("cancel_conversion");
    });

    // Preview modal controls
    $("closePreviewBtn").addEventListener("click", closePreview);
    $("previewModal").addEventListener("click", (e) => { if (e.target === $("previewModal")) closePreview(); });
    $("previewPrevBtn").addEventListener("click", () => openPreview(state.previewIndex - 1));
    $("previewNextBtn").addEventListener("click", () => openPreview(state.previewIndex + 1));
    $("previewToggleSelectBtn").addEventListener("click", () => {
      const file = state.filtered[state.previewIndex];
      if (!file) return;
      if (state.selected.has(file.path)) state.selected.delete(file.path);
      else state.selected.add(file.path);
      updatePreviewButtons();
      renderGallery();
    });

    // System color scheme listener
    window.matchMedia("(prefers-color-scheme: light)").addEventListener("change", () => {
      if (state.settings.theme === "system") applyTheme();
    });

    // Responsive gallery paging on resize
    let resizeDebounce;
    window.addEventListener("resize", () => {
      clearTimeout(resizeDebounce);
      resizeDebounce = setTimeout(() => {
        if (state.files.length > 0 && computePageSize() !== state.pageSize) {
          renderGallery();
        }
      }, 150);
    });

    // Keyboard shortcuts
    window.addEventListener("keydown", (e) => {
      const ctrl = e.ctrlKey || e.metaKey;
      if (ctrl && e.key === "Enter") {
        e.preventDefault();
        startConversion();
      } else if (e.key === "Escape") {
        if (!$("closeConfirmModal").hidden) $("closeConfirmModal").hidden = true;
        else if (!$("previewModal").hidden) closePreview();
        else if (!$("helpModal").hidden) $("helpModal").hidden = true;
        else if (state.settingsOpen) setDrawerOpen(false);
        else if (state.runActive) post("cancel_conversion");
      } else if (ctrl && e.key === ",") {
        e.preventDefault();
        setDrawerOpen(!state.settingsOpen);
      } else if (ctrl && e.shiftKey && e.key.toLowerCase() === "o") {
        e.preventDefault();
        post("pick_folder", { kind: "output", current: state.settings.output_folder });
      } else if (ctrl && e.key.toLowerCase() === "o") {
        e.preventDefault();
        post("pick_folder", { kind: "input", current: state.settings.input_folder });
      } else if (ctrl && e.key.toLowerCase() === "l") {
        e.preventDefault();
        $("clearLogBtn").click();
      } else if (!$("previewModal").hidden) {
        if (e.key === "ArrowLeft") openPreview(state.previewIndex - 1);
        else if (e.key === "ArrowRight") openPreview(state.previewIndex + 1);
      }
    });
  }

  buildFormatButtons();
  bindEvents();
  post("ready");
})();
