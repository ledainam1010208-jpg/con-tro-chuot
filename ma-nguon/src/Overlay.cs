using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Forms;

namespace MeoConTro
{
    /// <summary>Cửa sổ trong suốt nhỏ chứa mèo: luôn nổi, bấm xuyên, không nhận focus, không hiện ở Alt+Tab.</summary>
    sealed class Overlay : Form
    {
        readonly Brain brain = new Brain(Environment.TickCount);
        readonly Renderer ren = new Renderer();
        readonly Stopwatch clock = Stopwatch.StartNew();
        readonly AutoResetEvent wake = new AutoResetEvent(false);
        readonly Thread pacer;
        readonly IntPtr arrow = Native.LoadCursor(IntPtr.Zero, new IntPtr(Native.IDC_ARROW));
        readonly IntPtr ibeam = Native.LoadCursor(IntPtr.Zero, new IntPtr(Native.IDC_IBEAM)), cross = Native.LoadCursor(IntPtr.Zero, new IntPtr(Native.IDC_CROSS));
        static readonly int RestoreMsg = Native.RegisterWindowMessage("MeoConTro.Restore");

        readonly Surface surface = new Surface();
        readonly Trail trail = new Trail();
        PrintWindows prints;
        readonly Touchpad touchpad = new Touchpad(); byte[] packet = new byte[256];
        int pending; volatile bool active = true, quit, paused;
        double last, lastTop; bool shown, down, woken; int clicks, wheel, dpi = 96;
        IntPtr monitor;

        volatile bool redraw;
        public Skin Skin { set { brain.Skin = value; Redraw(); } }
        /// <summary>Vẽ lại ngay cả khi con vật đang ngồi yên (vừa đổi con hoặc đổi cỡ).</summary>
        public void Redraw() { redraw = true; wake.Set(); }

        public double SizeFactor = 1;
        public bool Prints = true, Sound = true;
        /// <summary>DPI hoặc bộ con trỏ hệ thống vừa đổi, cần tạo lại chấm.</summary>
        public event Action CursorStale;
        public event Action RestoreRequested;
        public double Hpx { get { return Config.HeightDip * SizeFactor * dpi / 96.0; } }

        public Overlay()
        {
            FormBorderStyle = FormBorderStyle.None; ShowInTaskbar = false; StartPosition = FormStartPosition.Manual; Text = "Con vật theo con trỏ";
            Size = new System.Drawing.Size(1, 1);
            pacer = new Thread(Pace) { IsBackground = true, Name = "Nhịp khung hình" };
        }

        public const int ClickThrough = Native.WS_EX_LAYERED | Native.WS_EX_TRANSPARENT | Native.WS_EX_NOACTIVATE | Native.WS_EX_TOOLWINDOW | Native.WS_EX_TOPMOST;

        protected override bool ShowWithoutActivation { get { return true; } }
        protected override CreateParams CreateParams
        {
            get
            {
                var p = base.CreateParams;
                p.Style = Native.WS_POPUP;
                p.ExStyle = ClickThrough;
                return p;
            }
        }

        protected override void OnHandleCreated(EventArgs e)
        {
            base.OnHandleCreated(e);
            // Chỉ lắng nghe chuột và touchpad, kể cả khi ứng dụng khác đang dùng; không chặn hay sửa sự kiện gốc.
            var d = new[] { new Native.RAWINPUTDEVICE { Page = 1, Usage = 2, Flags = 0x100, Target = Handle }, new Native.RAWINPUTDEVICE { Page = 0x0D, Usage = 5, Flags = 0x100, Target = Handle } };
            if (!Native.RegisterRawInputDevices(d, d.Length, Marshal.SizeOf(typeof(Native.RAWINPUTDEVICE)))) throw new System.ComponentModel.Win32Exception();
            prints = new PrintWindows(trail.Prints.Length);
            FindMonitor();
            pacer.Start();
        }

        public bool Paused
        {
            get { return paused; }
            set { paused = value; if (value) { HideCat(); trail.Clear(); prints.Show(trail, Handle); } else { last = clock.Elapsed.TotalSeconds; clicks = wheel = 0; active = true; wake.Set(); } }
        }

        void HideCat() { if (shown) { shown = false; Native.SetWindowPos(Handle, IntPtr.Zero, 0, 0, 0, 0, 0x1 | 0x2 | 0x4 | 0x10 | 0x80); } }

        /// <summary>Nhịp theo màn hình khi có chuyển động, chậm lại còn 10 lần/giây khi mèo ngồi yên.</summary>
        void Pace()
        {
            var w = new Stopwatch(); var frame = Stopwatch.StartNew();
            while (!quit)
            {
                if (active && !paused)
                {
                    w.Restart();
                    if (Native.DwmFlush() != 0 || w.Elapsed.TotalMilliseconds < 2) Thread.Sleep(8);   // màn hình tắt thì DwmFlush trả về ngay
                    if (frame.Elapsed.TotalMilliseconds < 9.5) continue;    // màn hình trên 100 Hz: vẽ cách nhịp cho nhẹ máy
                    frame.Restart();
                }
                else wake.WaitOne(paused ? 1000 : 100);
                if (!quit && !paused && Interlocked.Exchange(ref pending, 1) == 0) Native.PostMessage(Handle, Native.WM_APP_TICK, IntPtr.Zero, IntPtr.Zero);
            }
        }

        protected override void WndProc(ref Message m)
        {
            switch (m.Msg)
            {
                case Native.WM_INPUT: OnRaw(m.LParam); break;        // vẫn chuyển cho DefWindowProc để hệ thống dọn dữ liệu
                case Native.WM_APP_TICK: Interlocked.Exchange(ref pending, 0); if (!paused) Tick(); return;
                case Native.WM_NCHITTEST: m.Result = new IntPtr(-1); return;
                case Native.WM_DISPLAYCHANGE: monitor = IntPtr.Zero; Raise(CursorStale); break;
                case Native.WM_SETTINGCHANGE: if (m.WParam.ToInt64() == Native.SPI_SETCURSORS) Raise(CursorStale); break;
            }
            if (m.Msg == RestoreMsg && RestoreMsg != 0) { Raise(RestoreRequested); return; }
            base.WndProc(ref m);
        }

        void Raise(Action a) { if (a != null) BeginInvoke(a); }

        void OnRaw(IntPtr handle)
        {
            Native.RAWINPUT r; int size = 0, small = Marshal.SizeOf(typeof(Native.RAWINPUT));
            Native.GetRawInputData(handle, 0x10000003, null, ref size, 24);
            if (size > small) { OnTouchpad(handle, size); return; }        // gói touchpad dài hơn gói chuột
            if (Native.GetRawInputData(handle, 0x10000003, out r, ref small, 24) <= 0 || r.Type != 0) return;
            bool swapped = Native.GetSystemMetrics(23) != 0;         // người thuận tay trái đổi nút
            int press = swapped ? 4 : 1, release = swapped ? 8 : 2;
            if ((r.ButtonFlags & press) != 0) { down = true; clicks++; if (Sound && !paused) Speaker.Cry(brain.Skin); }
            if ((r.ButtonFlags & release) != 0) down = false;
            if ((r.ButtonFlags & 0x400) != 0) wheel += r.ButtonData;
            if (!active) { active = woken = true; wake.Set(); }
        }

        void OnTouchpad(IntPtr handle, int size)
        {
            if (packet.Length < size) packet = new byte[size];
            if (Native.GetRawInputData(handle, 0x10000003, packet, ref size, 24) <= 0 || BitConverter.ToInt32(packet, 0) != 2) return;
            int ticks = touchpad.Read(packet);
            if (ticks == 0) return;
            wheel += ticks;
            if (!active) { active = woken = true; wake.Set(); }
        }

        void FindMonitor()
        {
            Native.POINT p = CursorPos(); monitor = Native.MonitorFromPoint(p, 2);
            int x, y; if (Native.GetDpiForMonitor(monitor, 0, out x, out y) == 0) dpi = x;
        }

        static Native.POINT CursorPos()
        {
            var ci = new Native.CURSORINFO { Size = Marshal.SizeOf(typeof(Native.CURSORINFO)) };
            Native.GetCursorInfo(ref ci); return ci.Pos;
        }

        void Tick()
        {
            double now = clock.Elapsed.TotalSeconds, dt = woken ? 0.016 : now - last;   // vừa bị chuột đánh thức: quãng nghỉ trước đó không phải là chuyển động
            last = now; woken = false;

            var ci = new Native.CURSORINFO { Size = Marshal.SizeOf(typeof(Native.CURSORINFO)) };
            // Màn hình bảo mật (UAC, khóa máy): không đọc được con trỏ thì ẩn mèo.
            bool visible = Native.GetCursorInfo(ref ci) && ci.Flags == Native.CURSOR_SHOWING;

            IntPtr mon = Native.MonitorFromPoint(ci.Pos, 2);
            if (mon != monitor)
            {
                monitor = mon; int x, y;
                if (Native.GetDpiForMonitor(mon, 0, out x, out y) == 0 && x != dpi) { dpi = x; Raise(CursorStale); }
            }
            var mi = new Native.MONITORINFO { Size = Marshal.SizeOf(typeof(Native.MONITORINFO)) };
            if (!Native.GetMonitorInfo(mon, ref mi)) { monitor = IntPtr.Zero; return; }

            // Lỡ sự kiện nhả nút (ví dụ khi màn hình UAC hiện lên) thì không vỗ mãi.
            if (down && clicks == 0 && Native.GetAsyncKeyState(Native.GetSystemMetrics(23) != 0 ? 2 : 1) >= 0) down = false;

            double h = Hpx;
            var input = new Input
            {
                X = ci.Pos.X + 0.5, Y = ci.Pos.Y + 0.5, H = h, Dip = dpi / 96.0 * SizeFactor, DragPx = Math.Max(2, Native.GetSystemMetrics(68)),
                L = mi.Monitor.L, T = mi.Monitor.T, R = mi.Monitor.R, B = mi.Monitor.B,
                Down = down, Clicks = clicks, Wheel = Math.Sign(wheel),
                Hide = !visible || ci.Cursor == ibeam || ci.Cursor == cross
            };
            clicks = wheel = 0;
            bool wasActive = brain.Active;
            brain.Step(dt, ref input);

            bool draw = brain.Alpha > 0 && (brain.Active || wasActive || !shown || redraw);   // đứng yên hẳn: hình cũ vẫn đúng
            if (draw)
            {
                redraw = false;
                Rig.Draw(ren, ref brain.Pose, h);
                Present(now);
            }
            else if (brain.Alpha <= 0) HideCat();

            trail.Step(dt, brain, ren, h, draw && Prints);
            prints.Show(trail, Handle);
            active = brain.Active || trail.Any;
        }

        void Present(double now)
        {
            surface.Put(Handle, ren.Pixels, ren.Size, brain.CenterX, brain.CenterY, (byte)(brain.Alpha * 255));
            if (!shown || now - lastTop > 0.5)
            {
                lastTop = now; shown = true;                         // giữ trên cùng, không lấy focus
                Native.SetWindowPos(Handle, Native.HWND_TOPMOST, 0, 0, 0, 0, 0x1 | 0x2 | 0x10 | 0x40);
            }
        }

        protected override void Dispose(bool disposing)
        {
            quit = true; wake.Set();
            if (pacer.IsAlive) pacer.Join(500);
            surface.Dispose();
            if (prints != null) prints.Dispose();
            base.Dispose(disposing);
        }
    }
}
