# معماری اصلاح‌شده، خط لولهٔ بینایی ماشین و مدل ریاضی

این سند مشخصات فنی دقیق، نخ‌بندی (Threading)، معادلات ریاضی و قراردادهای سیستم‌عامل ویندوز ۱۰/۱۱ را برای پروژهٔ **Eye Follower** تعریف می‌کند.

---

## ۱. معماری نخ‌ها و جریان داده (Lock-Free / Single-Owner)

به‌جای قفل‌های `[[LOCK: model]]` و `[[LOCK: click_engine]]`، برنامه با **۴ نخ مشخص با مالکیت انحصاری** طراحی می‌شود تا هم مشکل `RPC_E_CHANGED_MODE` ویندوز حل شود و هم هیچ فریمی در صف انباشته نشود:

```mermaid
flowchart LR
    subgraph T1["Thread 1: UI & Shell (Main STA)"]
        UI["eframe / egui<br/>Settings & Calibration Wizard"]
        TRAY["tray-icon + global-hotkey"]
    end

    subgraph T2["Thread 2: Camera Capture (COM MTA)"]
        CAP["nokhwa (MediaFoundation)<br/>640x480 MJPEG -> RGB8"]
    end

    subgraph T3["Thread 3: CV + Gaze + Click Worker (Single Owner)"]
        YUN["YuNet ONNX<br/>Face + 5 Keypoints"]
        IRIS["MediaPipe Iris ONNX<br/>2x 64x64 Eye Crops"]
        MAP["Calibration & Ridge Mapper"]
        FILT["One-Euro Filter + Deadzone"]
        CLK["ClickEngine (PreBlinkFreeze + Latch)"]
        SEND["Win32 SendInput (DPI-Aware)"]
    end

    subgraph T4["Thread 4: Overlay Pump (Win32 Layered)"]
        OVL["UpdateLayeredWindow<br/>96x96 TopMost Click-Through"]
    end

    CAP -->|"LatestFrameSlot (cap=1, drop-oldest)"| YUN
    YUN -->|"roll-aligned crops"| IRIS
    IRIS -->|"EAR + iris_rel + head_pose"| MAP
    IRIS -->|"EAR stream"| CLK
    MAP --> FILT
    FILT -->|"pos + pre-blink freeze"| CLK
    FILT -->|"cursor_xy"| SEND
    CLK -->|"LeftDown/Up"| SEND
    FILT -->|"HUD state / pos"| OVL
    CLK -->|"blink charge %"| OVL
    UI -->|"ArcSwap / Command Channel"| T3
    TRAY -->|"Command Channel + ctx.request_repaint()"| T1
    T3 -->|"Telemetry / UI Event + ctx.request_repaint()"| T1
```

### مزایای کلیدی این توپولوژی
1. **ایزوله‌سازی کامل COM:** نخ `T2` صراحتاً `CoInitializeEx(None, COINIT_MULTITHREADED)` را پیش از مقداردهی `nokhwa` اجرا می‌کند و هرگز با نخ `STA` مربوط به `winit`/`eframe` تداخل ندارد.
2. **صفر تاخیر ناشی از صف (Zero Queue Lag):** بین `T2` و `T3` یک بافر ۱-اسلاتی (`LatestFrameSlot`: یا `Mutex<Option<FrameBuffer>>` + `Condvar` با جایگزینی فریم قبلی و استفادهٔ مجدد از بافر، یا کانال `bounded(1)` با `try_send` پس از تخلیه) قرار می‌گیرد؛ پس اگر CPU کند شود، فریم قدیمی دور ریخته می‌شود و نشانگر همیشه به **تازه‌ترین فریم** واکنش نشان می‌دهد.
3. **بدون Mutex روی مدل یا کلیک:** فقط `T3` مالک نشست‌های `ort::Session` و وضعیت `ClickEngine` است.
4. **به‌روزرسانی بدون قفل ضرایب:** وقتی کالیبراسیون یا تنظیمات تغییر کند، `T1` یک پیام `UpdateRuntimeConfig` / `UpdateCalibrationProfile` به `T3` می‌فرستد.

---

## ۲. خط لولهٔ بینایی ماشین (CPU-Only بدون OpenCV)

### مرحلهٔ ۱: آشکارسازی چهره و محور سر (`YuNet`)
- **مدل:** `face_detection_yunet_2023mar.onnx` (~۲۳۰ کیلوبایت).
- **ورودی:** تصویر RGB/BGR تغییراندازه‌داده‌شده به `320×240` (یا `640×480` با letterbox؛ توصیه: `320×240` با نگاشت مختصات خروجی به فضای `640×480` سرعت YuNet را ۳ تا ۴ برابر بیشتر می‌کند و روی لپ‌تاپ‌های ضعیف حدود ۳ تا ۶ میلی‌ثانیه طول می‌کشد!).
- **خروجی (انتخاب بزرگ‌ترین/مطمئن‌ترین چهره با امتیاز > `0.6`):**
  - باکس چهره `(bx, by, bw, bh)`
  - ۵ لندمارک کلیدی در مختصات تصویر `640×480`:
    - `P_re` = مرکز چشم راست (از دید دوربین سمت چپ تصویر)
    - `P_le` = مرکز چشم چپ (از دید دوربین سمت راست تصویر)
    - `P_nose` = نوک بینی
    - `P_rm`, `P_lm` = گوشه‌های دهان

### مرحلهٔ ۲: برش تراز‌شدهٔ چشم (Affine Roll-Aligned Crop)
در یک تابع خالص Rust با ایندکس‌گذاری مستقیم و اینترپولیشن Bilinear روی تصویر `640×480` (بدون هیچ وابستگی به OpenCV):
1. محاسبهٔ فاصلهٔ بین دو چشم و زاویهٔ چرخش سر (`Roll`):
   $$\Delta x = P_{le}.x - P_{re}.x, \quad \Delta y = P_{le}.y - P_{re}.y$$
   $$D_{\text{eye}} = \sqrt{\Delta x^2 + \Delta y^2}, \quad \theta = \text{atan2}(\Delta y, \Delta x)$$
2. اندازهٔ پنجرهٔ برش مربعی هر چشم (استاندارد MediaPipe Iris):
   $$S_{\text{crop}} \approx 1.8 \times \frac{D_{\text{eye}}}{2} \quad \text{(مثلاً } 0.9 \cdot D_{\text{eye}} \text{، با کف حداقل } 48\text{ px)}$$
   به‌عبارت دقیق‌تر هر ROI به شکل یک مربع با ضلع $W_{\text{roi}} \approx 0.9 \cdot D_{\text{eye}}$ به مرکز `P_re` و `P_le` و چرخش $-\theta$ به یک بافر `64×64×3` با مقادیر نرمال‌شده `[0.0, 1.0]` نمونه برداری می‌شود (چشم چپ/راست مطابق قرارداد آموزش مدل آینه می‌شود و مختصات خروجی به فضای اصلی `640×480` برگردانده می‌شود).

### مرحلهٔ ۳: استخراج کانتور پلک و عنبیه (`iris_landmark.onnx`)
- **مدل:** `iris_landmark.onnx` (حدود ۲.۶ MB در FP32؛ زمان اجرا حدود ۱.۵ تا ۳ ms به ازای هر چشم روی CPU).
- **خروجی به ازای هر چشم:**
  - **۷۱ لندمارک کانتور چشم و ابرو** (مختصات `(x, y, z)` در فضای `64×64`)
  - **۵ لندمارک عنبیه** (ایندکس `0`: مرکز دقیق ساب‌پیکسلی عنبیه + ۴ نقطهٔ محیط عنبیه)
- *(مسیر جایگزین / Fallback در فاز ۲)*: اگر در تست واقعی با وب‌کم‌های مختلف مشخص شد `face_landmark_with_attention.onnx` (۴۷۸ لندمارک روی برش کل چهره `192×192`) در نور کم پایدارتر از `iris_landmark.onnx` است، هر دو از پشت یک Trait مشترک (`LandmarkBackend`) قابل تعویض هستند.

### مرحلهٔ ۴: محاسبهٔ ویژگی‌های پلک (EAR) و نگاه (Gaze Feature)
1. **EAR (Eye Aspect Ratio) برای هر چشم:**
   از لندمارک‌های کانتور چشم ۶ نقطهٔ متناظر (گوشهٔ بیرونی `p1`، دو نقطهٔ پلک بالا `p2, p3`، گوشهٔ داخلی `p4`، دو نقطهٔ پلک پایین `p5, p6`) استخراج می‌شود:
   $$\text{EAR} = \frac{\|p_2 - p_6\| + \|p_3 - p_5\|}{2 \cdot \|p_1 - p_4\|}$$
   - در چشم باز معمولاً `EAR ≈ 0.25 – 0.36` است؛ در پلک بسته `EAR < 0.16 – 0.19` می‌شود.
   - **کالیبراسیون خودکار/پیشنهادی EAR:** در فاز ویزارد کالیبراسیون، چون کاربر با چشم باز به ۹ نقطه نگاه می‌کند، میانگین `EAR_open` ثبت می‌شود و آستانهٔ پیشنهادی می‌تواند به‌صورت تطبیقی (`0.62 * EAR_open`) یا دستی از تنظیمات تعیین شود!
2. **بردار نرمال‌شدهٔ عنبیه داخل کاسهٔ چشم (Head-Translation Invariant):**
   برای هر چشم:
   $$c_{\text{eye}} = \frac{p_1 + p_4}{2}, \quad w_{\text{eye}} = \|p_1 - p_4\|$$
   $$\mathbf{u}_{\text{eye}} = \left(\frac{\text{iris}_x - c_{\text{eye},x}}{w_{\text{eye}}}, \; \frac{\text{iris}_y - c_{\text{eye},y}}{w_{\text{eye}}}\right)$$
   میانگین دو چشم `(g_x, g_y)` = `0.5 * (u_L + u_R)` است (در چشم بسته یا چشمک تک‌چشم، وزن بیشتری به چشم باز داده می‌شود).
3. **پروکسی وضعیت سر (`h_x, h_y`):**
   نسبت موقعیت نوک بینی نسبت به مرکز بین دو چشم (نرمال‌شده با $D_{\text{eye}}$):
   $$h_x = \frac{P_{\text{nose}}.x - 0.5(P_{re}.x + P_{le}.x)}{D_{\text{eye}}}, \quad h_y = \frac{P_{\text{nose}}.y - 0.5(P_{re}.y + P_{le}.y)}{D_{\text{eye}}}$$
   وارد کردن `(h_x, h_y)` در رگرسیون، جبران طبیعی چرخش سر را بدون نیاز به حل سنگین 3D PnP فراهم می‌کند.

---

## ۳. ریاضیات کالیبراسیون ۹ نقطه‌ای و نگاشت نگاه

### الف) نمونه‌برداری با کیفیت روی هر نقطه از ۹ نقطه
- شبکهٔ ۹ نقطه‌ای روی نقاط $(10\%, 50\%, 90\%) \times (10\%, 50\%, 90\%)$ صفحه (حاشیهٔ ۱۰ درصدی تا تارگت در گوشهٔ تیرهٔ مانیتور مخفی نشود).
- برای هر نقطه:
  1. **۴۰۰ میلی‌ثانیه تأخیر تثبیت (Settle Window):** چشم برای پرش و قفل شدن روی تارگت جدید زمان نیاز دارد؛ فریم‌های این بازه دور ریخته می‌شوند.
  2. **ثبت ۲۵ فریم معتبر** (فریم‌هایی که چهره پیدا شده و هر دو چشم بازند: `EAR > ear_threshold + 0.04`).
  3. **حذف نقاط پرت (Outlier Rejection) با MAD (Median Absolute Deviation):**
     فریم‌هایی که فاصلهٔ بردار نگاهشان از میانهٔ خوشه بیش از `2.5 * MAD` باشد حذف شده و میانه/میانگین بریده‌شده به‌عنوان بردار نمایندهٔ آن نقطه ذخیره می‌شود.

### ب) حل معادله با رگرسیون چندجمله‌ای منظم‌شده (Ridge Regression)
بردار ویژگی ۸ بعدی:
$$\phi = [1, \; g_x, \; g_y, \; g_x^2, \; g_x g_y, \; g_y^2, \; h_x, \; h_y]^T \in \mathbb{R}^8$$
خروجی هدف در مختصات نرمال‌شدهٔ صفحه $[0, 1] \times [0, 1]$ (مستقل از رزولوشن!):
- از آنجایی که ۹ نقطه داریم و ۸ پارامتر، رگرسیون معمولی بسیار حساس به نویز است؛ لذا از **Ridge Regression** استفاده می‌کنیم (به ستون بایاس `1` جریمه اعمال نمی‌شود، $\Lambda = \text{diag}(0, \lambda, \lambda, \dots, \lambda)$):
$$\mathbf{w}_x = (\Phi^T \Phi + \Lambda)^{-1} \Phi^T \mathbf{Y}_x, \quad \mathbf{w}_y = (\Phi^T \Phi + \Lambda)^{-1} \Phi^T \mathbf{Y}_y$$
- **مزیت:** حل یک دستگاه `8×8` با حذف گاوسی یا تجزیهٔ Cholesky در چند میکروثانیه در Rust خالص انجام می‌شود؛ بدون نیاز به کتابخانهٔ سنگین!
- **امتیاز کیفیت کالیبراسیون (`quality_score`):** با محاسبهٔ خطای RMS پیش‌بینی روی ۹ نقطه (یا Leave-One-Out CV برای جلوگیری از خوش‌بینی بیش‌ازحد) به پیکسل تبدیل شده و نمرهٔ `0..100` تولید می‌شود. اگر خطا از آستانهٔ مجاز بیشتر باشد، ویزارد فقط نقاط ضعیف را تکرار یا پیشنهاد کالیبراسیون مجدد می‌دهد.

---

## ۴. هموارسازی تطبیقی (`One-Euro Filter`) و Deadzone

برای حل هم‌زمان **لرزش در توقف (Fixation)** و **تأخیر در پرش نگاه (Saccade)**:

1. **فیلتر `1€` برای هر محور `x` و `y`:**
   - نرخ تغییر خام: $\dot{x}_t = \frac{x_t - x_{t-1}}{\Delta t}$
   - هموارسازی مشتق: $\hat{\dot{x}}_t = \text{LPF}(\dot{x}_t, \alpha(f_{d\text{-cutoff}}, \Delta t))$
   - فرکانس قطع پویا: $f_c = f_{\min} + \beta \cdot |\hat{\dot{x}}_t|$
   - خروجی نهایی: $\hat{x}_t = \text{LPF}(x_t, \alpha(f_c, \Delta t))$
   - مقادیر شروع پیشنهادی برای ردیابی نگاه: `min_cutoff = 0.8 Hz`, `beta = 0.015`, `d_cutoff = 1.0 Hz`.
2. **هیسترزیس Deadzone:**
   اگر فاصلهٔ اقلیدسی خروجی جدید از آخرین موقعیت ارسال‌شده به `SendInput` کمتر از `deadzone_px` (مثلاً `4.0` پیکسل فیزیکی) باشد و سرعت پایین باشد، موقعیت خروجی ثابت نگه داشته می‌شود تا آیکن‌های کوچک زیر کرسر نلرزند.

---

## ۵. ماشین حالت ضدباگ `ClickEngine` و فریز پیش از پلک

```mermaid
stateDiagram-v2
    [*] --> Disabled : blink_click_enabled == false
    Disabled --> Open : enabled
    Open --> PreBlinkFreeze : d(EAR)/dt < -drop_thresh OR EAR < pre_thresh
    PreBlinkFreeze --> Open : EAR recovers without closing
    PreBlinkFreeze --> Armed : EAR < ear_threshold (eyes closed)
    Armed --> Open : EAR > open_thresh (blink < hold_ms, natural blink)
    Armed --> Dispatched : closed_duration >= blink_hold_ms
    Dispatched --> WaitForReopen : SendInput LeftClick at frozen_xy
    Armed --> RestTimeout : closed_duration > max_hold_ms (1200ms)
    WaitForReopen --> Cooldown : EAR > open_thresh for 2 frames
    RestTimeout --> Cooldown : EAR > open_thresh for 2 frames
    Cooldown --> Open : elapsed >= cooldown_ms (400ms)
```

### مکانیزم فریز پیش از پلک (`PreBlinkFreeze`)
- نخ `T3` یک **بافر حلقوی (Ring Buffer)** با طول `10` فریم از `(timestamp, smooth_cursor_xy, ear)` نگه می‌دارد.
- به‌محض ورود به `PreBlinkFreeze` (افت سریع `EAR`)، حرکت `SendInput` متوقف شده و مختصات **پایدارترین فریم حدود `100–140ms` قبل** به‌عنوان `frozen_xy` ثبت می‌شود.
- وقتی `Dispatched` رخ دهد، کلیک دقیقاً در `frozen_xy` ارسال می‌شود (جلوگیری کامل از جهش رو به پایین کرسر ناشی از افتادن پلک روی مردمک).

---

## ۶. قراردادهای حیاتی ویندوز ۱۰/۱۱

1. **DPI Awareness v2:**
   فایل `app.manifest` (درج‌شده با `build.rs` / `winres`) + فراخوانی `SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)` در خط اول `main()`.
2. **`SendInput` مختصات دقیق:**
   - محاسبهٔ مرزهای مانیتور اصلی (نسخهٔ ۱: مانیتور اصلی؛ قابل گسترش به Virtual Desktop با `SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN`).
   - فرمول تبدیل مختصات فیزیکی $(x, y)$ به بازهٔ `[0, 65535]`:
     $$\text{norm}_x = \left\lfloor \frac{(x - v_x) \cdot 65535}{\max(1, v_w - 1)} \right\rfloor, \quad \text{norm}_y = \left\lfloor \frac{(y - v_y) \cdot 65535}{\max(1, v_h - 1)} \right\rfloor$$
   - پر کردن `dwExtraInfo` با یک Magic Constant (مثلاً `0x4559_4546`) برای تفکیک رویدادهای ارسالی برنامه.
3. **اورلی شفاف بدون دزدیدن فوکوس (`UpdateLayeredWindow`):**
   - پنجرهٔ سبک `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE` و `WS_POPUP`.
   - رسم پیکسلی (کرسر/رتیکل + حلقهٔ شارژ پلک + بج کوتاه «PAUSED» / «NO FACE») در یک بافر حافظهٔ `u32` (فرمت `BGRA` با **Pre-multiplied Alpha** الزامی برای `AC_SRC_ALPHA`) و ارسال با `UpdateLayeredWindow`.
4. **دسترسی حریم خصوصی دوربین (Windows Privacy):**
   - اگر `nokhwa` خطای دسترسی (`AccessDenied`) بدهد یا فریم سیاه/خالی برگرداند، دکمهٔ مستقیم بازکردن تنظیمات ویندوز با `ShellExecuteW` روی `ms-settings:privacy-webcam` در UI نمایش داده می‌شود.
5. **تک‌نمونه‌ای (Single Instance) و بازیابی دوربین:**
   - ایجاد `CreateMutexW` با نام `Local\EyeFollower_SingleInstance_v1`؛ در صورت وجود نمونهٔ قبلی، ارسال پیام ویندوزی برای نمایش پنجرهٔ تنظیمات یا پیام خطا و خروج.
   - اگر فریم دوربین بیش از `1500ms` متوقف شد (Sleep/Wake یا قطع USB)، نخ `T2` جریان را بسته و با الگوریتم Backoff (`0.5s -> 1s -> 2s -> 5s`) دوباره باز می‌کند.
