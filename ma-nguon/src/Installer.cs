using System;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Runtime.InteropServices.ComTypes;
using System.Text;
using System.Threading;
using Microsoft.Win32;

namespace MeoConTro
{
    /// <summary>Cài và gỡ cho riêng tài khoản này, không cần quyền quản trị. Dùng chung cho bộ cài và ứng dụng.</summary>
    static class Installer
    {
        public const string AppName = "Con Trỏ Chuột", Version = "2.0.0";
        const string UninstallKey = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\ConTroChuot";
        public static readonly string Folder = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "Programs", "ConTroChuot");
        public static readonly string Exe = Path.Combine(Folder, "ConTroChuot.exe");

        static string Link(Environment.SpecialFolder where) { return Path.Combine(Environment.GetFolderPath(where), AppName + ".lnk"); }

        // ---------- Báo hiệu giữa các tiến trình ----------

        public const string OpenSignal = "ConTroChuot.Open", QuitSignal = "ConTroChuot.Quit", MutexName = "MeoConTro.SingleInstance";

        /// <summary>false nếu không có bản nào (hoặc chỉ có bản cũ chưa biết tín hiệu này) đang chạy.</summary>
        public static bool Signal(string name)
        {
            EventWaitHandle e;
            if (!EventWaitHandle.TryOpenExisting(name, out e)) return false;
            using (e) return e.Set();
        }

        public static bool IsRunning { get { EventWaitHandle e; if (!EventWaitHandle.TryOpenExisting(OpenSignal, out e)) return false; e.Dispose(); return true; } }
        public static bool OldVersionRunning { get { return Process.GetProcessesByName("MeoConTro").Length > 0; } }

        /// <summary>Đóng bản đang chạy, kể cả bản cũ. Tiến trình canh tự trả con trỏ rồi tự thoát.</summary>
        public static bool CloseRunning()
        {
            if (!Signal(QuitSignal))
            {
                Process[] old = Process.GetProcessesByName("MeoConTro");
                Array.Sort(old, (a, b) => a.StartTime.CompareTo(b.StartTime));     // chạy trước là ứng dụng, chạy sau là tiến trình canh
                if (old.Length > 0) old[0].Kill();
            }
            for (int i = 0; i < 60; i++)
            {
                if (Process.GetProcessesByName("MeoConTro").Length == 0 && OthersNamed("ConTroChuot") == 0) return true;
                Thread.Sleep(100);
            }
            return false;
        }

        static int OthersNamed(string name)
        {
            int me = Process.GetCurrentProcess().Id;
            return Array.FindAll(Process.GetProcessesByName(name), p => p.Id != me).Length;
        }

        // ---------- Cài và gỡ ----------

        public static void Install(byte[] exe, bool desktop, bool startup)
        {
            Directory.CreateDirectory(Folder);
            File.WriteAllBytes(Exe, exe);
            Shortcut(Link(Environment.SpecialFolder.Programs));
            if (desktop) Shortcut(Link(Environment.SpecialFolder.DesktopDirectory)); else File.Delete(Link(Environment.SpecialFolder.DesktopDirectory));
            Startup.Set(startup, Exe);
            using (RegistryKey k = Registry.CurrentUser.CreateSubKey(UninstallKey))
            {
                k.SetValue("DisplayName", AppName); k.SetValue("DisplayVersion", Version); k.SetValue("Publisher", "Nam"); k.SetValue("DisplayIcon", Exe);
                k.SetValue("InstallLocation", Folder);
                k.SetValue("UninstallString", "\"" + Exe + "\" --go"); k.SetValue("QuietUninstallString", "\"" + Exe + "\" --go --im");
                k.SetValue("NoModify", 1); k.SetValue("NoRepair", 1); k.SetValue("EstimatedSize", exe.Length / 1024);
            }
        }

        public static void Uninstall()
        {
            CloseRunning();
            Startup.Set(false, Exe);
            File.Delete(Link(Environment.SpecialFolder.Programs)); File.Delete(Link(Environment.SpecialFolder.DesktopDirectory));
            Registry.CurrentUser.DeleteSubKeyTree(UninstallKey, false);
            if (File.Exists(Settings.DefaultFile)) File.Delete(Settings.DefaultFile);
            if (Directory.Exists(Settings.Folder) && Directory.GetFileSystemEntries(Settings.Folder).Length == 0) Directory.Delete(Settings.Folder);
            // Tệp exe đang chạy không tự xóa được: nhờ cmd xóa đúng tệp này và thư mục (chỉ khi đã trống) sau khi thoát.
            Process.Start(new ProcessStartInfo("cmd.exe", "/c ping -n 3 127.0.0.1 >nul & del /q \"" + Exe + "\" & rmdir \"" + Folder + "\"") { CreateNoWindow = true, UseShellExecute = false, WorkingDirectory = Path.GetTempPath() });
        }

        // ---------- Lối tắt (WScript.Shell không lưu được tên có dấu nên gọi thẳng Shell) ----------

        [ComImport, Guid("00021401-0000-0000-C000-000000000046")] class ShellLink { }
        [ComImport, InterfaceType(ComInterfaceType.InterfaceIsIUnknown), Guid("000214F9-0000-0000-C000-000000000046")]
        interface IShellLinkW
        {
            void GetPath([Out, MarshalAs(UnmanagedType.LPWStr)] StringBuilder f, int n, IntPtr fd, int flags);
            void GetIDList(out IntPtr id); void SetIDList(IntPtr id);
            void GetDescription([Out, MarshalAs(UnmanagedType.LPWStr)] StringBuilder s, int n); void SetDescription([MarshalAs(UnmanagedType.LPWStr)] string s);
            void GetWorkingDirectory([Out, MarshalAs(UnmanagedType.LPWStr)] StringBuilder s, int n); void SetWorkingDirectory([MarshalAs(UnmanagedType.LPWStr)] string s);
            void GetArguments([Out, MarshalAs(UnmanagedType.LPWStr)] StringBuilder s, int n); void SetArguments([MarshalAs(UnmanagedType.LPWStr)] string s);
            void GetHotkey(out short k); void SetHotkey(short k); void GetShowCmd(out int c); void SetShowCmd(int c);
            void GetIconLocation([Out, MarshalAs(UnmanagedType.LPWStr)] StringBuilder s, int n, out int i); void SetIconLocation([MarshalAs(UnmanagedType.LPWStr)] string s, int i);
            void SetRelativePath([MarshalAs(UnmanagedType.LPWStr)] string s, int r); void Resolve(IntPtr h, int flags); void SetPath([MarshalAs(UnmanagedType.LPWStr)] string s);
        }

        static void Shortcut(string file)
        {
            var link = (IShellLinkW)new ShellLink();
            link.SetPath(Exe); link.SetWorkingDirectory(Folder); link.SetDescription("Con vật chạy theo con trỏ chuột");
            ((IPersistFile)link).Save(file, true);
            Marshal.ReleaseComObject(link);
        }
    }
}
