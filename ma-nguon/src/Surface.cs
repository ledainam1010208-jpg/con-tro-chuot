using System;
using System.Runtime.InteropServices;

namespace MeoConTro
{
    /// <summary>Vùng nhớ ảnh dùng để đưa điểm ảnh alpha nhân sẵn lên cửa sổ layered.</summary>
    sealed class Surface : IDisposable
    {
        IntPtr dc, dib, old, bits; int size;

        public void Put(IntPtr window, int[] pixels, int side, double centerX, double centerY, byte alpha)
        {
            if (size != side)
            {
                Dispose();
                var bi = new Native.BITMAPINFO { Size = 40, Width = side, Height = -side, Planes = 1, BitCount = 32 };
                dc = Native.CreateCompatibleDC(IntPtr.Zero);
                dib = Native.CreateDIBSection(dc, ref bi, 0, out bits, IntPtr.Zero, 0);
                if (dib == IntPtr.Zero) { Dispose(); return; }
                old = Native.SelectObject(dc, dib); size = side;
            }
            Marshal.Copy(pixels, 0, bits, side * side);
            var pos = new Native.POINT((int)Math.Round(centerX - side / 2.0), (int)Math.Round(centerY - side / 2.0));
            var dim = new Native.SIZE(side, side); var zero = new Native.POINT();
            var blend = new Native.BLEND { Alpha = alpha, Format = 1 };
            Native.UpdateLayeredWindow(window, IntPtr.Zero, ref pos, ref dim, dc, ref zero, 0, ref blend, 2);
        }

        /// <summary>Chỉ đổi độ trong suốt, giữ nguyên hình và vị trí.</summary>
        public static bool Fade(IntPtr window, byte alpha)
        {
            var blend = new Native.BLEND { Alpha = alpha, Format = 1 };
            return Native.UpdateLayeredWindow(window, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero, 0, ref blend, 2);
        }

        public void Dispose()
        {
            if (dib != IntPtr.Zero) { Native.SelectObject(dc, old); Native.DeleteObject(dib); dib = IntPtr.Zero; }
            if (dc != IntPtr.Zero) { Native.DeleteDC(dc); dc = IntPtr.Zero; }
            size = 0;
        }
    }
}
