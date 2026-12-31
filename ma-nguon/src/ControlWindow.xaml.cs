using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Threading;

namespace MeoConTro
{
    /// <summary>Bảng điều khiển. Mọi thay đổi có tác dụng ngay và đi qua Tray, nơi giữ trạng thái thật.</summary>
    sealed partial class ControlWindow : Window
    {
        const double FeetY = 238;                      // vạch chân các con vật trong khung cảnh
        readonly Tray app;
        readonly Resident[] pets = new Resident[Skin.All.Length];
        readonly RadioButton[] seats = new RadioButton[Skin.All.Length];
        readonly Canvas[] tracks = new Canvas[Skin.All.Length];
        readonly DispatcherTimer timer = new DispatcherTimer(DispatcherPriority.Render) { Interval = TimeSpan.FromMilliseconds(33) };
        readonly System.Diagnostics.Stopwatch clock = System.Diagnostics.Stopwatch.StartNew();
        double last, placed; bool syncing;

        internal ControlWindow(Tray app)
        {
            this.app = app;
            InitializeComponent();
            for (int i = 0; i < pets.Length; i++)
            {
                Skin s = Skin.All[i];
                pets[i] = new Resident(s, i * 7 + 3);
                seats[i] = new RadioButton { Style = (Style)Resources["Seat"], Content = s.Name, GroupName = "pets" };
                AutomationProperties.SetName(seats[i], s.Name);
                seats[i].Checked += delegate { if (!syncing) app.SetSkin(s); };
                Seats.Children.Add(seats[i]);
            }
            timer.Tick += delegate { Animate(); };
            IsVisibleChanged += delegate { Watch(); }; StateChanged += delegate { Watch(); };
            app.Changed += Sync;
            Loaded += delegate { Place(); Sync(); };
            // Sự kiện này cũng nổi lên từ từng hình vừa thêm vào, nên chỉ sắp lại khi DPI khác thật.
            DpiChanged += delegate { if (IsLoaded && Dpi != placed) Dispatcher.BeginInvoke(new Action(Place)); };
        }

        double Dpi { get { return VisualTreeHelper.GetDpi(this).DpiScaleX; } }

        void Watch()
        {
            bool on = IsVisible && WindowState != WindowState.Minimized;
            last = clock.Elapsed.TotalSeconds;
            if (on) timer.Start(); else timer.Stop();
        }

        double SeatX(int i) { return 24 + (House.ActualWidth - 48) / pets.Length * (i + 0.5); }

        void Place()
        {
            placed = Dpi;
            Yard.Children.Clear();
            for (int i = 0; i < pets.Length; i++)
            {
                tracks[i] = Resident.Tracks(Skin.All[i], Dpi);
                Canvas.SetLeft(tracks[i], SeatX(i)); Canvas.SetTop(tracks[i], FeetY - 4);
                Yard.Children.Add(tracks[i]);
            }
            double side = Math.Ceiling(Resident.Height * Config.WindowSize);
            for (int i = 0; i < pets.Length; i++)
            {
                pets[i].Image.Width = pets[i].Image.Height = side;
                Canvas.SetLeft(pets[i].Image, SeatX(i) - side / 2); Canvas.SetTop(pets[i].Image, FeetY - Resident.Height * 0.5 - side / 2);
                Yard.Children.Add(pets[i].Image);
            }
            Sync();
        }

        void Animate()
        {
            double now = clock.Elapsed.TotalSeconds, dt = Math.Min(0.1, now - last); last = now;
            var ci = new Native.CURSORINFO { Size = Marshal.SizeOf(typeof(Native.CURSORINFO)) };
            Native.GetCursorInfo(ref ci);
            Point p = House.PointFromScreen(new Point(ci.Pos.X, ci.Pos.Y));
            for (int i = 0; i < pets.Length; i++)
                pets[i].Step(dt, p.X - SeatX(i), p.Y - (FeetY - Resident.Height * 0.65), seats[i].IsMouseOver || seats[i].IsKeyboardFocused, Outside(i), !SystemParameters.ClientAreaAnimation, Dpi);
        }

        bool Outside(int i) { return !app.Paused && Skin.All[i] == app.Settings.Skin; }

        void Sync()
        {
            if (tracks[0] == null) return;
            syncing = true;
            Settings s = app.Settings;
            for (int i = 0; i < pets.Length; i++)
            {
                seats[i].IsChecked = Skin.All[i] == s.Skin;
                tracks[i].Visibility = Outside(i) ? Visibility.Visible : Visibility.Hidden;
                AutomationProperties.SetHelpText(seats[i], Outside(i) ? "Đang chạy theo con trỏ" : "Đang ở nhà");
            }
            Headline.Text = app.Paused ? "Cả nhà đang nghỉ" : s.Skin.Name + " đang chạy theo con trỏ của bạn";
            PauseButton.Content = app.Paused ? "Tiếp tục" : "Tạm dừng";
            SizeSlider.Value = s.Size; SizeText.Text = s.Size + "%";
            PrintsSwitch.IsChecked = s.Prints; SoundSwitch.IsChecked = s.Sound; DotSwitch.IsChecked = s.Dot; StartupSwitch.IsChecked = Startup.Enabled;
            Notice.Text = app.Problem ?? ""; Notice.Visibility = app.Problem == null ? Visibility.Collapsed : Visibility.Visible;
            syncing = false;
        }

        // Dùng Checked/Unchecked chứ không dùng Click, để trình đọc màn hình bật tắt cũng có tác dụng.
        void OnPause(object sender, RoutedEventArgs e) { app.SetPaused(!app.Paused); }
        void OnSize(object sender, RoutedPropertyChangedEventArgs<double> e) { if (!syncing && IsLoaded) app.SetSize((int)e.NewValue); }
        void OnPrints(object sender, RoutedEventArgs e) { if (!syncing) app.SetPrints(PrintsSwitch.IsChecked == true); }
        void OnSound(object sender, RoutedEventArgs e) { if (!syncing) app.SetSound(SoundSwitch.IsChecked == true); }
        void OnDot(object sender, RoutedEventArgs e) { if (!syncing) app.SetDot(DotSwitch.IsChecked == true); }
        void OnStartup(object sender, RoutedEventArgs e) { if (!syncing) app.SetStartup(StartupSwitch.IsChecked == true); }
        void OnQuit(object sender, RoutedEventArgs e) { app.Quit(); }

        /// <summary>Đóng chỉ là cất cửa sổ đi; con vật vẫn chạy.</summary>
        protected override void OnClosing(CancelEventArgs e)
        {
            if (!app.Quitting) { e.Cancel = true; Hide(); }
            base.OnClosing(e);
        }
    }
}
