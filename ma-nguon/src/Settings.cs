using System;
using System.IO;
using System.Reflection;
using Microsoft.Win32;

namespace MeoConTro
{
    /// <summary>Lựa chọn của người dùng, lưu trong %APPDATA%\MeoConTro (giữ tên cũ để không mất cài đặt đã có).</summary>
    sealed class Settings
    {
        public static readonly int[] Sizes = { 75, 100, 125, 150, 175, 200 };
        public static readonly string Folder = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "MeoConTro");
        public static readonly string DefaultFile = Path.Combine(Folder, "cai-dat.txt");

        public bool Dot, Prints = true, Sound = true;
        public int Size = 100;
        public Skin Skin = Skin.All[0];
        /// <summary>Chưa có tệp cài đặt: người dùng mở ứng dụng lần đầu.</summary>
        public bool FirstRun = true;

        public static Settings Load(string file)
        {
            var s = new Settings();
            try
            {
                foreach (string line in File.ReadAllLines(file))
                {
                    s.FirstRun = false;
                    string[] kv = line.Split('='); int v;
                    if (kv.Length != 2) continue;
                    if (kv[0] == "che-do") s.Dot = kv[1] == "cham";
                    if (kv[0] == "dau-chan") s.Prints = kv[1] != "tat";
                    if (kv[0] == "tieng-keu") s.Sound = kv[1] != "tat";
                    if (kv[0] == "con-vat") s.Skin = Skin.Find(kv[1]) ?? s.Skin;
                    if (kv[0] == "kich-thuoc" && int.TryParse(kv[1], out v) && Array.IndexOf(Sizes, v) >= 0) s.Size = v;
                }
            }
            catch (IOException) { }                                  // chưa có tệp: dùng mặc định
            catch (UnauthorizedAccessException) { }
            return s;
        }

        public void Save(string file)
        {
            try
            {
                Directory.CreateDirectory(Path.GetDirectoryName(file));
                File.WriteAllText(file, "che-do=" + (Dot ? "cham" : "meo") + "\r\nkich-thuoc=" + Size + "\r\ncon-vat=" + Skin.Id + "\r\ndau-chan=" + (Prints ? "bat" : "tat") + "\r\ntieng-keu=" + (Sound ? "bat" : "tat") + "\r\n");
            }
            catch (IOException) { }                                  // không lưu được thì lần sau dùng lựa chọn cũ
            catch (UnauthorizedAccessException) { }
        }
    }

    /// <summary>Tự chạy khi mở máy, cho riêng tài khoản này. Hiện và tắt được trong Task Manager.</summary>
    static class Startup
    {
        const string Key = @"Software\Microsoft\Windows\CurrentVersion\Run", Name = "ConTroChuot";

        public static bool Enabled
        {
            get { using (RegistryKey k = Registry.CurrentUser.OpenSubKey(Key)) return k != null && k.GetValue(Name) != null; }
        }

        public static void Set(bool on, string exe)
        {
            using (RegistryKey k = Registry.CurrentUser.CreateSubKey(Key))
                if (on) k.SetValue(Name, "\"" + exe + "\" --an"); else k.DeleteValue(Name, false);
        }
    }
}
