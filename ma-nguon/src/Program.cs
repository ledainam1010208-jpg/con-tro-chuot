using System;
using System.Threading;
using System.Windows.Forms;

namespace MeoConTro
{
    static class Program
    {
        [STAThread]
        static int Main(string[] args)
        {
            string cmd = args.Length > 0 ? args[0] : "";
            int pid;
            if (cmd == "--guard" && args.Length == 3 && int.TryParse(args[1], out pid)) return Cursors.Guard(pid, args[2]);
            if (cmd == "--restore")
            {
                // Báo bản đang chạy chuyển sang giữ con trỏ gốc, rồi nạp lại bộ con trỏ của người dùng.
                Native.PostMessage(Native.HWND_BROADCAST, Native.RegisterWindowMessage("MeoConTro.Restore"), IntPtr.Zero, IntPtr.Zero);
                return Cursors.Restore() ? 0 : 1;
            }
            if (cmd == "--selftest" && args.Length > 1) return SelfTest.Run(args[1]);
            if (cmd == "--sheet" && args.Length > 1) { Demo.Sheet(args[1], Array.IndexOf(args, "toi") > 0, Array.Find(Skin.All, s => Array.IndexOf(args, s.Id) > 0) ?? Skin.All[0]); return 0; }

            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);
            if (cmd == "--preview") { Application.Run(new Preview()); return 0; }
            if (cmd == "--go")
            {
                if (Array.IndexOf(args, "--im") < 0 && MessageBox.Show("Gỡ Con Trỏ Chuột khỏi máy này?\n\nCon trỏ của bạn trở lại như cũ, các lựa chọn đã lưu cũng bị xóa.", Installer.AppName, MessageBoxButtons.OKCancel) != DialogResult.OK) return 1;
                Installer.Uninstall();
                return 0;
            }

            using (var one = new Mutex(false, Installer.MutexName))
            {
                if (!Take(one, 0))
                {
                    if (Installer.Signal(Installer.OpenSignal)) return 0;      // đang chạy rồi: mở cửa sổ của nó
                    if (!Installer.OldVersionRunning || MessageBox.Show("Bản cũ vẫn đang chạy. Đóng bản cũ và mở bản này?", Installer.AppName, MessageBoxButtons.YesNo) != DialogResult.Yes) return 1;
                    Installer.CloseRunning();
                    if (!Take(one, 5000)) return 1;
                }
                AppDomain.CurrentDomain.UnhandledException += delegate { if (Cursors.Replaced) Cursors.Restore(); };
                new System.Windows.Application { ShutdownMode = System.Windows.ShutdownMode.OnExplicitShutdown };
                Application.Run(new Tray(Settings.Load(Settings.DefaultFile), cmd != "--an"));
                one.ReleaseMutex();
            }
            return 0;
        }

        static bool Take(Mutex m, int wait)
        {
            try { return m.WaitOne(wait); }
            catch (AbandonedMutexException) { return true; }                   // bản trước bị tắt đột ngột
        }
    }
}
