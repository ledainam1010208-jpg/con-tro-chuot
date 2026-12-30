using System;
using System.Windows.Forms;

namespace MeoConTro
{
    /// <summary>Đưa dấu chân lên màn hình: mỗi dấu một cửa sổ bấm xuyên tí hon, nằm ngay dưới con vật. Khi mờ dần chỉ đổi độ trong suốt.</summary>
    sealed class PrintWindows : IDisposable
    {
        readonly NativeWindow[] win; readonly int[] level; readonly Surface surface = new Surface();

        public PrintWindows(int count)
        {
            win = new NativeWindow[count]; level = new int[count];
            for (int i = 0; i < count; i++) { win[i] = new NativeWindow(); win[i].CreateHandle(new CreateParams { Style = Native.WS_POPUP, ExStyle = Overlay.ClickThrough, Width = 1, Height = 1 }); }
        }

        public void Show(Trail t, IntPtr under)
        {
            for (int i = 0; i < win.Length; i++)
            {
                Print p = t.Prints[i]; IntPtr h = win[i].Handle; byte alpha = (byte)(255 * p.Level / Print.Levels);
                if (p.Fresh)
                {
                    p.Fresh = false;
                    surface.Put(h, p.Pixels, p.Size, p.X, p.Y, alpha);
                    Native.SetWindowPos(h, under, 0, 0, 0, 0, 0x1 | 0x2 | 0x10 | 0x40);
                }
                else if (p.Level == level[i]) continue;
                else if (p.Level == 0) Native.SetWindowPos(h, IntPtr.Zero, 0, 0, 0, 0, 0x1 | 0x2 | 0x4 | 0x10 | 0x80);
                else Surface.Fade(h, alpha);
                level[i] = p.Level;
            }
        }

        public void Dispose() { foreach (NativeWindow w in win) w.DestroyHandle(); surface.Dispose(); }
    }
}
