"""Paged image picker. Only decode previews for the visible page."""
from concurrent.futures import ThreadPoolExecutor

import ui_language as ui
from ui_language import msg
import customtkinter as ctk
from PIL import Image, ImageOps

from converter_core import BatchImageConverter, RAW_EXTENSIONS


def preview_image(path, size):
    if path.suffix.lower() in {".svg", ".svgz"}:
        source = BatchImageConverter._load_svg(path)
    elif path.suffix.lower() in RAW_EXTENSIONS:
        source = BatchImageConverter._load_raw(path)
    else:
        source = Image.open(path)
    with source:
        source.thumbnail(size)
        return ImageOps.exif_transpose(source).convert("RGBA")


class PreviewWidget:
    def destroy(self):
        # Release Tk image handles on the UI thread before discarding a page.
        if self.cget("image") is not None:
            self.configure(image=None)
        super().destroy()


class ThumbnailButton(PreviewWidget, ui.Button):
    pass


class PreviewLabel(PreviewWidget, ui.Label):
    pass


class ImagePicker(ctk.CTkFrame):
    def __init__(self, master, app, palette):
        super().__init__(master, fg_color=palette["surface"], corner_radius=14)
        self.app = app
        self.paths = []
        self.selected = set()
        self.stamps = {}
        self.page = 0
        self.rows = 2
        self.columns = 1
        self.pool = ThreadPoolExecutor(max_workers=2)
        self.jobs = []
        self.preview = None
        self.preview_job = None
        self.small_font = app.app_font(11)
        bar = ctk.CTkFrame(self, fg_color="transparent")
        bar.pack(fill="x", padx=10, pady=(6, 2))
        self.counter = ui.Label(bar, text="", font=self.small_font)
        self.counter.pack(side="right")
        for label, command in (("همه", lambda: self.select_all(True)),
                               ("هیچ‌کدام", lambda: self.select_all(False))):
            ui.Button(bar, text=label, width=54, height=24, font=self.small_font,
                          command=command).pack(side="right", padx=3)
        self.back = ui.Button(bar, text="‹", width=28, height=24, command=lambda: self.move(-1))
        self.back.pack(side="left")
        self.page_label = ui.Label(bar, text="", font=self.small_font)
        self.page_label.pack(side="left", padx=4)
        self.next = ui.Button(bar, text="›", width=28, height=24, command=lambda: self.move(1))
        self.next.pack(side="left")
        self.strip = ctk.CTkFrame(self, fg_color="transparent", height=98)
        self.strip.pack(fill="x", padx=10, pady=(0, 6))
        self.strip.grid_propagate(False)
        self.strip.bind("<Configure>", self.resize)
        self.render()
        self.timer = self.after(100, self.poll)

    def resize(self, event=None):
        columns = max(1, int(self._reverse_widget_scaling(self.strip.winfo_width())) // 120)
        rows = min(4, max(2, (int(self._reverse_widget_scaling(self.app.winfo_height())) - 360) // 98))
        if (columns, rows) != (self.columns, self.rows):
            first = self.page * self.columns * self.rows
            self.columns = columns
            self.rows = rows
            self.page = first // (columns * rows)
            self.render()

    def update_files(self, stamps, reset=False):
        if stamps == self.stamps and not reset:
            return
        old = self.stamps
        self.stamps = stamps
        self.paths = list(stamps)
        if reset:
            self.page = 0
            self.selected = set(stamps)
        else:
            self.selected.intersection_update(stamps)
            self.selected.update(stamps.keys() - old.keys())
        self.render()

    def move(self, offset):
        self.page += offset
        self.render()

    def select_all(self, selected):
        self.selected = set(self.paths) if selected else set()
        self.render()

    def toggle(self, path):
        self.selected.symmetric_difference_update([path])
        self.update_count()

    def update_count(self):
        self.app.update_ready_count(len(self.selected))
        self.counter.configure(text=msg('{} از {} انتخاب شده', len(self.selected), len(self.paths)))

    def render(self):
        for future, _ in self.jobs:
            future.cancel()
        self.jobs.clear()
        for child in self.strip.winfo_children():
            child.destroy()
        capacity = self.columns * self.rows
        pages = max(1, (len(self.paths) + capacity - 1) // capacity)
        self.page = min(max(0, self.page), pages - 1)
        self.page_label.configure(text=msg("{} / {}", self.page + 1, pages))
        self.back.configure(state="normal" if self.page else "disabled")
        self.next.configure(state="normal" if self.page + 1 < pages else "disabled")
        self.update_count()
        if not self.paths:
            ui.Label(self.strip, text="یک پوشه انتخاب کنید یا تصاویر را اینجا بکشید").pack(expand=True)
        start = self.page * capacity
        visible = self.paths[start:start + capacity]
        used_rows = max(1, (len(visible) + self.columns - 1) // self.columns)
        self.strip.configure(height=98 * used_rows)
        for index, path in enumerate(visible):
            tile = ctk.CTkFrame(self.strip, width=116, height=92)
            row, column = divmod(index, self.columns)
            tile.grid(row=row, column=column, padx=2, pady=2)
            tile.pack_propagate(False)
            thumb = ThumbnailButton(tile, text="…", fg_color="transparent", width=105, height=62,
                                  command=lambda p=path: self.open_preview(p))
            thumb.pack()
            label = path.name if len(path.name) <= 16 else path.stem[:8] + "…" + path.suffix
            box = ctk.CTkCheckBox(tile, text=label, font=self.small_font, width=104,
                                  checkbox_width=16, checkbox_height=16,
                                  command=lambda p=path: self.toggle(p))
            box.pack()
            if path in self.selected:
                box.select()
            self.jobs.append((self.pool.submit(preview_image, path, (104, 60)), thumb))

    def open_preview(self, path):
        if self.preview is not None and self.preview.winfo_exists():
            self.preview.destroy()
        self.preview = ctk.CTkToplevel(self)
        self.preview.title(str(path))
        self.preview.transient(self.app)
        self.preview.bind("<Escape>", lambda _: self.preview.destroy())
        label = PreviewLabel(self.preview, text="در حال بارگذاری…")
        label.pack(expand=True, padx=10, pady=10)
        size = (int(self._reverse_widget_scaling(self.winfo_screenwidth()) * .8),
                int(self._reverse_widget_scaling(self.winfo_screenheight()) * .75))
        if self.preview_job:
            self.preview_job[0].cancel()
        self.preview_job = self.pool.submit(preview_image, path, size), label

    @staticmethod
    def display(future, widget):
        if not widget.winfo_exists():
            return
        try:
            image = future.result()
            widget.configure(image=ctk.CTkImage(image, size=image.size), text="")
        except Exception:
            widget.configure(text="پیش‌نمایش در دسترس نیست")

    def poll(self):
        for future, widget in self.jobs[:]:
            if future.done():
                self.display(future, widget)
                self.jobs.remove((future, widget))
        if self.preview_job and self.preview_job[0].done():
            self.display(*self.preview_job)
            self.preview_job = None
        self.timer = self.after(120, self.poll)

    def close(self):
        self.after_cancel(self.timer)
        self.pool.shutdown(wait=False, cancel_futures=True)
