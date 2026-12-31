using System;
using System.Runtime.InteropServices;
using System.Threading;

namespace MeoConTro
{
    /// <summary>
    /// Phát tiếng kêu ra loa trên Windows bằng WASAPI. PlaySound trễ 0,1-0,3 giây và nuốt tiếng khi bấm nhanh, nên ở đây một luồng riêng
    /// giữ đường ra loa mở trong lúc đang bấm và nghỉ hẳn sau vài giây yên. Tiếng mới cắt tiếng cũ: bấm nhanh thì con vật kêu dồn.
    /// </summary>
    static class Speaker
    {
        const int Rate = 44100, Quiet = Rate * 5, Fade = 200;           // nghỉ sau 5 giây; tiếng cũ tắt dần trong 200 mẫu để không nổ lụp bụp
        static readonly AutoResetEvent called = new AutoResetEvent(false), room = new AutoResetEvent(false);
        static byte[] next; static int nextRate; static readonly object gate = new object();
        static Thread thread;

        // Chỉ luồng phát dùng các biến dưới đây.
        static IClient client; static IRender render; static string opened; static int size, silent, fade;
        static byte[] now, old; static double at, oldAt, step, oldStep;

        public static void Cry(Skin skin)
        {
            lock (gate) { next = Voice.Call(skin); nextRate = BitConverter.ToInt32(next, 24); }
            if (thread == null) { thread = new Thread(Run) { IsBackground = true, Name = "Tiếng kêu", Priority = ThreadPriority.AboveNormal }; thread.Start(); }
            called.Set();
        }

        static void Run()
        {
            while (true)
            {
                called.WaitOne();
                try { Play(); }
                catch (Exception) { client = null; }                    // không có loa, vừa rút tai nghe...: con vật im, lần bấm sau mở lại từ đầu
            }
        }

        static void Play()
        {
            IDevice device = ((IEnumerator)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")))).GetDefaultAudioEndpoint(0, 0);
            string id = device.GetId();
            if (client == null || id != opened) { Open(device); opened = id; }          // người dùng vừa đổi sang loa khác thì đi theo
            silent = 0;
            Fill(); client.Start();
            while (silent < Quiet) { room.WaitOne(200); Fill(); }
            client.Stop(); client.Reset();
        }

        static void Open(IDevice device)
        {
            var wav = new byte[18]; wav[0] = 1; wav[2] = 1; wav[12] = 2; wav[14] = 16;  // WAVEFORMATEX: PCM, một kênh, 16 bit
            BitConverter.GetBytes(Rate).CopyTo(wav, 4); BitConverter.GetBytes(Rate * 2).CopyTo(wav, 8);
            Guid ic = typeof(IClient).GUID, ir = typeof(IRender).GUID;
            var c = (IClient)device.Activate(ref ic, 23, IntPtr.Zero);
            const uint AutoConvert = 0x80000000, GoodConvert = 0x08000000, Event = 0x00040000;
            c.Initialize(0, AutoConvert | GoodConvert | Event, 0, 0, wav, IntPtr.Zero);  // 0: bộ đệm ngắn nhất loa cho phép
            size = c.GetBufferSize(); c.SetEventHandle(room.SafeWaitHandle.DangerousGetHandle());
            render = (IRender)c.GetService(ref ir); client = c;
        }

        static void Fill()
        {
            int n = size - client.GetCurrentPadding();
            if (n <= 0) return;
            lock (gate) if (next != null) { old = now; oldAt = at; oldStep = step; fade = Fade; now = next; at = 0; step = nextRate / (double)Rate; next = null; silent = 0; }
            var mix = new short[n];
            for (int i = 0; i < n; i++)
            {
                double v = Sample(now, ref at, step);
                if (fade > 0) v += Sample(old, ref oldAt, oldStep) * --fade / Fade;
                mix[i] = (short)Math.Max(-32768, Math.Min(32767, v));
            }
            if (now != null && 44 + 2 * (int)at >= now.Length - 2) now = null;
            if (now == null) silent += n;
            Marshal.Copy(mix, 0, render.GetBuffer(n), n); render.ReleaseBuffer(n, 0);
        }

        /// <summary>Mẫu tại vị trí at, nội suy giữa hai mẫu liền nhau; hết tệp thì im.</summary>
        static double Sample(byte[] wav, ref double at, double step)
        {
            int i = 44 + 2 * (int)at;
            if (wav == null || i + 4 > wav.Length) return 0;
            double f = at - (int)at; at += step;
            return BitConverter.ToInt16(wav, i) * (1 - f) + BitConverter.ToInt16(wav, i + 2) * f;
        }

        // ---------- WASAPI: chỉ khai đúng tên những hàm có dùng, các hàm khác giữ chỗ cho đủ thứ tự ----------
        [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        interface IEnumerator { void Skip1(); IDevice GetDefaultAudioEndpoint(int flow, int role); }
        [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        interface IDevice
        {
            [return: MarshalAs(UnmanagedType.IUnknown)] object Activate(ref Guid type, int context, IntPtr options);
            void Skip1();
            [return: MarshalAs(UnmanagedType.LPWStr)] string GetId();
        }
        [ComImport, Guid("1CB9AD4C-DBFA-4c32-B178-C2F568A703B2"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        interface IClient
        {
            void Initialize(int share, uint flags, long buffer, long period, [MarshalAs(UnmanagedType.LPArray)] byte[] format, IntPtr session);
            int GetBufferSize(); void Skip1(); int GetCurrentPadding(); void Skip2(); void Skip3(); void Skip4();
            void Start(); void Stop(); void Reset(); void SetEventHandle(IntPtr e);
            [return: MarshalAs(UnmanagedType.IUnknown)] object GetService(ref Guid type);
        }
        [ComImport, Guid("F294ACFC-3146-4483-A7BF-ADDCA7C260E2"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        interface IRender { IntPtr GetBuffer(int frames); void ReleaseBuffer(int frames, int flags); }
    }
}
