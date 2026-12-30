using System;
using System.Diagnostics;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Reflection;
using System.Threading;

namespace MeoConTro
{
    /// <summary>
    /// Thay tạm mũi tên và bàn tay bằng chấm đen, và bảo đảm luôn trả lại được.
    /// Không ghi Registry: bộ con trỏ của người dùng vẫn nằm nguyên ở đó để nạp lại.
    /// </summary>
    static class Cursors
    {
        static readonly int[] Ids = { Native.IDC_ARROW, Native.IDC_HAND };
        static IntPtr[] saved;
        static Process guard;
        public static bool Replaced { get; private set; }

        /// <summary>Nạp lại bộ con trỏ người dùng từ Registry; nếu không được thì dùng bản sao đã lưu.</summary>
        public static bool Restore()
        {
            bool ok = Native.SystemParametersInfo(Native.SPI_SETCURSORS, 0, IntPtr.Zero, 0);
            if (!ok && saved != null)
            {
                ok = true;
                for (int i = 0; i < Ids.Length; i++) ok &= Native.SetSystemCursor(Native.CopyIcon(saved[i]), Ids[i]);
            }
            if (ok) Replaced = false;
            return ok;
        }

        /// <summary>Đổi sang chấm. Trả về null nếu được, ngược lại là lý do; khi lỗi thì con trỏ gốc được giữ nguyên.</summary>
        public static string UseDot(double hpx)
        {
            if (!EnsureGuard()) return "Không khởi động được tiến trình canh phục hồi con trỏ.";
            if (saved == null)
            {
                var copy = new IntPtr[Ids.Length];
                for (int i = 0; i < Ids.Length; i++)
                {
                    copy[i] = Native.CopyIcon(Native.LoadCursor(IntPtr.Zero, new IntPtr(Ids[i])));
                    if (copy[i] == IntPtr.Zero) return "Không sao lưu được con trỏ gốc.";
                }
                saved = copy;
            }
            foreach (int id in Ids)
            {
                IntPtr dot = MakeDot(hpx);
                if (dot != IntPtr.Zero && Native.SetSystemCursor(dot, id)) { Replaced = true; continue; }
                if (dot != IntPtr.Zero) Native.DestroyCursor(dot);
                Restore();                                           // thay dở thì hoàn tác ngay
                return "Windows không cho thay con trỏ.";
            }
            return null;
        }

        /// <summary>Con trỏ trong suốt có một chấm đen viền sáng, hotspot đúng tâm chấm.</summary>
        public static IntPtr MakeDot(double hpx)
        {
            float d = (float)(hpx * Config.DotDiameter);
            int size = Math.Max(32, (int)Math.Ceiling(d + 6)) | 1, hot = size / 2;
            using (var b = new Bitmap(size, size, PixelFormat.Format32bppArgb))
            {
                using (var g = Graphics.FromImage(b))
                {
                    g.SmoothingMode = SmoothingMode.AntiAlias; g.PixelOffsetMode = PixelOffsetMode.Half;
                    Demo.Dot(g, hot + 0.5, hot + 0.5, hpx);
                }
                IntPtr icon = b.GetHicon(); Native.ICONINFO ii;
                try
                {
                    if (!Native.GetIconInfo(icon, out ii)) return IntPtr.Zero;
                    ii.IsIcon = false; ii.HotX = ii.HotY = hot;
                    IntPtr cur = Native.CreateIconIndirect(ref ii);
                    Native.DeleteObject(ii.Color); Native.DeleteObject(ii.Mask);
                    return cur;
                }
                finally { Native.DestroyIcon(icon); }
            }
        }

        // ---------- Tiến trình canh: chờ ứng dụng kết thúc bằng bất kỳ cách nào rồi trả con trỏ ----------

        public static bool GuardAlive { get { return guard != null && !guard.HasExited; } }

        static bool EnsureGuard()
        {
            if (GuardAlive) return true;
            int me = Process.GetCurrentProcess().Id; string name = "MeoConTro.Guard." + me + "." + Guid.NewGuid().ToString("N");
            using (var ready = new EventWaitHandle(false, EventResetMode.ManualReset, name))
            {
                try { guard = Process.Start(new ProcessStartInfo(Assembly.GetExecutingAssembly().Location, "--guard " + me + " " + name) { UseShellExecute = false }); }
                catch (System.ComponentModel.Win32Exception) { return false; }
                return ready.WaitOne(5000) && GuardAlive;
            }
        }

        public static int Guard(int pid, string readyName)
        {
            try
            {
                using (var app = Process.GetProcessById(pid))
                {
                    IntPtr hold = app.Handle;                        // giữ handle để PID không bị dùng lại
                    using (var ready = EventWaitHandle.OpenExisting(readyName)) ready.Set();
                    app.WaitForExit();
                    GC.KeepAlive(hold);
                }
            }
            catch (ArgumentException) { }                            // ứng dụng đã thoát trước
            return Restore() ? 0 : 1;
        }
    }
}
