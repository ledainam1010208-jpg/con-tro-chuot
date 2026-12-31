using System;
using System.Collections.Concurrent;
using System.Runtime.InteropServices;

namespace MeoConTro
{
    [StructLayout(LayoutKind.Sequential)] struct CGPoint { public double X, Y; public CGPoint(double x, double y) { X = x; Y = y; } }
    [StructLayout(LayoutKind.Sequential)] struct CGRect { public double X, Y, W, H; public CGRect(double x, double y, double w, double h) { X = x; Y = y; W = w; H = h; } }

    /// <summary>Gọi thẳng Objective-C và CoreGraphics, không cần thư viện ngoài. BOOL truyền bằng 1 byte.</summary>
    static class Objc
    {
        const string Lib = "/usr/lib/libobjc.A.dylib", Msg = "objc_msgSend";
        const string CG = "/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics", CF = "/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation";

        [DllImport(Lib)] static extern IntPtr objc_getClass(string name);
        [DllImport(Lib)] static extern IntPtr sel_registerName(string name);
        [DllImport(Lib)] public static extern IntPtr objc_autoreleasePoolPush();
        [DllImport(Lib)] public static extern void objc_autoreleasePoolPop(IntPtr pool);
        [DllImport(Lib)] public static extern IntPtr objc_allocateClassPair(IntPtr super, string name, nint extra);
        [DllImport(Lib)] public static extern void objc_registerClassPair(IntPtr cls);
        [DllImport(Lib)] public static extern byte class_addMethod(IntPtr cls, IntPtr sel, IntPtr imp, string types);

        [DllImport(Lib, EntryPoint = Msg)] public static extern IntPtr Send(IntPtr o, IntPtr sel);
        [DllImport(Lib, EntryPoint = Msg)] public static extern IntPtr Send(IntPtr o, IntPtr sel, IntPtr a);
        [DllImport(Lib, EntryPoint = Msg)] public static extern IntPtr Send(IntPtr o, IntPtr sel, IntPtr a, IntPtr b);
        [DllImport(Lib, EntryPoint = Msg)] public static extern IntPtr Send(IntPtr o, IntPtr sel, IntPtr a, IntPtr b, IntPtr c);
        [DllImport(Lib, EntryPoint = Msg)] public static extern void SendBool(IntPtr o, IntPtr sel, byte a);
        [DllImport(Lib, EntryPoint = Msg)] public static extern IntPtr SendDouble(IntPtr o, IntPtr sel, double a);
        [DllImport(Lib, EntryPoint = Msg)] public static extern void SendFloat(IntPtr o, IntPtr sel, float a);
        [DllImport(Lib, EntryPoint = Msg)] public static extern void SendRect(IntPtr o, IntPtr sel, CGRect a);
        [DllImport(Lib, EntryPoint = Msg)] public static extern void SendRectBool(IntPtr o, IntPtr sel, CGRect a, byte b);
        [DllImport(Lib, EntryPoint = Msg)] public static extern IntPtr SendWindow(IntPtr o, IntPtr sel, CGRect rect, nuint style, nuint backing, byte defer);
        [DllImport(Lib, EntryPoint = Msg)] public static extern IntPtr SendTimer(IntPtr o, IntPtr sel, double every, IntPtr target, IntPtr action, IntPtr info, byte repeats);
        [DllImport(Lib, EntryPoint = Msg)] public static extern IntPtr SendMask(IntPtr o, IntPtr sel, ulong mask, IntPtr a);
        [DllImport(Lib, EntryPoint = Msg)] public static extern IntPtr InitFrame(IntPtr o, IntPtr sel, CGRect a);
        [DllImport(Lib, EntryPoint = Msg)] public static extern IntPtr SendColor(IntPtr o, IntPtr sel, double r, double g, double b, double a);
        [DllImport(Lib, EntryPoint = Msg)] public static extern IntPtr SendFont(IntPtr o, IntPtr sel, IntPtr name, double size);
        [DllImport(Lib, EntryPoint = Msg)] public static extern IntPtr SendRound(IntPtr o, IntPtr sel, CGRect a, double x, double y);
        [DllImport(Lib, EntryPoint = Msg)] public static extern void SendText(IntPtr o, IntPtr sel, CGRect a, IntPtr style);
        [DllImport(Lib, EntryPoint = Msg)] public static extern CGPoint GetPoint(IntPtr o, IntPtr sel, IntPtr a);
        [DllImport(Lib, EntryPoint = Msg)] public static extern IntPtr SendNumber(IntPtr o, IntPtr sel, CGPoint a, IntPtr b);
        [DllImport(Lib, EntryPoint = Msg)] public static extern double GetDouble(IntPtr o, IntPtr sel);
        [DllImport(Lib, EntryPoint = Msg)] public static extern CGPoint GetPoint(IntPtr o, IntPtr sel);     // cũng dùng cho NSSize: hai số thực

        [DllImport(CG)] public static extern IntPtr CGEventCreate(IntPtr source);
        [DllImport(CG)] public static extern CGPoint CGEventGetLocation(IntPtr e);
        [DllImport(CG)] public static extern uint CGEventSourceCounterForEventType(int state, uint type);
        [DllImport(CG)] public static extern byte CGEventSourceButtonState(int state, uint button);
        [DllImport(CG)] public static extern int CGGetDisplaysWithPoint(CGPoint p, uint max, out uint display, out uint count);
        [DllImport(CG)] public static extern uint CGMainDisplayID();
        [DllImport(CG)] public static extern CGRect CGDisplayBounds(uint display);
        [DllImport(CG)] public static extern int CGDisplayHideCursor(uint display);
        [DllImport(CG)] public static extern int CGDisplayShowCursor(uint display);
        [DllImport(CG)] public static extern IntPtr CGColorSpaceCreateDeviceRGB();
        [DllImport(CG)] public static extern IntPtr CGDataProviderCreateWithCFData(IntPtr data);
        [DllImport(CG)] public static extern void CGDataProviderRelease(IntPtr p);
        [DllImport(CG)] public static extern IntPtr CGImageCreate(nuint w, nuint h, nuint bpc, nuint bpp, nuint stride, IntPtr space, uint info, IntPtr provider, IntPtr decode, byte interpolate, int intent);
        [DllImport(CG)] public static extern void CGImageRelease(IntPtr image);
        [DllImport(CF)] public static extern IntPtr CFDataCreate(IntPtr allocator, IntPtr bytes, nint length);
        [DllImport(CF)] public static extern void CFRelease(IntPtr o);

        static readonly ConcurrentDictionary<string, IntPtr> sels = new ConcurrentDictionary<string, IntPtr>();       // luồng phát tiếng cũng dùng
        public static IntPtr Sel(string name) { return sels.GetOrAdd(name, sel_registerName); }
        public static IntPtr Class(string name)
        {
            IntPtr c = objc_getClass(name);
            if (c == IntPtr.Zero) throw new InvalidOperationException("Không có lớp " + name);
            return c;
        }
        public static IntPtr New(string cls) { return Send(Send(Class(cls), Sel("alloc")), Sel("init")); }

        /// <summary>NSString được giữ lại (dùng cho chuỗi sống suốt chương trình).</summary>
        public static IntPtr Str(string s)
        {
            IntPtr utf8 = Marshal.StringToCoTaskMemUTF8(s);
            try { return Send(Send(Class("NSString"), Sel("alloc")), Sel("initWithUTF8String:"), utf8); }
            finally { Marshal.FreeCoTaskMem(utf8); }
        }

        /// <summary>Tạo CGImage từ điểm ảnh BGRA alpha nhân sẵn; dữ liệu được sao chép nên bộ đệm dùng lại được ngay.</summary>
        static IntPtr space;
        public static unsafe IntPtr Image(int[] pixels, int side)
        {
            if (space == IntPtr.Zero) space = CGColorSpaceCreateDeviceRGB();
            IntPtr data;
            fixed (int* p = pixels) data = CFDataCreate(IntPtr.Zero, (IntPtr)p, side * side * 4);
            IntPtr provider = CGDataProviderCreateWithCFData(data);
            const uint PremultipliedFirst = 2, Little32 = 2 << 12;
            IntPtr image = CGImageCreate((nuint)side, (nuint)side, 8, 32, (nuint)side * 4, space, PremultipliedFirst | Little32, provider, IntPtr.Zero, 0, 0);
            CGDataProviderRelease(provider); CFRelease(data);
            return image;
        }

        // ---------- Khối lệnh (block) toàn cục một tham số, dùng cho bộ theo dõi sự kiện ----------
        [StructLayout(LayoutKind.Sequential)] struct Descriptor { public nuint Reserved, Size; }
        [StructLayout(LayoutKind.Sequential)] unsafe struct Block { public IntPtr Isa; public int Flags, Reserved; public IntPtr Invoke; public Descriptor* Desc; }

        public static unsafe IntPtr GlobalBlock(IntPtr invoke)
        {
            IntPtr isa = NativeLibrary.GetExport(NativeLibrary.Load("/usr/lib/libSystem.B.dylib"), "_NSConcreteGlobalBlock");
            var d = (Descriptor*)NativeMemory.AllocZeroed((nuint)sizeof(Descriptor)); d->Size = (nuint)sizeof(Block);
            var b = (Block*)NativeMemory.AllocZeroed((nuint)sizeof(Block));
            b->Isa = isa; b->Flags = 1 << 28; b->Invoke = invoke; b->Desc = d;     // BLOCK_IS_GLOBAL: không bao giờ bị giải phóng
            return (IntPtr)b;
        }
    }
}
