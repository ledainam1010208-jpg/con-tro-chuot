using System;
using System.IO;
using System.Security;

namespace MeoConTro
{
    /// <summary>Tự chạy khi đăng nhập: một tệp LaunchAgent cho riêng tài khoản này. Người dùng cũng tắt được trong System Settings, Login Items.</summary>
    static class Startup
    {
        static readonly string File_ = Path.Combine(MacApp.Home, "Library/LaunchAgents/vn.nam.controchuot.plist");

        public static bool Enabled { get { return File.Exists(File_); } }

        /// <summary>Trả về lời giải thích nếu không làm được, null nếu xong.</summary>
        public static string Set(bool on)
        {
            try
            {
                if (!on) { File.Delete(File_); return null; }
                Directory.CreateDirectory(Path.GetDirectoryName(File_));
                // ProcessType Interactive: không có dòng này macOS coi là việc nền và ghìm tốc độ, con vật sẽ giật.
                File.WriteAllText(File_, "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict>\n"
                    + "<key>Label</key><string>vn.nam.controchuot</string>\n<key>ProgramArguments</key><array><string>" + SecurityElement.Escape(Environment.ProcessPath) + "</string><string>--an</string></array>\n"
                    + "<key>RunAtLoad</key><true/>\n<key>ProcessType</key><string>Interactive</string>\n</dict></plist>\n");
                return null;
            }
            catch (Exception e) when (e is IOException || e is UnauthorizedAccessException) { MacApp.Log(e.Message); return "macOS không cho đổi mục tự chạy khi mở máy."; }
        }
    }
}
