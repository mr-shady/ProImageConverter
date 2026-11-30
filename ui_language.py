"""Translate display text without changing persisted option values or file paths."""
from dataclasses import dataclass

import customtkinter as ctk

LANGUAGE = "en"
EN = dict(line.split("|", 1) for line in """
سیستم|System
روشن|Light
تیره|Dark
خروجی|Output
پردازش|Process
اندازه|Size
تبدیل گروهی تصاویر|Batch image converter
تنظیمات|Settings
بازگشت به تصاویر|Images
تنظیمات تبدیل|Conversion settings
ذخیره خودکار|Autosaved
فرمت خروجی|Output format
کیفیت / فشرده‌سازی|Quality / compression
رنگ جایگزین شفافیت|Transparency fill
ساختار پوشه‌ها|Folder structure
پردازش زیرپوشه‌ها|Include subfolders
حفظ ساختار پوشه‌ای|Keep folder structure
پوشه‌های خروجی مانند ورودی ساخته می‌شوند.|Mirror input folders in the output.
متادیتا (EXIF)|Metadata (EXIF)
حذف کامل|Remove all
حفظ|Keep
«حذف کامل» پس از اصلاح چرخش، EXIF/XMP و پروفایل رنگ را پاک می‌کند.|Remove EXIF, XMP and color profiles after correcting orientation.
حفظ تاریخ فایل‌ها|Preserve timestamps
رفتار تبدیل|Conversion options
حفظ انیمیشن|Keep animation
برای فرمت‌های سازگار مانند WEBP و GIF.|For supported formats such as WebP and GIF.
بازنویسی فایل‌های موجود|Overwrite existing files
اگر خاموش باشد، فایل‌های قبلی رد می‌شوند.|Skip existing files when turned off.
تغییر اندازه|Resize
فعال‌سازی تغییر اندازه|Resize images
ابعاد بزرگ‌تر متناسب با نسبت تصویر کوچک می‌شوند.|Fit within the bounds and keep the aspect ratio.
عرض‌های آماده|Width presets
عرض (پیکسل)|Width (px)
ارتفاع (پیکسل)|Height (px)
خودکار|Auto
یک مقدار را خالی بگذارید تا بُعد دیگر خودکار محاسبه شود.|Leave one field blank to calculate it automatically.
اجازه بزرگ‌کردن تصاویر کوچک|Allow upscaling
پوشه خروجی|Output folder
پوشه ورودی|Input folder
انتخاب|Browse
باز کردن|Open
کل فایل‌ها|Total
موفق|Done
ردشده|Skipped
خطا|Errors
آماده برای تبدیل|Ready
شروع تبدیل|Convert
لغو|Cancel
باز کردن پوشه خروجی|Open output folder
اندازه خودکار|Auto size
اندازه اصلی|Original size
حذف متادیتا|Remove metadata
حفظ متادیتا|Keep metadata
فایل‌های رهاشده|Dropped files
فایلی نیست|No files
در پوشه ورودی تصویری پیدا نشد|No images in the input folder
انتخاب پوشه تصاویر|Choose input folder
تصویری پیدا نشد|No images found
فایل تصویری پشتیبانی‌شده را داخل برنامه بکشید.|Drop supported image files into the window.
انتخاب پوشه خروجی|Choose output folder
انتخاب رنگ پس‌زمینه|Choose background color
مسیر کپی شد|Path copied
مقدار کمتر = فایل سبک‌تر، مقدار بیشتر = کیفیت بالاتر|Lower values reduce size. Higher values preserve detail.
برای PNG، عدد کمتر یعنی فشرده‌سازی بیشتر (بدون افت کیفیت)|Lower values increase lossless PNG compression.
این فرمت تنظیم کیفیت عددی ندارد|This format has no quality setting.
پوشه ورودی انتخاب نشده|Choose an input folder
با دکمه «انتخاب» پوشه تصاویر را مشخص کنید.|Use Browse to select your image folder.
پوشه ورودی پیدا نشد|Input folder unavailable
مسیر واردشده وجود ندارد یا قابل دسترسی نیست.|The folder is missing or inaccessible.
پوشه خروجی انتخاب نشده|Choose an output folder
پوشه ذخیره فایل‌های خروجی را مشخص کنید.|Select a destination for the converted images.
پوشه خروجی نامعتبر است|Invalid output folder
مسیر خروجی یک فایل است، نه پوشه.|The output path points to a file.
اندازه نامعتبر|Invalid dimensions
عرض و ارتفاع باید خالی یا یک عدد صحیح بزرگ‌تر از صفر باشند.|Enter positive whole numbers or leave the fields blank.
اندازه وارد نشده|Missing dimensions
برای تغییر اندازه، حداقل عرض یا ارتفاع را وارد کنید.|Enter a width or height to resize images.
رنگ نامعتبر|Invalid color
رنگ پس‌زمینه معتبر نیست.|Select a valid background color.
در حال خواندن تصاویر|Loading images
پس از به‌روزرسانی فهرست، تبدیل را شروع کنید.|Wait for the image list to finish updating.
تصویری انتخاب نشده|No images selected
حداقل یک تصویر برای تبدیل انتخاب کنید.|Select at least one image to convert.
در حال شمارش فایل‌ها…|Counting files…
در حال آماده‌سازی فهرست فایل‌ها…|Preparing files…
در حال توقف امن پردازش…|Stopping…
تصویری برای تبدیل پیدا نشد|No images to convert
عملیات لغو شد|Conversion canceled
در پوشه ورودی، فایل تصویری پشتیبانی‌شده وجود ندارد.|The folder contains no supported images.
تبدیل با خطا تمام شد|Conversion finished with errors
تبدیل کامل شد|Conversion complete
خطای غیرمنتظره|Unexpected error
ابتدا پوشه ذخیره خروجی را مشخص کنید.|Select an output folder first.
پوشه باز نشد|Could not open folder
خروج از برنامه|Exit application
تبدیل هنوز در حال انجام است. پردازش متوقف و برنامه بسته شود؟|Stop the current conversion and exit?
سازگار با همه دستگاه‌ها • شفافیت ندارد|Widely compatible • No transparency
بدون افت کیفیت • پشتیبانی کامل از شفافیت|Lossless • Full transparency
تعادل بهترین حجم و کیفیت برای وب|Balanced size and quality for the web
فشرده‌سازی نسل جدید • حجم بسیار کم|Modern compression • Small files
مناسب آیفون و مک • حجم کم|Compact format for iPhone and Mac
کیفیت آرشیوی • حجم زیاد|Archival quality • Large files
بدون فشرده‌سازی • سازگاری قدیمی|Uncompressed • Legacy compatibility
انیمیشن ساده با ۲۵۶ رنگ|Simple animation with 256 colors
آیکن ویندوز در چند اندازه|Multi-size Windows icons
سند تصویری قابل چاپ|Printable image document
همه|All
هیچ‌کدام|None
یک پوشه انتخاب کنید یا تصاویر را اینجا بکشید|Choose a folder or drop images here
در حال بارگذاری…|Loading…
پیش‌نمایش در دسترس نیست|Preview unavailable
تصاویر را اینجا رها کنید|Drop images here
گزارش پردازش|Processing log
پاک کردن|Clear
۰|0
۰٪|0%
۱۰۰٪|100%
۰ از ۰ فایل|0 of 0 files
{} از {} انتخاب شده|{} of {} selected
{} فایل|{} files
{} تصویر آماده تبدیل است|Ready to convert: {}
کیفیت {}|Quality {}
اندازه {}×{}|{}×{}
عرض {}|Width {}
ارتفاع {}|Height {}
شفافیت در {} با این رنگ پر می‌شود.|Transparent areas in {} use this color.
در حال تبدیل {} تصویر…|Images to convert: {}
۰ از {} فایل|0 of {} files
{}٪|{}%
{} از {} فایل|{} of {} files
{} فایل/ثانیه • {} باقی‌مانده|{} files/s • {} left
{} فایل/ثانیه|{} files/s
در حال تبدیل: {}|Converting {}
لغو شد • {} از {} فایل|Canceled • {} of {} files
{} از {} فایل پردازش شد.|Processed {} of {} files.
زمان کل: {}|Elapsed {}
{} موفق • {} ردشده • {} خطا|{} done • {} skipped • {} errors
پایان • {}|Finished • {}
{} • گزارش را بررسی کنید.|{} • See the log for details.
 • {} فایل رد شد| • {} skipped
{} تصویر در {} ذخیره شد{}.|Images saved: {} • {}{}.
{} ثانیه|{} s
{} دقیقه|{} min
{} ساعت و {} دقیقه|{} h {} min
""".strip().splitlines())


PATTERN_ERRORS = {
    "Use only {Y}, {N} and {name} between braces.": "در آکولاد فقط Y، N یا name وارد کنید.",
    "The pattern contains an invalid filename character.": "الگو نویسه‌ای دارد که در نام فایل مجاز نیست.",
    "Choose a valid, nonempty filename.": "یک نام معتبر و غیرخالی انتخاب کنید.",
}

EN.update({
    "نام‌گذاری خروجی": "Rename output",
    "راهنما": "Help",
    "راهنمای نام‌گذاری": "Output filename guide",
    "الگوی نام نامعتبر است": "Invalid filename pattern",
})

NAMING_HELP = {
    "en": ("{Y}   Gregorian year of conversion\n{N}   Position in the selected batch, starting at 1"
           "\n{name}   Original filename without its extension\n\n"
           "some_name_{Y}*progfx*{N} → some_name_2026_progfx_1.webp\n\n"
           "The output format supplies the extension. Each * becomes an underscore. "
           "Repeated names in a batch receive -2, -3 and so on."),
    "fa": ("{Y}   سال میلادی تبدیل\n{N}   شماره در فهرست انتخابی، از ۱"
           "\n{name}   نام اصلی فایل بدون پسوند\n\n"
           "some_name_{Y}*progfx*{N} → some_name_2026_progfx_1.webp\n\n"
           "پسوند از فرمت خروجی می‌آید. هر ستاره به زیرخط تبدیل می‌شود. "
           "برای نام‌های تکراری در یک دسته، شماره‌هایی مانند ‎-2 و ‎-3 اضافه می‌شود."),
}

@dataclass(frozen=True)
class Message:
    template: str
    args: tuple

def msg(template, *args):
    return Message(template, args)

def translate(value):
    if isinstance(value, Message):
        return translate(value.template).format(*(translate(v) for v in value.args))
    if isinstance(value, (int, float)):
        value = str(value)
        return value if LANGUAGE == "en" else value.translate(str.maketrans("0123456789.", "۰۱۲۳۴۵۶۷۸۹٫"))
    return EN.get(value, value) if LANGUAGE == "en" else value


class LocalizedText:
    def __init__(self, *args, **kwargs):
        self.source_text = {}
        super().__init__(*args, **self.localized(kwargs))

    def localized(self, options):
        for key in ("text", "placeholder_text"):
            if key in options:
                self.source_text[key] = options[key]
                options[key] = translate(options[key])
        return options

    def configure(self, **kwargs):
        super().configure(**self.localized(kwargs))

    def refresh_language(self):
        self.configure(**self.source_text)


class Label(LocalizedText, ctk.CTkLabel):
    pass


class Button(LocalizedText, ctk.CTkButton):
    pass


class Entry(LocalizedText, ctk.CTkEntry):
    pass


class Segments(ctk.CTkSegmentedButton):
    """Keep stable segment values for commands and localize their captions."""
    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.refresh_language()

    def refresh_language(self):
        for value, button in self._buttons_dict.items():
            button.configure(text=translate(value))
