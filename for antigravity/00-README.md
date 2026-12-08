# Eye Follower — پایگاه دانش و نقشهٔ جامع برای Antigravity

> **وضعیت پروژه:** مرحلهٔ تحلیل کامل و برنامه‌ریزی (پیش از کدنویسی) — **هنوز هیچ کد Rust یا فایل `Cargo.toml` ساخته نشده است.**

این پوشه (`for antigravity/`) منبع حقیقت مهندسی، تحلیل معماری، مدل ریاضی ردیابی نگاه و نقشهٔ اجرای گام‌به‌گام پروژهٔ **Eye Follower** است (برنامهٔ دسکتاپ آفلاین ویندوز ۱۰/۱۱ به زبان Rust با پردازش CPU-only و رابط کاربری رترو پیکسلی).

---

## فهرست اسناد این پوشه

| فایل | محتوا و کاربرد |
|---|---|
| [00-README.md](./00-README.md) | نمای کلی، وضعیت آمادگی سیستم فعلی و قوانین پیش از شروع |
| [01-spec-analysis-and-gaps.md](./01-spec-analysis-and-gaps.md) | آنالیز کامل ایده و Stage 2–13، کشف **۸ گپ بحرانی فنی/ریاضی/ویندوزی** و تصمیم‌های باز پیش از کدنویسی |
| [02-architecture-and-cv-math.md](./02-architecture-and-cv-math.md) | معماری اصلاح‌شدهٔ نخ‌ها (Thread Topology)، خط لولهٔ واقعی بینایی ماشین (YuNet + Iris Landmark)، ریاضیات کالیبراسیون Ridge، فیلتر One-Euro، و ماشین حالت ضدباگ کلیک با پلک |
| [03-crates-and-project-tree.md](./03-crates-and-project-tree.md) | لیست بررسی‌شدهٔ کریت‌های Rust + جایگزین‌ها، مقایسهٔ `ort` در برابر `tract-onnx`، ساختار بومی فایل‌های TOML و درخت پیشنهادی فایل‌های پروژه |
| [04-implementation-roadmap.md](./04-implementation-roadmap.md) | برنامهٔ اجرایی ۷ فازی (Phase 0 تا Phase 6) همراه با گیت‌های تأیید (Verification Gates)، تست‌های مصنوعی بدون وب‌کم و معیارهای پذیرش |

---

## سفارشی‌سازی‌های Antigravity ساخته‌شده برای این پروژه

برای اینکه در تمام نشست‌های بعدیِ ساخت و توسعه، قوانین معماری و رویه‌های مهندسی به‌صورت خودکار رعایت شوند، موارد زیر در ریشهٔ پروژه و پوشهٔ `.agents/` ساخته شده‌اند:

- **قانون اصلی پروژه (Root Rule):** [AGENTS.md](../AGENTS.md)
- **قوانین تخصصی (`.agents/rules/`):**
  - [windows-systems-and-safety.md](../.agents/rules/windows-systems-and-safety.md) (جداسازی COM، DPI Awareness v2، `UpdateLayeredWindow`، ذخیره‌سازی اتمیک TOML)
  - [cv-gaze-and-ui-invariants.md](../.agents/rules/cv-gaze-and-ui-invariants.md) (پایپلاین ۲ مرحله‌ای، قفل یک‌بارهٔ کلیک، اسکیپ فریم کهنه، قواعد رندر پیکسلی `egui`)
- **مهارت‌ها (`.agents/skills/`):**
  - `eye-follower-master-plan` — ارکستراسیون فازهای ۰ تا ۶ و کنترل گیت‌ها
  - `windows-nokhwa-cv-pipeline` — ضبط فریم ایمن با `nokhwa` + استنتاج CPU با `ort` (YuNet + Iris)
  - `gaze-calibration-and-smoothing` — ویزارد ۹ نقطه‌ای، Ridge Regression، فیلتر One-Euro
  - `win32-cursor-overlay-and-click` — `SendInput`، اورلی `UpdateLayeredWindow`، ماشین حالت کلیک و Tray/Hotkey
  - `retro-pixel-egui-ui` — فونت پیکسلی، `TextureOptions::NEAREST`، دایترینگ Bayer، تم نئون/تیره و تنظیمات

---

## بررسی آمادگی سیستم فعلی (مشاهده‌شده پیش از شروع)

در بررسی محیط ویندوز فعلی در این ماشین:
- ✅ **موجود است:** `git` (`2.55.0.windows.3`) و `winget.exe` نصب هستند.
- ❌ **هنوز نصب نیست:** `rustc`، `cargo`، پوشهٔ `.rustup` و ابزارهای کامپایل C++ ویژوال استودیو (`vswhere.exe` / `cl.exe`) روی سیستم پیدا نشدند.
- **نتیجه:** فاز ۰ برنامه (قبل از نوشتن یا بیلد هر کدی) باید با نصب **Visual Studio Build Tools (MSVC C++ x64)** و **Rust (`rustup` با تارگت `x86_64-pc-windows-msvc`)** آغاز شود.

---

## چک‌لیست شروع (وقتی کاربر دستور ساخت را بدهد)

1. پاسخ به **۵ تصمیم باز** در انتهای [01-spec-analysis-and-gaps.md](./01-spec-analysis-and-gaps.md) (مهم‌ترین مورد: زبان UI داخل `egui` — انگلیسی رترو پیکسلی یا فارسی با موتور شکل‌دهی متن).
2. اجرای **Phase 0**: نصب MSVC Build Tools + Rust toolchain و دانلود/تأیید مدل‌های ONNX آفلاین (`yunet` + `iris_landmark`).
3. اجرای مرحله‌به‌مرحلهٔ فازهای ۱ تا ۶ طبق [04-implementation-roadmap.md](./04-implementation-roadmap.md) بدون رد کردن گیت تست هر فاز.
