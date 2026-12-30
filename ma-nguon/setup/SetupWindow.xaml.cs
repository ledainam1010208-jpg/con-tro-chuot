using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Threading;

namespace MeoConTro
{
    sealed partial class SetupWindow : Window
    {
        const double FeetY = 168;
        readonly Resident[] pets = Array.ConvertAll(Skin.All, s => new Resident(s, s.Name.Length * 5));
        readonly DispatcherTimer timer = new DispatcherTimer(DispatcherPriority.Render) { Interval = TimeSpan.FromMilliseconds(33) };

        public SetupWindow()
        {
            InitializeComponent();
            Boot.IsChecked = Startup.Enabled;
            Detail.Text = Installer.OldVersionRunning || Installer.IsRunning
                ? "Bản đang chạy sẽ được đóng rồi mở lại bằng bản mới. Các lựa chọn của bạn được giữ nguyên."
                : "Chỉ cài cho tài khoản của bạn, không cần quyền quản trị. Muốn gỡ thì vào Settings, mục Apps.";
            Loaded += delegate
            {
                double side = Math.Ceiling(Resident.Height * Config.WindowSize);
                for (int i = 0; i < pets.Length; i++)
                {
                    pets[i].Image.Width = pets[i].Image.Height = side;
                    Canvas.SetLeft(pets[i].Image, X(i) - side / 2); Canvas.SetTop(pets[i].Image, FeetY - Resident.Height * 0.5 - side / 2);
                    Yard.Children.Add(pets[i].Image);
                }
                timer.Start();
            };
            timer.Tick += delegate
            {
                var ci = new Native.CURSORINFO { Size = Marshal.SizeOf(typeof(Native.CURSORINFO)) }; Native.GetCursorInfo(ref ci);
                Point p = House.PointFromScreen(new Point(ci.Pos.X, ci.Pos.Y));
                for (int i = 0; i < pets.Length; i++) pets[i].Step(0.033, p.X - X(i), p.Y - (FeetY - Resident.Height * 0.65), false, false, !SystemParameters.ClientAreaAnimation, VisualTreeHelper.GetDpi(this).DpiScaleX);
            };
        }

        double X(int i) { return 20 + (House.ActualWidth - 40) / pets.Length * (i + 0.5); }

        async void OnGo(object sender, RoutedEventArgs e)
        {
            bool desktop = Desktop.IsChecked == true, boot = Boot.IsChecked == true;
            Go.IsEnabled = false; Headline.Text = "Đang cài…";
            try
            {
                await Task.Run(() =>
                {
                    if (!Installer.CloseRunning()) throw new IOException("Bản đang chạy chưa đóng được. Hãy chọn Thoát ở biểu tượng mèo cạnh đồng hồ rồi thử lại.");
                    using (Stream s = Assembly.GetExecutingAssembly().GetManifestResourceStream("ConTroChuot.exe"))
                    using (var m = new MemoryStream()) { s.CopyTo(m); Installer.Install(m.ToArray(), desktop, boot); }
                });
                Process.Start(Installer.Exe);
                Close();
            }
            catch (Exception x) when (x is IOException || x is UnauthorizedAccessException || x is COMException || x is System.ComponentModel.Win32Exception || x is System.Security.SecurityException)
            {
                Headline.Text = "Chưa cài được"; Detail.Text = x.Message; Go.IsEnabled = true; Go.Content = "Thử lại";
            }
        }
    }

    static class SetupProgram
    {
        [STAThread] static void Main() { new Application().Run(new SetupWindow()); }
    }
}
