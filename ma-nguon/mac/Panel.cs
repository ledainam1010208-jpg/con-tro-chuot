using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using static MeoConTro.Objc;

namespace MeoConTro
{
    /// <summary>Con vật ngồi trong cửa sổ điều khiển trên macOS: một CALayer, vẽ ở luồng khác.</summary>
    sealed class Pet : Sitter
    {
        readonly IntPtr layer; readonly double x, y; Task drawing; double shown = -1;

        /// <summary>x, y: tâm hình trong căn nhà, tính từ góc trên trái.</summary>
        public Pet(Skin skin, int seed, IntPtr house, double x, double y) : base(skin, seed) { layer = MacApp.AddLayer(house); this.x = x; this.y = y; }

        public void Step(double dt, double dx, double dy, bool hover, bool outside, bool still)
        {
            Advance(dt, dx, dy, hover, outside, still);
            if (shown != Opacity) { shown = Opacity; SendFloat(layer, Sel("setOpacity:"), (float)shown); MacApp.Hide(layer, Gone); }   // không đổi thì đừng bắt macOS ghép hình lại
            if (drawing != null)
            {
                if (!drawing.IsCompleted) return;
                drawing.GetAwaiter().GetResult(); drawing = null;
                Panel.Put(layer, ren.Pixels, ren.Size, x, y);
            }
            if (Gone || !Moved()) return;
            Pose copy = Take();
            drawing = Task.Run(() => Rig.Draw(ren, ref copy, Height * Panel.Scale));
        }
    }

    /// <summary>
    /// Cửa sổ điều khiển, cùng bố cục và màu với ControlWindow.xaml của bản Windows. Nút, công tắc và thanh trượt là loại gốc của macOS,
    /// chỉ vẽ lại hình, nên bàn phím và VoiceOver dùng được như thường. Mọi thay đổi đi qua MacApp.Choose, nơi giữ trạng thái thật.
    /// </summary>
    static unsafe class Panel
    {
        public const double Scale = 2;                                  // luôn vẽ cho màn Retina, như con vật ngoài màn hình
        const double W = 844, H = 626, HouseH = 292, SeatTop = 100, SeatH = 246, FeetY = 238, Right = 392, Wide = W - 36 - Right;
        const int Ink = 0x16322E, InkSoft = 0x4A635E, Amber = 0xBF720C, Off = 0x84988F, White = 0xFFFFFF;

        sealed class View { public CGRect Frame; public double Round, Knob; public Action<IntPtr, View> Paint; }
        /// <summary>Kiểu chữ. Lift: phần macOS chừa thêm trên đầu chữ so với bản Windows (tùy tệp phông), trừ đi để chữ nằm đúng chỗ.</summary>
        sealed class Look { public IntPtr Attributes; public double Lift; }
        static readonly bool arm = RuntimeInformation.ProcessArchitecture == Architecture.Arm64;
        static readonly int Left = 0, Middle = arm ? 1 : 2, End = arm ? 2 : 1;      // hai loại chip đánh số căn giữa và căn phải ngược nhau
        static readonly Dictionary<IntPtr, View> views = new Dictionary<IntPtr, View>();
        static readonly Dictionary<string, IntPtr> texts = new Dictionary<string, IntPtr>();
        static readonly Stopwatch clock = Stopwatch.StartNew();

        static IntPtr window, content, house, timer, buttonClass, headline, sizeText, slider, notice, pause, quit, hovered;
        static readonly IntPtr[] seats = new IntPtr[Skin.All.Length], switches = new IntPtr[4]; static readonly bool[] on = new bool[4];
        static readonly Pet[] pets = new Pet[Skin.All.Length]; static readonly IntPtr[][] tracks = new IntPtr[Skin.All.Length][];
        static Look seatText, seatTextOn, rowText, moreText, mainText, quietText, quietHover, title, small, value, warning;
        static double last;

        static IntPtr App { get { return Send(Class("NSApplication"), Sel("sharedApplication")); } }
        static double SeatX(int i) { return 24 + (W - 48) / seats.Length * (i + 0.5); }
        /// <summary>Chuỗi dùng lại nhiều lần nên giữ luôn, không tạo mới ở mỗi lần vẽ.</summary>
        static IntPtr T(string s) { IntPtr p; if (!texts.TryGetValue(s, out p)) texts[s] = p = Str(s); return p; }

        // ---------- Dựng cửa sổ ----------

        public static void Show()
        {
            if (window == IntPtr.Zero) Build();
            Send(window, Sel("deminiaturize:"), IntPtr.Zero);
            Sync();
            if (timer == IntPtr.Zero) { last = clock.Elapsed.TotalSeconds; timer = MacApp.Every(1 / 30.0, "panel:"); }
            Send(App, Sel("unhideWithoutActivation"));
            SendBool(App, Sel("activateIgnoringOtherApps:"), 1);
            Send(window, Sel("makeKeyAndOrderFront:"), IntPtr.Zero);
            Send(window, Sel("orderFrontRegardless"));
        }

        static void Build()
        {
            IntPtr yes = (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, byte>)&Yes, yesTo = (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, IntPtr, byte>)&YesTo;
            IntPtr sheet = objc_allocateClassPair(Class("NSView"), "ConTroChuotSheet", 0);
            class_addMethod(sheet, Sel("isFlipped"), yes, "B@:");       // tọa độ từ trên xuống như bản Windows
            class_addMethod(sheet, Sel("scrollWheel:"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, IntPtr, void>)&MacApp.OnOwnScroll, "v@:@");
            objc_registerClassPair(sheet);
            buttonClass = objc_allocateClassPair(Class("NSButton"), "ConTroChuotButton", 0);
            class_addMethod(buttonClass, Sel("isFlipped"), yes, "B@:");
            class_addMethod(buttonClass, Sel("acceptsFirstMouse:"), yesTo, "B@:@");
            class_addMethod(buttonClass, Sel("mouseDown:"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, IntPtr, void>)&OnPress, "v@:@");
            class_addMethod(buttonClass, Sel("mouseUp:"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, IntPtr, void>)&OnRelease, "v@:@");
            class_addMethod(buttonClass, Sel("drawRect:"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, CGRect, void>)&OnDraw, "v@:{CGRect={CGPoint=dd}{CGSize=dd}}");
            class_addMethod(buttonClass, Sel("drawFocusRingMask"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, void>)&OnRing, "v@:");
            class_addMethod(buttonClass, Sel("focusRingMaskBounds"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, CGRect>)&RingBounds, "{CGRect={CGPoint=dd}{CGSize=dd}}@:");
            objc_registerClassPair(buttonClass);
            IntPtr cell = objc_allocateClassPair(Class("NSSliderCell"), "ConTroChuotSliderCell", 0);
            class_addMethod(cell, Sel("drawBarInside:flipped:"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, CGRect, byte, void>)&OnBar, "v@:{CGRect={CGPoint=dd}{CGSize=dd}}B");
            class_addMethod(cell, Sel("drawKnob:"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, CGRect, void>)&OnKnob, "v@:{CGRect={CGPoint=dd}{CGSize=dd}}");
            class_addMethod(cell, Sel("drawTickMarks"), (IntPtr)(delegate* unmanaged<IntPtr, IntPtr, void>)&Nothing, "v@:");
            objc_registerClassPair(cell);

            window = SendWindow(Send(Class("NSWindow"), Sel("alloc")), Sel("initWithContentRect:styleMask:backing:defer:"), new CGRect(0, 0, W, H), 1 | 2 | 4, 2, 0);
            SendBool(window, Sel("setReleasedWhenClosed:"), 0);         // đóng chỉ là cất đi
            Send(window, Sel("setTitle:"), T("Con Trỏ Chuột"));
            Send(window, Sel("setAppearance:"), Send(Class("NSAppearance"), Sel("appearanceNamed:"), T("NSAppearanceNameAqua")));
            Send(window, Sel("setBackgroundColor:"), Color(0xF7F9F5));
            content = InitFrame(Send(Class("ConTroChuotSheet"), Sel("alloc")), Sel("initWithFrame:"), new CGRect(0, 0, W, H));
            Send(window, Sel("setContentView:"), content);

            seatText = Style("Regular", 15, Ink, Middle); seatTextOn = Style("SemiBold", 15, Ink, Middle); mainText = Style("SemiBold", 14, White, Middle);
            rowText = Style("Regular", 15, Ink, Left); moreText = Style("Regular", 12.5, InkSoft, Left);
            quietText = Style("Regular", 13, Ink, End, true); quietHover = Style("Regular", 13, Amber, End, true);
            title = Style("SemiBold", 26, Ink, Left); value = Style("SemiBold", 15, Ink, End); small = Style("Regular", 13, InkSoft, Left); warning = Style("Regular", 13, Amber, Left);

            BuildHouse();
            headline = Label(36, 28, 588, 66);
            pause = Button("Tạm dừng", 7, MacApp.Pause, new CGRect(W - 36 - 124, 26, 124, 39), 19.5, (b, v) =>
            {
                Fill((byte)Send(b, Sel("isHighlighted")) != 0 ? 0x0C201D : b == hovered ? 0x28504A : Ink, 0, 0, v.Frame.W, v.Frame.H, 19.5);
                Write(MacApp.Paused ? "Tiếp tục" : "Tạm dừng", mainText, 0, 10, v.Frame.W);
            });
            double each = (W - 48) / seats.Length;
            for (int i = 0; i < seats.Length; i++)
            {
                Skin s = Skin.All[i];
                seats[i] = Button(s.Name, 4, MacApp.SkinBase + i, new CGRect(24 + i * each, SeatTop, each, SeatH), 10, (b, v) =>
                {
                    bool mine = MacApp.Skin == s;
                    Write(s.Name, mine ? seatTextOn : seatText, 0, SeatH - 40, v.Frame.W);
                    if (mine) Fill(Amber, v.Frame.W / 2 - 18, SeatH - 17, 36, 3, 1.5);
                });
            }

            Say(Label(36, 372, 200, 20), "Kích thước", rowText);
            sizeText = Label(236, 372, 100, 20);
            slider = InitFrame(Send(Class("NSSlider"), Sel("alloc")), Sel("initWithFrame:"), new CGRect(34, 401, 304, 40));
            Send(slider, Sel("setCell:"), New("ConTroChuotSliderCell"));
            SendDouble(slider, Sel("setMinValue:"), MacApp.Sizes[0]); SendDouble(slider, Sel("setMaxValue:"), MacApp.Sizes[MacApp.Sizes.Length - 1]);
            Send(slider, Sel("setNumberOfTickMarks:"), MacApp.Sizes.Length); SendBool(slider, Sel("setAllowsTickMarkValuesOnly:"), 1); SendBool(slider, Sel("setContinuous:"), 1);
            Send(slider, Sel("setTarget:"), MacApp.Handler); Send(slider, Sel("setAction:"), Sel("size:"));
            Send(slider, Sel("setAccessibilityLabel:"), T("Kích thước con vật, phần trăm"));
            Send(content, Sel("addSubview:"), slider);
            notice = Label(36, 452, 300, 72);

            Switch(0, "Để lại dấu chân khi chạy", null, null, MacApp.PrintsMode, 372, 26);
            Switch(1, "Kêu khi bấm chuột", null, null, MacApp.SoundMode, 414, 26);
            Switch(2, "Đổi con trỏ thành chấm đen", "Con trỏ thành một chấm nhỏ như trong video.", "Đang thử nghiệm trên Mac, tắt đi là con trỏ cũ trở lại.", MacApp.DotMode, 456, 54);
            Switch(3, "Tự chạy khi mở máy", null, null, MacApp.StartupMode, 526, 26);

            Say(Label(36, 583, 640, 18), "Đóng cửa sổ này thì con vật vẫn chạy. Mở lại từ biểu tượng con vật trên thanh menu.", small);
            quit = Button("Thoát hẳn", 7, MacApp.Quit, new CGRect(W - 36 - 70, 578, 70, 28), 8, (b, v) => Write("Thoát hẳn", b == hovered ? quietHover : quietText, 0, 5, v.Frame.W));
            Send(window, Sel("center"));
        }

        static void BuildHouse()
        {
            IntPtr view = InitFrame(Send(Class("NSView"), Sel("alloc")), Sel("initWithFrame:"), new CGRect(0, 0, W, HouseH));
            house = New("CALayer");
            Send(view, Sel("setLayer:"), house); SendBool(view, Sel("setWantsLayer:"), 1); SendBool(house, Sel("setMasksToBounds:"), 1);
            Send(house, Sel("setContents:"), Send(Class("NSImage"), Sel("imageNamed:"), T("nen-nha")));       // tường và gạch bông, xuất từ Theme.xaml
            Send(content, Sel("addSubview:"), view);
            for (int i = 0; i < pets.Length; i++)
            {
                tracks[i] = new IntPtr[Sitter.TrackCount];
                for (int k = 0; k < Sitter.TrackCount; k++)
                {
                    double x, y, opacity;
                    Print p = Sitter.Track(Skin.All[i], k, Scale, out x, out y, out opacity);
                    IntPtr layer = tracks[i][k] = MacApp.AddLayer(house);
                    Put(layer, p.Pixels, p.Size, SeatX(i) + x, FeetY - 4 + y);
                    SendFloat(layer, Sel("setOpacity:"), (float)opacity);
                }
            }
            for (int i = 0; i < pets.Length; i++) pets[i] = new Pet(Skin.All[i], i * 7 + 3, house, SeatX(i), FeetY - Sitter.Height * 0.5);
        }

        /// <summary>Đặt hình vuông side pixel có tâm (x, y) trong căn nhà; lớp hình tính Y từ dưới lên.</summary>
        public static void Put(IntPtr layer, int[] pixels, int side, double x, double y)
        {
            double s = side / Scale, left = Math.Round((x - s / 2) * Scale) / Scale, top = Math.Round((y - s / 2) * Scale) / Scale;
            MacApp.SetImage(layer, pixels, side);
            SendRect(layer, Sel("setFrame:"), new CGRect(left, HouseH - top - s, s, s));
        }

        static IntPtr Button(string title, int type, int tag, CGRect frame, double round, Action<IntPtr, View> paint)
        {
            IntPtr b = InitFrame(Send(buttonClass, Sel("alloc")), Sel("initWithFrame:"), frame);
            views[b] = new View { Frame = frame, Round = round, Paint = paint };
            Send(b, Sel("setButtonType:"), type); SendBool(b, Sel("setBordered:"), 0);
            Send(b, Sel("setTitle:"), T(title)); Send(b, Sel("setTag:"), tag);
            Send(b, Sel("setTarget:"), MacApp.Handler); Send(b, Sel("setAction:"), Sel("menu:"));
            Send(content, Sel("addSubview:"), b);
            return b;
        }

        /// <summary>Công tắc: cả dòng bấm được.</summary>
        static void Switch(int i, string name, string more, string more2, int tag, double top, double height)
        {
            switches[i] = Button(name, 3, tag, new CGRect(Right, top, Wide, height), 8, (b, v) =>
            {
                double y = more == null ? (height - 20) / 2 : 0, k = height / 2 - 13, x = Wide - 46;
                Write(name, rowText, 0, y, Wide - 66);
                if (more != null) { Write(more, moreText, 0, 20, Wide - 66); Write(more2, moreText, 0, 36, Wide - 66); }
                Fill(on[i] ? Amber : Off, x, k, 46, 26, 13);
                Fill(White, x + 3 + 20 * v.Knob, k + 3, 20, 20, 10);
            });
            if (more != null) Send(switches[i], Sel("setAccessibilityHelp:"), T(more + " " + more2));
        }

        static IntPtr Label(double x, double y, double w, double h)
        {
            IntPtr l = Send(Class("NSTextField"), Sel("wrappingLabelWithString:"), T(""));
            SendBool(l, Sel("setSelectable:"), 0);
            views[l] = new View { Frame = new CGRect(x, y, w, h) };
            Send(content, Sel("addSubview:"), l);
            return l;
        }

        static void Say(IntPtr label, string text, Look look)
        {
            CGRect r = views[label].Frame;
            SendRect(label, Sel("setFrame:"), new CGRect(r.X - 2, r.Y - look.Lift, r.W + 4, r.H + look.Lift));      // NSTextField tự thụt vào 2 điểm mỗi bên
            IntPtr s = Send(Send(Class("NSAttributedString"), Sel("alloc")), Sel("initWithString:attributes:"), T(text), look.Attributes);
            Send(label, Sel("setAttributedStringValue:"), s); Send(s, Sel("release"));
        }

        // ---------- Vẽ ----------

        static IntPtr Color(int rgb) { return SendColor(Class("NSColor"), Sel("colorWithSRGBRed:green:blue:alpha:"), (rgb >> 16) / 255.0, (rgb >> 8 & 255) / 255.0, (rgb & 255) / 255.0, 1); }

        /// <summary>Be Vietnam Pro nằm trong gói ứng dụng; thiếu thì dùng phông hệ thống.</summary>
        static IntPtr Font(string weight, double size)
        {
            IntPtr f = SendFont(Class("NSFont"), Sel("fontWithName:size:"), T("BeVietnamPro-" + weight), size);
            return f != IntPtr.Zero ? f : SendDouble(Class("NSFont"), Sel(weight == "Regular" ? "systemFontOfSize:" : "boldSystemFontOfSize:"), size);
        }

        static Look Style(string weight, double size, int color, int align, bool underline = false)
        {
            IntPtr font = Font(weight, size), d = New("NSMutableDictionary"), p = New("NSMutableParagraphStyle");
            Send(p, Sel("setAlignment:"), align);
            Send(d, Sel("setObject:forKey:"), font, T("NSFont")); Send(d, Sel("setObject:forKey:"), Color(color), T("NSColor")); Send(d, Sel("setObject:forKey:"), p, T("NSParagraphStyle"));
            if (underline) Send(d, Sel("setObject:forKey:"), Send(Class("NSNumber"), Sel("numberWithInteger:"), 1), T("NSUnderline"));
            double line = GetDouble(font, Sel("ascender")) - GetDouble(font, Sel("descender"));
            return new Look { Attributes = d, Lift = GetPoint(T("Con vật"), Sel("sizeWithAttributes:"), d).Y - line };
        }

        static void Fill(int rgb, double x, double y, double w, double h, double round)
        {
            Send(Color(rgb), Sel("set"));
            Send(SendRound(Class("NSBezierPath"), Sel("bezierPathWithRoundedRect:xRadius:yRadius:"), new CGRect(x, y, w, h), round, round), Sel("fill"));
        }

        /// <summary>Viết một dòng, y là mép trên của dòng như trong WPF.</summary>
        static void Write(string s, Look look, double x, double y, double w) { SendText(T(s), Sel("drawInRect:withAttributes:"), new CGRect(x, y - look.Lift, w, 40), look.Attributes); }

        [UnmanagedCallersOnly] static byte Yes(IntPtr self, IntPtr sel) { return 1; }
        [UnmanagedCallersOnly] static byte YesTo(IntPtr self, IntPtr sel, IntPtr e) { return 1; }

        // macOS chỉ nhận bấm trên chữ của nút chọn và ô đánh dấu, nên tự nhận bấm để cả dòng, cả chỗ con vật ngồi đều bấm được.
        [UnmanagedCallersOnly] static void OnPress(IntPtr self, IntPtr sel, IntPtr e) { SendBool(self, Sel("setHighlighted:"), 1); Repaint(self); }
        [UnmanagedCallersOnly]
        static void OnRelease(IntPtr self, IntPtr sel, IntPtr e)
        {
            IntPtr b = self;
            SendBool(b, Sel("setHighlighted:"), 0); Repaint(b);
            MacApp.Guard(() => { if (Inside(views[b].Frame, Pointer())) MacApp.Choose((int)Send(b, Sel("tag"))); });
        }

        [UnmanagedCallersOnly] static void Nothing(IntPtr self, IntPtr sel) { }
        [UnmanagedCallersOnly] static void OnDraw(IntPtr self, IntPtr sel, CGRect dirty) { IntPtr b = self; MacApp.Guard(() => { View v; if (views.TryGetValue(b, out v)) v.Paint(b, v); }); }
        [UnmanagedCallersOnly] static void OnRing(IntPtr self, IntPtr sel) { IntPtr b = self; MacApp.Guard(() => { View v; if (views.TryGetValue(b, out v)) Fill(0, 0, 0, v.Frame.W, v.Frame.H, v.Round); }); }
        [UnmanagedCallersOnly] static CGRect RingBounds(IntPtr self, IntPtr sel) { View v; return views.TryGetValue(self, out v) ? new CGRect(0, 0, v.Frame.W, v.Frame.H) : new CGRect(); }

        // Vạch chia và phần thanh bên trái núm vẽ cùng núm, vì chỉ lúc đó macOS mới cho biết núm nằm đâu.
        static CGRect bar;
        [UnmanagedCallersOnly] static void OnBar(IntPtr self, IntPtr sel, CGRect r, byte flipped) { bar = r; MacApp.Guard(() => Fill(0xC3D0CA, bar.X, bar.Y + bar.H / 2 - 2, bar.W, 4, 2)); }
        [UnmanagedCallersOnly]
        static void OnKnob(IntPtr self, IntPtr sel, CGRect r)
        {
            CGRect k = r;
            MacApp.Guard(() =>
            {
                double x = k.X + k.W / 2, y = bar.Y + bar.H / 2, from = bar.X + k.W / 2, step = (bar.W - k.W) / (MacApp.Sizes.Length - 1);
                Fill(Amber, bar.X, y - 2, x - bar.X, 4, 2);
                for (int i = 0; i < MacApp.Sizes.Length; i++) Fill(Off, from + i * step - 0.5, y + 16, 1, 5, 0);
                Fill(White, x - 11, y - 11, 22, 22, 11); Fill(Amber, x - 8, y - 8, 16, 16, 8);
            });
        }

        // ---------- Cập nhật ----------

        static bool Outside(int i) { return !MacApp.Paused && Skin.All[i] == MacApp.Skin; }

        /// <summary>Đưa trạng thái thật lên cửa sổ.</summary>
        public static void Sync()
        {
            if (window == IntPtr.Zero) return;
            Say(headline, MacApp.Paused ? "Cả nhà đang nghỉ" : MacApp.Skin.Name + " đang chạy theo con trỏ của bạn", title);
            Say(sizeText, MacApp.Size + "%", value); SendDouble(slider, Sel("setDoubleValue:"), MacApp.Size);
            Say(notice, MacApp.Problem ?? "", warning);
            Send(pause, Sel("setTitle:"), T(MacApp.Paused ? "Tiếp tục" : "Tạm dừng"));
            on[0] = MacApp.Prints; on[1] = MacApp.Sound; on[2] = MacApp.Dot; on[3] = Startup.Enabled;
            for (int i = 0; i < seats.Length; i++)
            {
                Send(seats[i], Sel("setState:"), Skin.All[i] == MacApp.Skin ? 1 : 0);
                Send(seats[i], Sel("setAccessibilityHelp:"), T(Outside(i) ? "Đang chạy theo con trỏ" : "Đang ở nhà"));
                foreach (IntPtr t in tracks[i]) MacApp.Hide(t, !Outside(i));
            }
            for (int i = 0; i < switches.Length; i++) Send(switches[i], Sel("setState:"), on[i] ? 1 : 0);
            foreach (IntPtr b in views.Keys) Repaint(b);
            Repaint(slider);                                            // núm nhảy vạch thì phần thanh đã đi qua cũng phải đổi màu
        }

        static void Repaint(IntPtr view) { SendBool(view, Sel("setNeedsDisplay:"), 1); }

        static CGPoint Pointer() { CGPoint p = GetPoint(window, Sel("mouseLocationOutsideOfEventStream")); p.Y = H - p.Y; return p; }
        static bool Inside(CGRect r, CGPoint p) { return p.X >= r.X && p.X < r.X + r.W && p.Y >= r.Y && p.Y < r.Y + r.H; }

        public static void Tick()
        {
            if ((byte)Send(window, Sel("isVisible")) == 0 && (byte)Send(window, Sel("isMiniaturized")) == 0)
            {
                // Đã đóng: nhường bàn phím lại cho ứng dụng dùng trước đó, như Windows vẫn làm.
                Send(timer, Sel("invalidate")); timer = IntPtr.Zero;
                Send(App, Sel("hide:"), IntPtr.Zero);                   // con vật không bị ẩn theo vì cửa sổ của nó đặt canHide = NO
                return;
            }
            double now = clock.Elapsed.TotalSeconds;
            if (((long)Send(window, Sel("occlusionState")) & 2) == 0) { last = now; return; }      // bị che hết hoặc đang thu nhỏ: khỏi vẽ

            for (int i = 0; i < switches.Length; i++)
            {
                View v = views[switches[i]]; double want = on[i] ? 1 : 0;
                if (v.Knob == want) continue;
                v.Knob = Math.Abs(want - v.Knob) < 0.28 ? want : v.Knob + (want > v.Knob ? 0.28 : -0.28);
                Repaint(switches[i]);
            }
            double dt = Math.Min(0.1, now - last); last = now;

            CGPoint p = Pointer();
            bool over = Inside(new CGRect(0, 0, W, H), p)
                && SendNumber(Class("NSWindow"), Sel("windowNumberAtPoint:belowWindowWithWindowNumber:"), GetPoint(Class("NSEvent"), Sel("mouseLocation")), 0) == Send(window, Sel("windowNumber"));
            IntPtr was = hovered, focus = Send(window, Sel("firstResponder")); hovered = IntPtr.Zero;
            if (over) foreach (KeyValuePair<IntPtr, View> v in views) if (v.Value.Paint != null && Inside(v.Value.Frame, p)) hovered = v.Key;
            if (was != hovered) { if (was != IntPtr.Zero) Repaint(was); if (hovered != IntPtr.Zero) Repaint(hovered); }

            bool still = (byte)Send(Send(Class("NSWorkspace"), Sel("sharedWorkspace")), Sel("accessibilityDisplayShouldReduceMotion")) != 0;
            MacApp.Transaction("begin");
            for (int i = 0; i < pets.Length; i++) pets[i].Step(dt, p.X - SeatX(i), p.Y - (FeetY - Sitter.Height * 0.65), seats[i] == hovered || seats[i] == focus, Outside(i), still);
            MacApp.Transaction("commit");
        }
    }
}
