using System;
using System.Runtime.InteropServices;

namespace MeoConTro
{
    /// <summary>
    /// Ẩn con trỏ hệ thống để thay bằng chấm. macOS không có hàm công khai cho ứng dụng nền, nên phải bật một thuộc tính
    /// riêng của WindowServer. Không ghi gì vào hệ thống: ứng dụng thoát hay bị tắt thì WindowServer tự hiện lại con trỏ.
    /// </summary>
    static unsafe class HiddenCursor
    {
        static bool ready, tried;
        public static bool Hidden { get; private set; }

        static bool Prepare()
        {
            if (tried) return ready;
            tried = true;
            IntPtr cg = NativeLibrary.Load("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics"), cf = NativeLibrary.Load("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation");
            IntPtr connection, setProperty, yes;
            if (!NativeLibrary.TryGetExport(cg, "_CGSDefaultConnection", out connection) && !NativeLibrary.TryGetExport(cg, "CGSMainConnectionID", out connection)) return false;
            if (!NativeLibrary.TryGetExport(cg, "CGSSetConnectionProperty", out setProperty) || !NativeLibrary.TryGetExport(cf, "kCFBooleanTrue", out yes)) return false;
            int id = ((delegate* unmanaged<int>)connection)();
            int error = ((delegate* unmanaged<int, int, IntPtr, IntPtr, int>)setProperty)(id, id, Objc.Str("SetsCursorInBackground"), *(IntPtr*)yes);
            return ready = error == 0;
        }

        /// <summary>false nếu bản macOS này không cho ẩn; khi đó con trỏ gốc vẫn hiện bình thường.</summary>
        public static bool Hide()
        {
            if (Hidden) return true;
            if (!Prepare() || Objc.CGDisplayHideCursor(Objc.CGMainDisplayID()) != 0) return false;
            return Hidden = true;
        }

        public static void Show()
        {
            if (!Hidden) return;
            Objc.CGDisplayShowCursor(Objc.CGMainDisplayID());        // số lần hiện phải bằng số lần ẩn
            Hidden = false;
        }
    }
}
