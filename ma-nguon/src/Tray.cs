using System;
using System.Drawing;
using System.Threading;
using System.Windows.Forms;
using System.Windows.Forms.Integration;

namespace MeoConTro
{
    /// <summary>Trung tâm ứng dụng: giữ lựa chọn, điều khiển con vật, biểu tượng cạnh đồng hồ và cửa sổ điều khiển.</summary>
    sealed class Tray : ApplicationContext
    {
        readonly Overlay cat = new Overlay();
        readonly NotifyIcon icon;
        readonly ToolStripMenuItem pause, prints, sound, dot, sizeMenu, animalMenu;
        readonly System.Windows.Forms.Timer guardCheck = new System.Windows.Forms.Timer { Interval = 3000 };
        readonly EventWaitHandle openSignal = new EventWaitHandle(false, EventResetMode.AutoReset, Installer.OpenSignal), quitSignal = new EventWaitHandle(false, EventResetMode.AutoReset, Installer.QuitSignal);
        readonly RegisteredWaitHandle openWait, quitWait;
        ControlWindow window;

        public readonly Settings Settings;
        public event Action Changed;
        /// <summary>Lời giải thích khi một lựa chọn không áp dụng được; null khi mọi thứ ổn.</summary>
        public string Problem { get; private set; }
        public bool Paused { get { return cat.Paused; } }
        public bool Quitting { get; private set; }

        public Tray(Settings settings, bool showWindow)
        {
            Settings = settings;
            pause = new ToolStripMenuItem("Tạm dừng", null, delegate { SetPaused(!Paused); });
            prints = new ToolStripMenuItem("Để lại dấu chân", null, delegate { SetPrints(!Settings.Prints); });
            sound = new ToolStripMenuItem("Kêu khi bấm chuột", null, delegate { SetSound(!Settings.Sound); });
            dot = new ToolStripMenuItem("Đổi con trỏ thành chấm đen", null, delegate { SetDot(!Settings.Dot); });
            sizeMenu = new ToolStripMenuItem("Kích thước");
            foreach (int s in Settings.Sizes) { int v = s; sizeMenu.DropDownItems.Add(new ToolStripMenuItem(v + "%", null, delegate { SetSize(v); }) { Tag = v }); }
            animalMenu = new ToolStripMenuItem("Con vật");
            foreach (Skin s in Skin.All) { Skin one = s; animalMenu.DropDownItems.Add(new ToolStripMenuItem(one.Name, null, delegate { SetSkin(one); }) { Tag = one }); }
            var open = new ToolStripMenuItem("Mở bảng điều khiển", null, delegate { ShowWindow(); });
            open.Font = new Font(open.Font, FontStyle.Bold);
            var menu = new ContextMenuStrip();
            menu.Items.AddRange(new ToolStripItem[] {
                open, new ToolStripSeparator(), animalMenu, sizeMenu, prints, sound, dot, new ToolStripSeparator(), pause,
                new ToolStripMenuItem("Thoát hẳn", null, delegate { Quit(); }) });
            icon = new NotifyIcon { Icon = Icon.ExtractAssociatedIcon(Application.ExecutablePath), Text = Installer.AppName, ContextMenuStrip = menu, Visible = true };
            icon.MouseClick += (s, e) => { if (e.Button == MouseButtons.Left) ShowWindow(); };

            cat.SizeFactor = Settings.Size / 100.0; cat.Skin = Settings.Skin; cat.Prints = Settings.Prints; cat.Sound = Settings.Sound;
            cat.CursorStale += delegate { if (Settings.Dot && !Paused) ApplyCursor(); };
            cat.RestoreRequested += delegate { SetDot(false); };
            cat.Show();
            openWait = ThreadPool.RegisterWaitForSingleObject(openSignal, delegate { cat.BeginInvoke(new Action(ShowWindow)); }, null, -1, false);
            quitWait = ThreadPool.RegisterWaitForSingleObject(quitSignal, delegate { cat.BeginInvoke(new Action(Quit)); }, null, -1, true);
            ApplyCursor();
            guardCheck.Tick += delegate { if (Cursors.Replaced && !Cursors.GuardAlive) ApplyCursor(); };   // tiến trình canh bị tắt thì dựng lại hoặc trả con trỏ
            guardCheck.Start();
            if (Startup.Enabled) Startup.Set(true, Application.ExecutablePath);                            // ứng dụng có thể đã được dời chỗ
            Notify();
            if (showWindow) ShowWindow();
        }

        public void ShowWindow()
        {
            if (window == null)
            {
                window = new ControlWindow(this);
                ElementHost.EnableModelessKeyboardInterop(window);
            }
            window.Show();
            if (window.WindowState == System.Windows.WindowState.Minimized) window.WindowState = System.Windows.WindowState.Normal;
            window.Activate();
        }

        void ApplyCursor()
        {
            Problem = null;
            if (Settings.Dot && !Paused)
            {
                string why = Cursors.UseDot(cat.Hpx);
                if (why == null) return;
                Settings.Dot = false; Problem = why + " Con trỏ cũ được giữ nguyên.";
                Cursors.Restore();
            }
            else if (Cursors.Replaced && !Cursors.Restore()) Problem = "Chưa trả được con trỏ cũ. Đăng xuất rồi đăng nhập lại Windows là được.";
        }

        public void SetPaused(bool p) { cat.Paused = p; ApplyCursor(); Notify(); }
        public void SetDot(bool d) { Settings.Dot = d; ApplyCursor(); Store(); }
        public void SetSize(int s) { if (s == Settings.Size) return; Settings.Size = s; cat.SizeFactor = s / 100.0; cat.Redraw(); ApplyCursor(); Store(); }
        public void SetSkin(Skin s) { Settings.Skin = s; cat.Skin = s; Store(); }
        public void SetPrints(bool on) { Settings.Prints = on; cat.Prints = on; Store(); }
        public void SetSound(bool on) { Settings.Sound = on; cat.Sound = on; Store(); }
        public void SetStartup(bool on) { Startup.Set(on, Application.ExecutablePath); Notify(); }

        void Store() { Settings.Save(Settings.DefaultFile); Notify(); }

        void Notify()
        {
            pause.Text = Paused ? "Tiếp tục" : "Tạm dừng";
            prints.Checked = Settings.Prints; sound.Checked = Settings.Sound; dot.Checked = Settings.Dot;
            foreach (ToolStripMenuItem i in sizeMenu.DropDownItems) i.Checked = (int)i.Tag == Settings.Size;
            foreach (ToolStripMenuItem i in animalMenu.DropDownItems) i.Checked = i.Tag == Settings.Skin;
            if (Changed != null) Changed();
        }

        public void Quit() { if (!Quitting) { Quitting = true; ExitThread(); } }

        protected override void ExitThreadCore()
        {
            Quitting = true;
            openWait.Unregister(null); quitWait.Unregister(null); openSignal.Dispose(); quitSignal.Dispose();
            guardCheck.Stop();
            icon.Visible = false; icon.Dispose();
            if (Cursors.Replaced) Cursors.Restore();
            if (window != null) window.Close();
            cat.Dispose();
            base.ExitThreadCore();
        }
    }
}
