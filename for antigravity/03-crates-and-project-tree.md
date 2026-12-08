# لیست کریت‌های Rust، جایگزین‌ها، اسکیمای TOML و ساختار فایل‌های پروژه

> **توجه:** این سند صرفاً طراحی و پلن مهندسی است. هیچ فایل `Cargo.toml` یا `.rs` هنوز ساخته نشده است.

---

## ۱. ماتریس کریت‌های پیشنهادی و جایگزین‌ها (ویندوز ۱۰/۱۱، CPU-only)

| ماژول | کریت پیشنهادی (Primary) | نسخهٔ هدف | فیچرهای کلیدی | جایگزین (Fallback) | دلیل انتخاب / نکتهٔ ویندوزی |
|---|---|---|---|---|---|
| **ضبط دوربین** | `nokhwa` | `0.10` | `input-msmf` (MediaFoundation) + `decoding` | فراخوانی مستقیم Win32 MediaFoundation (`windows`) | بدون نیاز به OpenCV؛ باید **حتماً** در نخ مجزای `COM MTA` اجرا شود. |
| **موتور استنتاج ONNX** | `ort` | `2.0` (یا آخرین `2.0.0-rc`) | `ndarray` + باندل آفلاین `onnxruntime.dll` | `tract-onnx` (`0.21`) | **`ort` توصیهٔ قطعی است** چون `tract-onnx` در عملگر `Resize` مدل‌های YuNet/MediaPipe حساس و مستعد خطای Shape است؛ برای آفلاین‌بودن، `onnxruntime.dll` در زمان Build (نه Runtime) کنار `.exe` کپی می‌شود. |
| **عملیات تنسور** | `ndarray` | `0.16` | پیش‌فرض | آرایه‌های تخت `Vec<f32>` | سازگار مستقیم با API `ort::value::Tensor`. |
| **رابط کاربری اصلی** | `eframe` + `egui` | `0.31` | `glow` (سازگارتر با لپ‌تاپ‌های قدیمی) یا `wgpu` | `winit` + `egui` مستقیم | برای پنل تنظیمات و ویزارد ۹ نقطه‌ای؛ برای اورلی کرسر استفاده **نمی‌شود**. |
| **Win32 API و اورلی** | `windows` | `0.58` | `Win32_UI_Input_KeyboardAndMouse`, `Win32_UI_HiDpi`, `Win32_UI_WindowsAndMessaging`, `Win32_Graphics_Gdi`, `Win32_System_Com`, `Win32_System_Threading`, `Win32_UI_Shell` | `windows-sys` | مورد نیاز برای `SendInput`, `SetProcessDpiAwarenessContext`, `UpdateLayeredWindow`, `CreateMutexW`, `CoInitializeEx`, `ShellExecuteW`. |
| **سینی سیستم** | `tray-icon` | `0.19` / `0.20` (سازگار با `muda`) | پیش‌فرض | Win32 `Shell_NotifyIconW` مستقیم | مدیریت آیکن سینی و منوی راست‌کلیک روی ویندوز. |
| **کلیدهای میان‌بر سراسری** | `global-hotkey` | `0.6` (یا `0.5` هم‌خانواده با `tray-icon`) | پیش‌فرض | Win32 `RegisterHotKey` مستقیم | سازگار با چرخهٔ پیام ویندوز و قابل پیکربندی در TOML. |
| **ارتباط بین‌نخی** | `crossbeam-channel` | `0.5` | پیش‌فرض | `std::sync::mpsc` | کانال `bounded(1)` و `select!` سریع و بدون قفل سنگین. |
| **پیکربندی TOML** | `serde` + `toml` | `1.0` + `0.8` | `serde/derive` | `figment` | خواندن/نوشتن بومی `config.toml` و `calibration.toml`. |
| **تصاویر و اسپرایت کرسر** | `image` | `0.25` | `png` (بدون فرمت‌های اضافه برای باینری سبک) | `png` crate تنها | لود اسکین‌های پیکسلی `.png` و تبدیل به `BGRA` پیش‌ضرب‌دار برای `UpdateLayeredWindow` و آیکن سینی. |
| **لاگ چرخشی محلی** | `tracing` + `tracing-subscriber` + `tracing-appender` | `0.1` + `0.3` + `0.2` | `rolling::daily` | `log` + `simplelog` | لاگ ساخت‌یافته بدون رشد بی‌رویهٔ حجم فایل در سیستم کاربر. |
| **مسیر استاندارد ویندوز** | `directories` | `5.0` / `6.0` | پیش‌فرض | `AppData\Roaming` یا حالت Portable | ذخیرهٔ کانفیگ و لاگ در `%APPDATA%\EyeFollower` (یا پوشهٔ کنار `.exe` در حالت Portable). |
| **جبر خطی کالیبراسیون** | پیاده‌سازی خالص Rust (`8×8` Cholesky / Gauss) | `0` وابستگی | — | `nalgebra` (`0.33`) | یک دستگاه `8×8` Ridge در ~۵۰ خط Rust خالص بدون نیاز به `nalgebra` حل می‌شود و تست‌پذیری بالایی دارد. |
| **ریسورس ویندوز (آیکن + Manifest)** | `winres` / `embed-resource` (در `build.rs`) | آخرین نسخه | — | `mt.exe` دستی | تزریق `PerMonitorV2` DPI Manifest و آیکن `.ico` به داخل باینری `.exe`. |

> **نکتهٔ مهم نسخه‌ها:** هنگام شروع Phase 1 و ایجاد `Cargo.toml`، با `cargo update` / بررسی `crates.io` ناسازگاری احتمالی بین نسخهٔ `tray-icon` و `global-hotkey` (به‌خصوص هم‌خوانی نسخهٔ `windows-sys` یا `dpi` زیرین آن‌ها) چک و قفل (`Cargo.lock`) می‌شود.

---

## ۲. اسکیمای بومی فایل‌های TOML (جایگزین Stage 7)

### الف) `config.toml` (تنظیمات برنامه)
```toml
schema_version = 1

[camera]
device_index = 0
preferred_width = 640
preferred_height = 480
target_fps = 30
adaptive_frame_skip = true

[tracking]
active_profile = "default"
ear_threshold = 0.18
ear_auto_ratio = 0.62
use_auto_ear = false

[smoothing]
mode = "one_euro"         # "one_euro" | "ema"
one_euro_min_cutoff = 0.8
one_euro_beta = 0.015
ema_alpha = 0.28
deadzone_px = 4.0

[click]
blink_click_enabled = false   # پیش‌فرض ایمن: خاموش تا کاربر فعال کند
trigger_mode = "both_eyes"    # "both_eyes" | "left_wink" | "right_wink"
blink_hold_ms = 200
max_hold_ms = 1200
cooldown_ms = 400
pre_blink_freeze_ms = 120

[appearance]
theme = "cyber_crt"           # "cyber_crt" | "amber_phosphor" | "gameboy_night"
overlay_mode = "reticle"      # "reticle" | "pixel_cursor_only"
cursor_skin = "neon_crosshair"
cursor_scale = 2
dither_enabled = true
ui_scale = 2                  # ضریب صحیح برای شارپ‌ماندن فونت پیکسلی

[hotkeys]
toggle_pause = "Ctrl+Shift+Space"
recalibrate = "Ctrl+Shift+C"
toggle_blink_click = "Ctrl+Shift+B"
quit = "Ctrl+Shift+Q"

[general]
autostart = false
start_minimized = false
log_level = "info"
```

### ب) `calibration.toml` (پروفایل‌های کالیبراسیون)
```toml
schema_version = 1

[[profiles]]
name = "default"
created_at = "2026-12-08T14:00:00Z"
screen_width = 1920
screen_height = 1080
mapping_kind = "ridge_quad_headpose"
ridge_lambda = 0.05
quality_score = 91.4
mean_error_px = 18.2
baseline_ear_open = 0.30

# ۸ ضریب برای [1, gx, gy, gx^2, gx*gy, gy^2, hx, hy]
coeffs_x = [0.5, 1.0, 0.0, 0.0, 0.0, 0.0, 0.2, 0.0]
coeffs_y = [0.5, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.2]

[[profiles.points]]
target_norm = [0.1, 0.1]
gaze_vec = [-0.14, -0.11]
head_vec = [-0.03, -0.02]
ear_open = 0.31
sample_count = 22
mad_spread = 0.008
```

### ج) `stats.toml` (آمار جداگانه، به‌روزرسانی دوره‌ای/هنگام خروج)
```toml
total_sessions = 1
total_tracking_sec = 0
total_clicks = 0
last_avg_fps = 0.0
```

---

## ۳. ساختار پیشنهادی درخت پروژه (Target Project Layout)

```text
eye-follower/
├── AGENTS.md                        # قانون ریشهٔ پروژه (موجود)
├── .agents/                         # قوانین و مهارت‌های Antigravity (موجود)
├── for antigravity/                 # اسناد تحلیل و پلن (موجود)
├── skills and rules/                # فایل‌های ورودی اولیهٔ کاربر (حفظ بدون تغییر)
│
├── Cargo.toml                       # [فاز ۱] مانیفست پروژه + تنظیمات LTO/Release
├── build.rs                         # [فاز ۱] تزریق آیکن و app.manifest (PerMonitorV2)
├── resources/
│   └── app.manifest                 # [فاز ۱] DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2
├── assets/
│   ├── models/
│   │   ├── face_detection_yunet_2023mar.onnx
│   │   ├── iris_landmark.onnx
│   │   └── README_MODELS.md         # هش SHA256، منبع و لایسنس مدل‌ها
│   ├── fonts/
│   │   └── PressStart2P-Regular.ttf # (یا PxPlus / Silkscreen + مجوز فونت)
│   ├── cursors/
│   │   ├── neon_crosshair.png
│   │   ├── pixel_arrow.png
│   │   └── target_dot.png
│   └── icons/
│       └── tray_icon.png / app.ico
│
├── src/
│   ├── main.rs                      # نقطه ورود: DPI + SingleInstance Mutex + راه‌اندازی نخ‌ها
│   ├── app_events.rs                # انواع پیام‌ها و رویدادهای بین‌نخی (crossbeam)
│   │
│   ├── config/
│   │   ├── mod.rs
│   │   ├── schema.rs                # ساختارهای serde برای config / calibration / stats
│   │   ├── store.rs                 # لود امن و ذخیرهٔ اتمیک (tmp -> flush -> rename)
│   │   └── validation.rs            # اعتبارسنجی محدوده‌ها پیش از ذخیره و اعمال آنی
│   │
│   ├── infra/
│   │   ├── mod.rs
│   │   ├── logging.rs               # tracing + فایل چرخشی محلی
│   │   ├── single_instance.rs       # Win32 Mutex + گارد RAII
│   │   └── autostart.rs             # کلید رجیستری HKCU\...\Run (اختیاری در فاز ۵)
│   │
│   ├── capture/
│   │   ├── mod.rs
│   │   ├── frame_slot.rs            # بافر ۱-اسلاتی drop-oldest بدون صف کهنه
│   │   └── camera_thread.rs         # نخ اختصاصی COM MTA + nokhwa + ریکاوری قطعی/Sleep
│   │
│   ├── vision/
│   │   ├── mod.rs
│   │   ├── ort_runtime.rs           # بارگذاری آفلاین onnxruntime.dll و Sessionهای CPU
│   │   ├── yunet.rs                 # پیش‌پردازش 320x240، استنتاج، NMS و ۵ لندمارک
│   │   ├── eye_crop.rs              # برش تراز‌شده با Roll (Affine Bilinear) در Rust خالص
│   │   ├── iris_landmark.rs         # استنتاج iris_landmark.onnx، کانتور ۷۱ نقطه و ۵ نقطه عنبیه
│   │   ├── ear.rs                   # محاسبهٔ EAR چپ/راست + کیفیت چشم
│   │   └── pipeline.rs              # ترکیب YuNet + Iris + استخراج GazeFeatures
│   │
│   ├── gaze/
│   │   ├── mod.rs
│   │   ├── calibration.rs           # ماشین حالت ۹ نقطه، Settle window، فیلتر پرت MAD
│   │   ├── mapper.rs                # حل دستگاه 8x8 Ridge Regression و پیش‌بینی نرمال‌شده
│   │   ├── smoother.rs              # One-Euro Filter، EMA انتخابی و Deadzone هیسترزیس
│   │   └── screen_bounds.rs         # تبدیل نرمال به مختصات فیزیکی مانیتور + Clamp
│   │
│   ├── control/
│   │   ├── mod.rs
│   │   ├── click_engine.rs          # ماشین حالت PreBlinkFreeze -> Armed -> Latch -> Cooldown
│   │   ├── cursor_controller.rs     # Win32 SendInput (حرکت مطلق + کلیک + dwExtraInfo)
│   │   └── worker_thread.rs         # نخ پردازش T3 (مالک انحصاری مدل، مپر و کلیک)
│   │
│   ├── overlay/
│   │   ├── mod.rs
│   │   ├── pixel_canvas.rs          # کشیدن کرسر پیکسلی، حلقهٔ شارژ پلک، بایت‌های Premultiplied BGRA
│   │   └── win32_layered.rs         # پنجرهٔ WS_EX_LAYERED | WS_EX_TRANSPARENT + UpdateLayeredWindow
│   │
│   └── ui/
│       ├── mod.rs
│       ├── theme.rs                 # پالت‌های رترو نئون، Rounding::ZERO، لود فونت پیکسلی و Nearest
│       ├── dither.rs                # ماتریس Bayer 4x4 و افکت دایتر پس‌زمینه/ترنزیشن
│       ├── tray.rs                  # آیکن سینی و منوی سریع (شامل toggle کلیک با پلک)
│       ├── hotkeys.rs               # ثبت و مدیریت global-hotkey
│       ├── calibration_wizard.rs    # پنجرهٔ تمام‌صفحهٔ ویزارد ۹ نقطه‌ای با فیدبک زنده
│       ├── settings_panel.rs        # ۵ تب تنظیمات (عمومی، کلیک، ظاهر، میان‌برها، درباره)
│       └── permission_modal.rs      # مودال خطای دوربین/مجوز + دکمهٔ ms-settings:privacy-webcam
│
└── tests/
    ├── fixtures/                    # نمونه‌های JSON/PNG مصنوعی برای تست بدون وب‌کم
    ├── calibration_ridge_tests.rs   # تست صحت ریاضی نگاشت ۹ نقطه‌ای و تحمل نویز
    ├── click_engine_tests.rs        # تست جلوگیری از کلیک رگباری، فریز پیش از پلک و Wink
    └── pipeline_smoke_tests.rs      # تست استنتاج مدل‌های ONNX روی تصاویر صورت نمونه
```
