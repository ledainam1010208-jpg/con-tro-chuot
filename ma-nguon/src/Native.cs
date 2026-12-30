using System;
using System.Runtime.InteropServices;

namespace MeoConTro
{
    static class Native
    {
        [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; public POINT(int x, int y) { X = x; Y = y; } }
        [StructLayout(LayoutKind.Sequential)] public struct SIZE { public int W, H; public SIZE(int w, int h) { W = w; H = h; } }
        [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
        [StructLayout(LayoutKind.Sequential)] public struct CURSORINFO { public int Size, Flags; public IntPtr Cursor; public POINT Pos; }
        [StructLayout(LayoutKind.Sequential, Pack = 1)] public struct BLEND { public byte Op, Flags, Alpha, Format; }
        [StructLayout(LayoutKind.Sequential)] public struct MONITORINFO { public int Size; public RECT Monitor, Work; public int Flags; }
        [StructLayout(LayoutKind.Sequential)] public struct ICONINFO { public bool IsIcon; public int HotX, HotY; public IntPtr Mask, Color; }
        [StructLayout(LayoutKind.Sequential)] public struct RAWINPUTDEVICE { public ushort Page, Usage; public int Flags; public IntPtr Target; }
        [StructLayout(LayoutKind.Sequential)]
        public struct BITMAPINFO
        {
            public int Size, Width, Height; public short Planes, BitCount;
            public int Compression, SizeImage, XPpm, YPpm, ClrUsed, ClrImportant, Colors;
        }
        // RAWINPUTHEADER (24 byte trên x64) + RAWMOUSE
        [StructLayout(LayoutKind.Explicit)]
        public struct RAWINPUT
        {
            [FieldOffset(0)] public int Type;
            [FieldOffset(28)] public ushort ButtonFlags;
            [FieldOffset(30)] public short ButtonData;
            [FieldOffset(44)] public int ExtraInfo;
        }

        public const int WS_POPUP = unchecked((int)0x80000000);
        public const int WS_EX_TOPMOST = 0x8, WS_EX_TRANSPARENT = 0x20, WS_EX_TOOLWINDOW = 0x80, WS_EX_LAYERED = 0x80000, WS_EX_NOACTIVATE = 0x8000000;
        public const int WM_SETTINGCHANGE = 0x1A, WM_DISPLAYCHANGE = 0x7E, WM_NCHITTEST = 0x84, WM_INPUT = 0xFF, WM_APP_TICK = 0x8001;
        public const int SPI_SETCURSORS = 0x57;
        public const int IDC_ARROW = 32512, IDC_IBEAM = 32513, IDC_CROSS = 32515, IDC_HAND = 32649;
        public const int CURSOR_SHOWING = 1;
        public static readonly IntPtr HWND_BROADCAST = new IntPtr(0xFFFF), HWND_TOPMOST = new IntPtr(-1);

        [DllImport("user32.dll")] public static extern bool GetCursorInfo(ref CURSORINFO ci);
        [DllImport("user32.dll")] public static extern IntPtr LoadCursor(IntPtr inst, IntPtr id);
        [DllImport("user32.dll")] public static extern IntPtr CopyIcon(IntPtr icon);
        [DllImport("user32.dll", SetLastError = true)] public static extern bool SetSystemCursor(IntPtr cur, int id);
        [DllImport("user32.dll", SetLastError = true)] public static extern bool SystemParametersInfo(int action, int p, IntPtr v, int ini);
        [DllImport("user32.dll", SetLastError = true)] public static extern IntPtr CreateIconIndirect(ref ICONINFO ii);
        [DllImport("user32.dll")] public static extern bool GetIconInfo(IntPtr icon, out ICONINFO ii);
        [DllImport("user32.dll")] public static extern bool DestroyIcon(IntPtr icon);
        [DllImport("user32.dll")] public static extern bool DestroyCursor(IntPtr cur);
        [DllImport("user32.dll", SetLastError = true)] public static extern bool RegisterRawInputDevices(RAWINPUTDEVICE[] d, int n, int size);
        [DllImport("user32.dll")] public static extern int GetRawInputData(IntPtr raw, int cmd, out RAWINPUT data, ref int size, int header);
        [DllImport("user32.dll")] public static extern int GetRawInputData(IntPtr raw, int cmd, byte[] data, ref int size, int header);
        [DllImport("user32.dll")] public static extern int GetRawInputDeviceInfo(IntPtr device, int cmd, byte[] data, ref int size);
        [DllImport("hid.dll")] public static extern int HidP_GetCaps(byte[] preparsed, byte[] caps);
        [DllImport("hid.dll")] public static extern int HidP_GetValueCaps(int type, byte[] caps, ref ushort count, byte[] preparsed);
        [DllImport("hid.dll")] public static extern int HidP_GetUsageValue(int type, ushort page, ushort group, ushort usage, out uint value, byte[] preparsed, byte[] report, int length);
        [DllImport("hid.dll")] public static extern int HidP_GetUsages(int type, ushort page, ushort group, ushort[] usages, ref int count, byte[] preparsed, byte[] report, int length);
        [DllImport("user32.dll", SetLastError = true)] public static extern bool UpdateLayeredWindow(IntPtr h, IntPtr dst, ref POINT pos, ref SIZE size, IntPtr src, ref POINT srcPos, int key, ref BLEND blend, int flags);
        [DllImport("user32.dll", SetLastError = true)] public static extern bool UpdateLayeredWindow(IntPtr h, IntPtr dst, IntPtr pos, IntPtr size, IntPtr src, IntPtr srcPos, int key, ref BLEND blend, int flags);
        [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int w, int hh, int flags);
        [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, int msg, IntPtr w, IntPtr l);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern int RegisterWindowMessage(string name);
        [DllImport("user32.dll")] public static extern IntPtr MonitorFromPoint(POINT p, int flags);
        [DllImport("user32.dll")] public static extern bool GetMonitorInfo(IntPtr mon, ref MONITORINFO mi);
        [DllImport("user32.dll")] public static extern int GetSystemMetrics(int i);
        [DllImport("user32.dll")] public static extern short GetAsyncKeyState(int key);
        [DllImport("shcore.dll")] public static extern int GetDpiForMonitor(IntPtr mon, int type, out int x, out int y);
        [DllImport("dwmapi.dll")] public static extern int DwmFlush();
        [DllImport("gdi32.dll")] public static extern IntPtr CreateCompatibleDC(IntPtr dc);
        [DllImport("gdi32.dll")] public static extern bool DeleteDC(IntPtr dc);
        [DllImport("gdi32.dll")] public static extern IntPtr SelectObject(IntPtr dc, IntPtr o);
        [DllImport("gdi32.dll")] public static extern bool DeleteObject(IntPtr o);
        [DllImport("gdi32.dll")] public static extern IntPtr CreateDIBSection(IntPtr dc, ref BITMAPINFO bi, int usage, out IntPtr bits, IntPtr section, int offset);
    }
}
