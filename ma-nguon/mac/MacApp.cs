using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using static MeoConTro.Objc;

namespace MeoConTro
{
    /// <summary>
    /// Ứng dụng macOS: một cửa sổ trong suốt bấm xuyên phủ màn hình đang có con trỏ, mỗi hình là một CALayer.
    /// Chỉ hỏi vị trí chuột và bộ đếm sự kiện nên không cần quyền Trợ năng.
    /// </summary>
    static unsafe class MacApp
    {
        const double Fast = 1 / 60.0, Slow = 1 / 20.0;
        /// <summary>Luôn vẽ gấp đôi điểm ảnh (Retina). Màn ngoài 1x được macOS thu nhỏ, nhờ vậy tọa độ không nhảy khi qua màn hình khác.</summary>
        const double scale = 2;
        public static readonly int[] Sizes = { 75, 100, 125, 150, 175, 200 };
        public static readonly string Home = Environment.GetEnvironmentVariable("HOME") ?? "/tmp";
        static readonly string SettingsFile = Path.Combine(Home, "Library/Application Support/ConTroChuot/cai-dat.txt"), LogFile = Path.Combine(Home, "Library/Logs/ConTroChuot.log");

        static readonly Brain brain = new Brain(Environment.TickCount);
        static readonly Renderer ren = new Renderer();
        static readonly Trail trail = new Trail();
        static readonly Stopwatch clock = Stopwatch.StartNew();

        static IntPtr window, catLayer, dotLayer, timer, status, transaction, commonModes;   // chỉ tạo sau khi AppKit đã nạp
        static IntPtr[] printLayers; static int[] printLevel;
        static readonly List<IntPtr> skinItems = new List<IntPtr>(), sizeItems = new List<IntPtr>();
        static IntPtr pauseItem, dotItem, printsItem, soundItem, voice;

        static uint display = uint.MaxValue; static CGRect screen; static double rate;
        static int frame; static bool text, showPanel, catShown, redraw = true; static double dotSize;
        static double last; static uint clicks, wheels; static CGPoint seen;
        static int scrollSign = -1;     // chiều cuộn gần nhất; nếu macOS không cho theo dõi thì coi như cuộn xuống

        public static IntPtr Handler { get; private set; }
        public static Skin Skin { get { return brain.Skin; } }
        public static int Size { get; private set; } = 100;
        public static bool Prints { get; private set; } = true;
        public static bool Sound { get; private set; } = true;
        public static bool Dot { get; private set; }
        public static bool Paused { get; private set; }
        /// <summary>Lời giải thích khi một lựa chọn không áp dụng được; null khi mọi thứ ổn.</summary>
        public static string Problem { get; private set; }

        public static void Log(string what)
        {
            try { Directory.CreateDirectory(Path.GetDirectoryName(LogFile)); File.AppendAllText(LogFile, DateTime.Now.ToString("s") + " " + what + "\n"); }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
        }

        /// <summary>show: mở cửa sổ điều khiển ngay; false khi macOS tự chạy ứng dụng lúc đăng nhập.</summary>
        public static void Run(bool show)
        {
            showPanel = show;
            NativeLibrary.Load("/System/Library/Frameworks/AppKit.framework/AppKit");
            NativeLibrary.Load("/System/Library/Frameworks/QuartzCore.framework/QuartzCore");
            IntPtr pool = objc_autoreleasePoolPush();
            LoadSettings();

            IntPtr app = Send(Class("NSApplication"), Sel("sharedApplication"));
            Send(app, Sel("setActivationPolicy:"), 1);                 // chỉ có biểu tượng trên thanh menu, không có ở Dock

            IntPtr cls = objc_allocateClassPair(Class("NSObject"), "ConTroChuotHandler", 0);
            class_addMethod(cls, Sel("tick:"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, IntPtr, void>)&OnTick, "v@:@");
            class_addMethod(cls, Sel("menu:"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, IntPtr, void>)&OnMenu, "v@:@");
            class_addMethod(cls, Sel("size:"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, IntPtr, void>)&OnSize, "v@:@");
            class_addMethod(cls, Sel("panel:"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, IntPtr, void>)&OnPanel, "v@:@");
            class_addMethod(cls, Sel("applicationDidFinishLaunching:"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, IntPtr, void>)&OnLaunched, "v@:@");
            class_addMethod(cls, Sel("applicationShouldHandleReopen:hasVisibleWindows:"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, IntPtr, byte, byte>)&OnReopen, "B@:@B");
            objc_registerClassPair(cls);
            Handler = New("ConTroChuotHandler"); Send(app, Sel("setDelegate:"), Handler);
            transaction = Class("CATransaction"); commonModes = Str("kCFRunLoopCommonModes");

            BuildWindow();
            BuildMenu();
            BuildShortcuts(app);
            KeepAwake();
            if (Startup.Enabled) Startup.Set(true);                    // ứng dụng có thể đã được dời chỗ
            WatchScroll();
            clicks = CGEventSourceCounterForEventType(0, 1); wheels = CGEventSourceCounterForEventType(0, 22);
            SetRate(Fast);
            Log("đã chạy, " + Environment.OSVersion + ", " + RuntimeInformation.ProcessArchitecture);

            objc_autoreleasePoolPop(pool);
            Send(app, Sel("run"));
        }

        // ---------- Cửa sổ và lớp hình ----------

        static void BuildWindow()
        {
            screen = CGDisplayBounds(CGMainDisplayID());
            window = SendWindow(Send(Class("NSWindow"), Sel("alloc")), Sel("initWithContentRect:styleMask:backing:defer:"), Cocoa(screen), 0, 2, 0);
            SendBool(window, Sel("setReleasedWhenClosed:"), 0);
            SendBool(window, Sel("setOpaque:"), 0);
            Send(window, Sel("setBackgroundColor:"), Send(Class("NSColor"), Sel("clearColor")));
            SendBool(window, Sel("setHasShadow:"), 0);
            SendBool(window, Sel("setIgnoresMouseEvents:"), 1);         // bấm xuyên hoàn toàn
            SendBool(window, Sel("setCanHide:"), 0);
            Send(window, Sel("setLevel:"), 102);                       // trên thanh menu, Dock và menu bật lên
            Send(window, Sel("setCollectionBehavior:"), 1 | 16 | 64 | 256);   // mọi Space, đứng yên, không vào vòng Cmd-`, hiện cả khi toàn màn hình

            IntPtr view = Send(window, Sel("contentView")), root = New("CALayer");
            Send(view, Sel("setLayer:"), root);
            SendBool(view, Sel("setWantsLayer:"), 1);
            printLayers = new IntPtr[trail.Prints.Length]; printLevel = new int[printLayers.Length];
            for (int i = 0; i < printLayers.Length; i++) printLayers[i] = AddLayer(root);
            catLayer = AddLayer(root); dotLayer = AddLayer(root);       // thêm sau thì nằm trên
            Send(window, Sel("orderFrontRegardless"));
        }

        public static IntPtr AddLayer(IntPtr root) { IntPtr l = New("CALayer"); SendBool(l, Sel("setHidden:"), 1); Send(root, Sel("addSublayer:"), l); return l; }

        /// <summary>CoreGraphics tính Y từ trên xuống, Cocoa tính từ dưới lên theo màn hình chính.</summary>
        static CGRect Cocoa(CGRect r) { return new CGRect(r.X, CGDisplayBounds(CGMainDisplayID()).H - r.Y - r.H, r.W, r.H); }

        /// <summary>Đặt hình vuông side pixel có tâm tại (x, y) pixel; canh đúng ô pixel để không nhòe.</summary>
        static void Place(IntPtr layer, int side, double x, double y)
        {
            double left = Math.Round(x - side / 2.0) / scale - screen.X, top = Math.Round(y - side / 2.0) / scale - screen.Y, s = side / scale;
            SendRect(layer, Sel("setFrame:"), new CGRect(left, screen.H - top - s, s, s));
        }

        public static void SetImage(IntPtr layer, int[] pixels, int side) { IntPtr img = Image(pixels, side); Send(layer, Sel("setContents:"), img); CGImageRelease(img); }
        public static void Hide(IntPtr layer, bool hide) { SendBool(layer, Sel("setHidden:"), (byte)(hide ? 1 : 0)); }

        static void FollowDisplay(CGPoint p)
        {
            uint id, n;
            if (CGGetDisplaysWithPoint(p, 1, out id, out n) != 0 || n == 0) return;
            if (id == display && frame % 60 != 0) return;              // độ phân giải có thể đổi: xem lại mỗi giây
            CGRect r = CGDisplayBounds(id);
            if (id == display && r.X == screen.X && r.Y == screen.Y && r.W == screen.W && r.H == screen.H) return;
            display = id; screen = r;
            trail.Clear();
            SendRectBool(window, Sel("setFrame:display:"), Cocoa(r), 1);
        }

        // ---------- Mỗi khung hình ----------

        static void SetRate(double every)
        {
            if (rate == every) return;
            rate = every;
            if (timer != IntPtr.Zero) Send(timer, Sel("invalidate"));
            timer = Every(every, "tick:");
        }

        public static IntPtr Every(double seconds, string action)
        {
            IntPtr t = SendTimer(Class("NSTimer"), Sel("timerWithTimeInterval:target:selector:userInfo:repeats:"), seconds, Handler, Sel(action), IntPtr.Zero, 1);
            Send(Send(Class("NSRunLoop"), Sel("mainRunLoop")), Sel("addTimer:forMode:"), t, commonModes);       // chạy cả khi menu đang mở
            return t;
        }

        /// <summary>begin hoặc commit một lượt đổi lớp hình, không để macOS tự thêm hiệu ứng chuyển.</summary>
        public static void Transaction(string step)
        {
            Send(transaction, Sel(step));
            if (step == "begin") SendBool(transaction, Sel("setDisableActions:"), 1);
        }

        [UnmanagedCallersOnly] static void OnTick(IntPtr self, IntPtr sel, IntPtr t) { Guard(Tick); }
        [UnmanagedCallersOnly] static void OnMenu(IntPtr self, IntPtr sel, IntPtr item) { IntPtr i = item; Guard(() => Choose((int)Send(i, Sel("tag")))); }
        [UnmanagedCallersOnly] static void OnSize(IntPtr self, IntPtr sel, IntPtr slider) { IntPtr s = slider; Guard(() => { int v = (int)Math.Round(GetDouble(s, Sel("doubleValue"))); if (v != Size) Choose(SizeBase + v); }); }
        [UnmanagedCallersOnly] static void OnPanel(IntPtr self, IntPtr sel, IntPtr t) { Guard(Panel.Tick); }
        [UnmanagedCallersOnly] static void OnLaunched(IntPtr self, IntPtr sel, IntPtr note) { if (showPanel) Guard(Panel.Show); }
        [UnmanagedCallersOnly] static byte OnReopen(IntPtr self, IntPtr sel, IntPtr app, byte visible) { Guard(Panel.Show); return 0; }

        static int failures;
        public static void Guard(Action a)
        {
            IntPtr pool = objc_autoreleasePoolPush();
            try { a(); }
            catch (Exception e)
            {
                // Lỗi không được lọt ra ngoài Objective-C. Hỏng liên tục thì trả con trỏ và dừng hẳn.
                Log(e.ToString());
                if (++failures > 20) { HiddenCursor.Show(); Environment.Exit(1); }
            }
            finally { objc_autoreleasePoolPop(pool); }
        }

        static void Tick()
        {
            if (Paused) return;
            frame++;
            double now = clock.Elapsed.TotalSeconds, dt = rate == Slow ? Math.Min(now - last, 0.05) : now - last;
            last = now;

            IntPtr e = CGEventCreate(IntPtr.Zero); CGPoint p = CGEventGetLocation(e); CFRelease(e);
            FollowDisplay(p);
            uint c = CGEventSourceCounterForEventType(0, 1), w = CGEventSourceCounterForEventType(0, 22);
            bool down = CGEventSourceButtonState(0, 0) != 0, touched = p.X != seen.X || p.Y != seen.Y || c != clicks || w != wheels || down;
            seen = p;
            if (touched || frame % 6 == 0) text = CursorIsText();

            const double px = scale; double h = Config.HeightDip * Size / 100.0 * px;
            var m = new Input
            {
                X = p.X * px, Y = p.Y * px, H = h, Dip = px * Size / 100.0, DragPx = 4 * px,
                L = screen.X * px, T = screen.Y * px, R = (screen.X + screen.W) * px, B = (screen.Y + screen.H) * px,
                Down = down, Clicks = (int)Math.Min(2, c - clicks), Wheel = w != wheels ? scrollSign : 0, Hide = text
            };
            clicks = c; wheels = w;
            if (m.Clicks > 0 && Sound) Cry();

            bool was = brain.Active;
            brain.Step(dt, ref m);

            Transaction("begin");
            bool draw = brain.Alpha > 0 && (brain.Active || was || !catShown || redraw);
            if (draw)
            {
                redraw = false;
                Rig.Draw(ren, ref brain.Pose, h);
                SetImage(catLayer, ren.Pixels, ren.Size);
                Place(catLayer, ren.Size, brain.CenterX, brain.CenterY);
                SendFloat(catLayer, Sel("setOpacity:"), (float)brain.Alpha);
            }
            if (catShown != brain.Alpha > 0) { catShown = !catShown; Hide(catLayer, !catShown); }
            trail.Step(dt, brain, ren, h, draw && Prints);
            ShowPrints();
            ShowDot(m.X, m.Y, h);
            Transaction("commit");

            // Chế độ chấm luôn chạy nhanh để chấm bám sát tay; còn lại nghỉ thì giảm nhịp cho đỡ tốn pin.
            SetRate(Dot || touched || brain.Active || trail.Any ? Fast : Slow);
        }

        static Task crying = Task.CompletedTask;

        /// <summary>
        /// Tiếng mới cắt tiếng cũ, nên bấm nhanh thì con vật kêu dồn chứ không chồng tiếng. Lệnh phát của macOS mất 20-60 ms (lần đầu gần 200 ms),
        /// nên làm lần lượt ở luồng khác để con vật không khựng đúng lúc vỗ.
        /// </summary>
        static void Cry()
        {
            byte[] wav = Voice.Call(brain.Skin); IntPtr data;
            fixed (byte* p = wav) data = Send(Send(Class("NSData"), Sel("alloc")), Sel("initWithBytes:length:"), (IntPtr)p, wav.Length);
            crying = crying.ContinueWith(_ => Guard(() =>
            {
                if (voice != IntPtr.Zero) { Send(voice, Sel("stop")); Send(voice, Sel("release")); }
                voice = Send(Send(Class("NSSound"), Sel("alloc")), Sel("initWithData:"), data);
                Send(data, Sel("release"));
                if (voice != IntPtr.Zero) Send(voice, Sel("play"));
            }));
        }

        static void ShowPrints()
        {
            for (int i = 0; i < printLayers.Length; i++)
            {
                Print q = trail.Prints[i];
                if (q.Fresh) { q.Fresh = false; SetImage(printLayers[i], q.Pixels, q.Size); Place(printLayers[i], q.Size, q.X, q.Y); }
                else if (q.Level == printLevel[i]) continue;
                printLevel[i] = q.Level;
                Hide(printLayers[i], q.Level == 0);
                SendFloat(printLayers[i], Sel("setOpacity:"), (float)q.Level / Print.Levels);
            }
        }

        static void ShowDot(double x, double y, double h)
        {
            bool want = Dot && !text && !Paused;
            if (want && !HiddenCursor.Hide())
            {
                Log("macOS không cho ẩn con trỏ, giữ con trỏ gốc");
                Dot = want = false; Problem = "macOS không cho đổi con trỏ. Con trỏ cũ được giữ nguyên.";
                Changed(); SaveSettings();
            }
            if (!want) HiddenCursor.Show();
            Hide(dotLayer, !want);
            if (!want) return;
            double d = h * Config.DotDiameter; int side = (int)Math.Ceiling(d) + 6; side += side & 1;
            if (dotSize != d) { dotSize = d; SetImage(dotLayer, DotPixels(side, d), side); }
            Place(dotLayer, side, x, y);
        }

        /// <summary>Chấm đen viền sáng mảnh.</summary>
        static int[] DotPixels(int side, double d)
        {
            var px = new int[side * side]; const int S = 8; double r = d / 2, rim = r + Math.Max(0.8, d * 0.10), mid = side / 2.0;
            for (int i = 0; i < px.Length; i++)
            {
                int ink = 0, halo = 0;
                for (int k = 0; k < S * S; k++)
                {
                    double x = i % side + (k % S + 0.5) / S - mid, y = i / side + (k / S + 0.5) / S - mid, q = x * x + y * y;
                    if (q < r * r) ink++; else if (q < rim * rim) halo++;
                }
                int white = 150 * halo / (S * S), a = Math.Min(255, 255 * ink / (S * S) + white);
                px[i] = a << 24 | white << 16 | white << 8 | white;
            }
            return px;
        }

        /// <summary>
        /// Con trỏ hệ thống có đang là chữ I không. So theo tỉ lệ với mẫu của macOS để đúng cả khi người dùng phóng to con trỏ.
        /// Apple báo hàm này có thể trả về rỗng trong tương lai: khi đó con vật chỉ đơn giản là không mờ đi.
        /// </summary>
        static bool CursorIsText()
        {
            IntPtr cls = Class("NSCursor"), get = Sel("currentSystemCursor");
            if ((byte)Send(cls, Sel("respondsToSelector:"), get) == 0) return false;
            IntPtr cur = Send(cls, get);
            if (cur == IntPtr.Zero) return false;
            CGPoint a, b;
            return Shape(cur, out a) && Shape(Send(cls, Sel("IBeamCursor")), out b) && Math.Abs(a.X - b.X) < 0.10 && Math.Abs(a.Y - b.Y) < 0.12;
        }

        /// <summary>Điểm bấm theo tỉ lệ của hình con trỏ. Chữ I có điểm bấm ở giữa và hình hẹp.</summary>
        static bool Shape(IntPtr cursor, out CGPoint hot)
        {
            hot = new CGPoint();
            IntPtr image = Send(cursor, Sel("image"));
            if (image == IntPtr.Zero) return false;
            CGPoint s = GetPoint(image, Sel("size")), p = GetPoint(cursor, Sel("hotSpot"));
            if (s.X <= 0 || s.Y <= 0) return false;
            hot = new CGPoint(p.X / s.X + 4 * Math.Min(1, s.X / s.Y), p.Y / s.Y);   // gộp luôn tỉ lệ rộng/cao vào phép so
            return true;
        }

        // ---------- Chiều cuộn, giữ nhịp ----------

        static void WatchScroll()
        {
            IntPtr block = GlobalBlock((IntPtr)(delegate* unmanaged<IntPtr, IntPtr, void>)&OnScroll);
            IntPtr monitor = SendMask(Class("NSEvent"), Sel("addGlobalMonitorForEventsMatchingMask:handler:"), 1UL << 22, block);
            if (monitor == IntPtr.Zero) Log("không theo dõi được chiều cuộn, sẽ luôn lăn tới"); else Send(monitor, Sel("retain"));
        }

        [UnmanagedCallersOnly] static void OnScroll(IntPtr block, IntPtr e) { ReadScroll(e); }
        /// <summary>macOS không báo cho bộ theo dõi khi cuộn ngay trên cửa sổ của mình, nên cửa sổ điều khiển tự báo.</summary>
        [UnmanagedCallersOnly] public static void OnOwnScroll(IntPtr self, IntPtr sel, IntPtr e) { ReadScroll(e); }

        static void ReadScroll(IntPtr e)
        {
            double dy = GetDouble(e, Sel("scrollingDeltaY"));
            if (Math.Abs(dy) > 0.1) scrollSign = dy > 0 ? 1 : -1;
        }

        /// <summary>Không để macOS cho ứng dụng "ngủ gật" làm con vật giật. Máy vẫn được ngủ bình thường.</summary>
        static void KeepAwake()
        {
            IntPtr info = Send(Class("NSProcessInfo"), Sel("processInfo"));
            Send(SendMask(info, Sel("beginActivityWithOptions:reason:"), 0x00EFFFFF, Str("Vẽ con vật theo con trỏ")), Sel("retain"));
        }

        // ---------- Menu ----------

        public const int Pause = 1, DotMode = 2, PrintsMode = 3, Quit = 4, StartupMode = 5, SoundMode = 7, SkinBase = 100;
        const int Open = 6, SizeBase = 1000;

        static void BuildMenu()
        {
            status = SendDouble(Send(Class("NSStatusBar"), Sel("systemStatusBar")), Sel("statusItemWithLength:"), -1);
            Send(status, Sel("retain"));
            IntPtr menu = New("NSMenu");
            Item(menu, "Mở bảng điều khiển", Open);
            Separator(menu);
            IntPtr skins = Sub(menu, "Con vật"), sizes = Sub(menu, "Kích thước");
            for (int i = 0; i < Skin.All.Length; i++) skinItems.Add(Item(skins, Skin.All[i].Name, SkinBase + i));
            foreach (int s in Sizes) sizeItems.Add(Item(sizes, s + "%", SizeBase + s));
            printsItem = Item(menu, "Để lại dấu chân", PrintsMode);
            soundItem = Item(menu, "Kêu khi bấm chuột", SoundMode);
            dotItem = Item(menu, "Đổi con trỏ thành chấm đen", DotMode);
            Separator(menu);
            pauseItem = Item(menu, "Tạm dừng", Pause);
            Item(menu, "Thoát hẳn", Quit);
            Send(status, Sel("setMenu:"), menu);
            MarkMenu();
        }

        /// <summary>Phím tắt quen thuộc khi cửa sổ điều khiển đang mở: Command W, M, Q.</summary>
        static void BuildShortcuts(IntPtr app)
        {
            IntPtr bar = New("NSMenu"), menu = Sub(bar, "Con Trỏ Chuột"), close = Item(menu, "Đóng cửa sổ", 0), small = Item(menu, "Thu nhỏ", 0);
            Send(close, Sel("setTarget:"), IntPtr.Zero); Send(close, Sel("setAction:"), Sel("performClose:")); Send(close, Sel("setKeyEquivalent:"), Str("w"));
            Send(small, Sel("setTarget:"), IntPtr.Zero); Send(small, Sel("setAction:"), Sel("performMiniaturize:")); Send(small, Sel("setKeyEquivalent:"), Str("m"));
            Send(Item(menu, "Thoát hẳn", Quit), Sel("setKeyEquivalent:"), Str("q"));
            Send(app, Sel("setMainMenu:"), bar);
        }

        static IntPtr Item(IntPtr menu, string title, int tag)
        {
            IntPtr i = Send(Send(Class("NSMenuItem"), Sel("alloc")), Sel("initWithTitle:action:keyEquivalent:"), Str(title), Sel("menu:"), Str(""));
            Send(i, Sel("setTarget:"), Handler); Send(i, Sel("setTag:"), tag);
            Send(menu, Sel("addItem:"), i);
            return i;
        }

        static IntPtr Sub(IntPtr menu, string title)
        {
            IntPtr i = Send(Send(Class("NSMenuItem"), Sel("alloc")), Sel("initWithTitle:action:keyEquivalent:"), Str(title), IntPtr.Zero, Str("")), sub = New("NSMenu");
            Send(i, Sel("setSubmenu:"), sub); Send(menu, Sel("addItem:"), i);
            return sub;
        }

        static void Separator(IntPtr menu) { Send(menu, Sel("addItem:"), Send(Class("NSMenuItem"), Sel("separatorItem"))); }

        static void MarkMenu()
        {
            for (int i = 0; i < skinItems.Count; i++) Send(skinItems[i], Sel("setState:"), Skin.All[i] == brain.Skin ? 1 : 0);
            for (int i = 0; i < sizeItems.Count; i++) Send(sizeItems[i], Sel("setState:"), Sizes[i] == Size ? 1 : 0);
            Send(dotItem, Sel("setState:"), Dot ? 1 : 0); Send(printsItem, Sel("setState:"), Prints ? 1 : 0); Send(soundItem, Sel("setState:"), Sound ? 1 : 0);
            Send(pauseItem, Sel("setTitle:"), Str(Paused ? "Tiếp tục" : "Tạm dừng"));
            string face = brain.Skin.Kind == Kind.Dog ? "🐶" : brain.Skin.Kind == Kind.Rabbit ? "🐰" : "🐱";
            Send(Send(status, Sel("button")), Sel("setTitle:"), Str(face));
        }

        static void Changed() { MarkMenu(); Panel.Sync(); }

        /// <summary>Mọi lựa chọn từ menu và cửa sổ điều khiển đều qua đây, có tác dụng ngay.</summary>
        public static void Choose(int tag)
        {
            if (tag == Open) { Panel.Show(); return; }
            Problem = null;
            if (tag == Quit) { HiddenCursor.Show(); Environment.Exit(0); }
            else if (tag == Pause)
            {
                Paused = !Paused;
                if (Paused) { HiddenCursor.Show(); trail.Clear(); Send(window, Sel("orderOut:"), IntPtr.Zero); }
                else { clicks = CGEventSourceCounterForEventType(0, 1); last = clock.Elapsed.TotalSeconds; redraw = true; Send(window, Sel("orderFrontRegardless")); }
            }
            else if (tag == DotMode) Dot = !Dot;
            else if (tag == PrintsMode) Prints = !Prints;
            else if (tag == SoundMode) Sound = !Sound;
            else if (tag == StartupMode) Problem = Startup.Set(!Startup.Enabled);
            else if (tag >= SizeBase) { Size = tag - SizeBase; redraw = true; }
            else if (tag >= SkinBase) { brain.Skin = Skin.All[tag - SkinBase]; redraw = true; }
            Changed();
            if (tag != Pause) SaveSettings();
        }

        // ---------- Cài đặt ----------

        static void LoadSettings()
        {
            try
            {
                foreach (string line in File.ReadAllLines(SettingsFile))
                {
                    string[] kv = line.Split('='); int v;
                    if (kv.Length != 2) continue;
                    if (kv[0] == "che-do") Dot = kv[1] == "cham";
                    if (kv[0] == "dau-chan") Prints = kv[1] != "tat";
                    if (kv[0] == "tieng-keu") Sound = kv[1] != "tat";
                    if (kv[0] == "con-vat") brain.Skin = Skin.Find(kv[1]) ?? brain.Skin;
                    if (kv[0] == "kich-thuoc" && int.TryParse(kv[1], out v) && Array.IndexOf(Sizes, v) >= 0) Size = v;
                }
            }
            catch (IOException) { }                                    // lần đầu chưa có tệp
            catch (UnauthorizedAccessException) { }
        }

        static void SaveSettings()
        {
            try { Directory.CreateDirectory(Path.GetDirectoryName(SettingsFile)); File.WriteAllText(SettingsFile, "che-do=" + (Dot ? "cham" : "meo") + "\nkich-thuoc=" + Size + "\ncon-vat=" + brain.Skin.Id + "\ndau-chan=" + (Prints ? "bat" : "tat") + "\ntieng-keu=" + (Sound ? "bat" : "tat") + "\n"); }
            catch (IOException e) { Log(e.Message); }
            catch (UnauthorizedAccessException e) { Log(e.Message); }
        }
    }
}
