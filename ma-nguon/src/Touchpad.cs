using System;
using System.Collections.Generic;
using Microsoft.Win32;

namespace MeoConTro
{
    struct Finger { public uint Id; public double X, Y; }

    /// <summary>Nhận ra động tác vuốt dọc bằng đúng hai ngón. Không đụng tới Windows nên kiểm tra được bằng dữ liệu ghi sẵn.</summary>
    sealed class TwoFingers
    {
        const double Start = 0.020, Tick = 0.012;    // theo chiều cao touchpad: vượt Start mới coi là vuốt, sau đó mỗi Tick là một nấc
        Finger a, b; bool tracking, engaged, sideways;

        /// <summary>Hướng ngón tay đi trong khung này: -1 lên, +1 xuống, 0 nếu chưa đủ một nấc hoặc không phải vuốt dọc.</summary>
        public int Frame(Finger[] f, int count, double height)
        {
            if (count != 2) { tracking = false; return 0; }
            Finger p = f[0], q = f[1];
            if (p.Id == b.Id && q.Id == a.Id) { Finger t = p; p = q; q = t; }
            if (!tracking || p.Id != a.Id || q.Id != b.Id) { a = p; b = q; tracking = true; engaged = sideways = false; return 0; }

            // Cả hai ngón phải đi cùng chiều; chụm hoặc xòe để phóng to thì không tính.
            double dy = Together(p.Y - a.Y, q.Y - b.Y), dx = Together(p.X - a.X, q.X - b.X);
            if (!engaged && !sideways && Math.Abs(dx) >= Start * height && Math.Abs(dx) > Math.Abs(dy)) sideways = true;
            if (sideways || Math.Abs(dy) < (engaged ? Tick : Start) * height) return 0;
            engaged = true; a = p; b = q;
            return Math.Sign(dy);
        }

        static double Together(double u, double v) { return u * v <= 0 ? 0 : Math.Sign(u) * Math.Min(Math.Abs(u), Math.Abs(v)); }
    }

    /// <summary>
    /// Đọc touchpad qua Raw Input. Cần thiết vì khi vuốt hai ngón trên precision touchpad, Windows không phát sự kiện bánh xe
    /// cho ứng dụng nền: đo trên máy thật, hàng nghìn gói hai ngón mà không có sự kiện cuộn nào. Chỉ đọc, không chặn.
    /// </summary>
    sealed class Touchpad
    {
        const int Input = 0; const ushort Digitizer = 0x0D, Desktop = 0x01, TipSwitch = 0x42, ContactId = 0x51, ContactCount = 0x54, X = 0x30, Y = 0x31;

        sealed class Device { public byte[] Preparsed; public ushort[] Fingers; public double Height; public readonly Finger[] Down = new Finger[16]; public int DownCount, Seen, Expected; public readonly TwoFingers Gesture = new TwoFingers(); }

        readonly Dictionary<IntPtr, Device> devices = new Dictionary<IntPtr, Device>();
        readonly ushort[] usages = new ushort[16];

        /// <summary>raw: nguyên khối RAWINPUT kiểu HID. Trả về số nấc cuộn, âm là cuộn xuống, giống bánh xe chuột.</summary>
        public int Read(byte[] raw)
        {
            var handle = new IntPtr(BitConverter.ToInt64(raw, 8));
            Device d;
            if (!devices.TryGetValue(handle, out d)) devices[handle] = d = Open(Preparsed(handle));
            if (d == null) return 0;
            int size = BitConverter.ToInt32(raw, 24), count = BitConverter.ToInt32(raw, 28), ticks = 0;
            for (int i = 0; i < count && 32 + (i + 1) * size <= raw.Length; i++)
            {
                var report = new byte[size]; Buffer.BlockCopy(raw, 32 + i * size, report, 0, size);
                ticks += Report(d, report);
            }
            return ticks == 0 ? 0 : ticks * Direction();
        }

        static byte[] Preparsed(IntPtr device)
        {
            int size = 0; Native.GetRawInputDeviceInfo(device, 0x20000005, null, ref size);
            var data = new byte[size];
            return size > 0 && Native.GetRawInputDeviceInfo(device, 0x20000005, data, ref size) > 0 ? data : null;
        }

        /// <summary>Tìm các nhóm ngón tay trong mô tả của thiết bị; null nếu không phải touchpad hiểu được.</summary>
        static Device Open(byte[] preparsed)
        {
            var caps = new byte[64];
            if (preparsed == null || Native.HidP_GetCaps(preparsed, caps) < 0) return null;
            ushort n = BitConverter.ToUInt16(caps, 48); var values = new byte[72 * n];           // HIDP_VALUE_CAPS dài 72 byte
            if (n == 0 || Native.HidP_GetValueCaps(Input, values, ref n, preparsed) < 0) return null;
            var fingers = new List<ushort>(); double height = 0;
            for (int o = 0; o < 72 * n; o += 72)
                if (BitConverter.ToUInt16(values, o) == Desktop && BitConverter.ToUInt16(values, o + 56) == Y)
                {
                    fingers.Add(BitConverter.ToUInt16(values, o + 6));
                    height = BitConverter.ToInt32(values, o + 44) - BitConverter.ToInt32(values, o + 40);
                }
            return fingers.Count == 0 || height <= 0 ? null : new Device { Preparsed = preparsed, Fingers = fingers.ToArray(), Height = height };
        }

        int Report(Device d, byte[] r)
        {
            uint contacts;
            if (Native.HidP_GetUsageValue(Input, Digitizer, 0, ContactCount, out contacts, d.Preparsed, r, r.Length) < 0) return 0;
            // Có máy chia một khung thành nhiều gói: gói đầu ghi tổng số ngón, các gói sau ghi 0.
            if (contacts > 0) { d.Expected = (int)contacts; d.Seen = d.DownCount = 0; }
            foreach (ushort group in d.Fingers)
            {
                if (d.Seen >= d.Expected) break;
                d.Seen++;
                int n = usages.Length; uint id, x, y;
                if (Native.HidP_GetUsages(Input, Digitizer, group, usages, ref n, d.Preparsed, r, r.Length) < 0 || Array.IndexOf(usages, TipSwitch, 0, n) < 0) continue;
                if (Native.HidP_GetUsageValue(Input, Digitizer, group, ContactId, out id, d.Preparsed, r, r.Length) < 0
                    || Native.HidP_GetUsageValue(Input, Desktop, group, X, out x, d.Preparsed, r, r.Length) < 0
                    || Native.HidP_GetUsageValue(Input, Desktop, group, Y, out y, d.Preparsed, r, r.Length) < 0) continue;
                if (d.DownCount < d.Down.Length) d.Down[d.DownCount++] = new Finger { Id = id, X = x, Y = y };
            }
            return d.Seen < d.Expected ? 0 : d.Gesture.Frame(d.Down, d.DownCount, d.Height);
        }

        /// <summary>Theo đúng cài đặt touchpad của người dùng: mặc định vuốt lên là cuộn xuống; 0 nếu họ đã tắt cuộn hai ngón.</summary>
        static int Direction()
        {
            using (RegistryKey k = Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\Windows\CurrentVersion\PrecisionTouchPad"))
            {
                if (k == null) return 1;
                if (Equals(k.GetValue("PanEnabled"), 0)) return 0;
                object way = k.GetValue("ScrollDirection");
                return way == null || Equals(way, 0) ? 1 : -1;
            }
        }
    }
}
