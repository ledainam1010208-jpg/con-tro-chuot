using System;
using System.IO;
using System.Text;

namespace MeoConTro
{
    /// <summary>
    /// Một kịch bản cố định chạy qua phần lõi: chạy, dừng, bấm, giữ, kéo, cuộn, đổi con, ẩn hiện, sát mép màn hình, để yên cho tự chơi.
    /// Mỗi dòng ghi dấu vân tay của trạng thái và của hình vẽ. ma-nguon/mac/src/so_khop.rs chạy đúng kịch bản này bằng Rust; sửa bên nào cũng phải sửa bên kia.
    /// </summary>
    static class KichBan
    {
        static uint state;
        static double Roll() { state = state * 1664525 + 1013904223; return (state >> 16 & 0x7FFF) / 32768.0; }

        const ulong Start = 14695981039346656037;
        static ulong Mix(ulong h, ulong v) { for (int i = 0; i < 8; i++) { h = (h ^ (v & 255)) * 1099511628211; v >>= 8; } return h; }
        static ulong Mix(ulong h, double v) { return Mix(h, (ulong)BitConverter.DoubleToInt64Bits(v)); }
        static ulong Mix(ulong h, int[] px) { foreach (int p in px) h = (h ^ (uint)p) * 1099511628211; return h; }

        static void Main(string[] args)
        {
            var text = new StringBuilder();
            for (int who = 0; who < Skin.All.Length; who++) Play(text, who, new[] { 78.0, 104, 156, 104, 208 }[who]);
            for (int who = 0; who < Skin.All.Length; who++) Sit(text, who);
            File.WriteAllText(args[0], text.ToString());
            Console.WriteLine("đã ghi " + args[0]);
        }

        static void Play(StringBuilder text, int who, double h)
        {
            state = (uint)(who * 7919 + 17);
            var b = new Brain(who * 31 + 5, Skin.All[who]); var r = new Renderer(); var t = new Trail(); ulong hash = Start;
            var m = new Input { H = h, Dip = h / 52, DragPx = 8, L = 0, T = 0, R = 2048, B = 1536, X = 900, Y = 700 };
            int act = 1, drawn = 0; double left = 1, dx = 0, dy = 0;
            for (int frame = 0; frame < 9000; frame++)
            {
                double dt = act == 8 ? 0.05 : 1 / 60.0 * (0.8 + 0.4 * Roll());
                m.Clicks = 0; m.Wheel = 0; left -= dt;
                if (left <= 0)
                {
                    m.Down = m.Hide = false; dx = dy = 0; act = (int)(Roll() * 9); left = 0.2 + Roll();
                    double a = Roll() * 2 * Math.PI, speed = h * (1 + 18 * Roll());
                    if (act == 0 || act == 4) { dx = Math.Cos(a) * speed; dy = Math.Sin(a) * speed; }
                    if (act == 1) left *= 2.5;
                    if (act == 2 || act == 3 || act == 4) m.Clicks = 1;
                    if (act == 3 || act == 4) m.Down = true;
                    if (act == 6) m.Hide = true;
                    if (act == 7) b.Skin = Skin.All[(int)(Roll() * 5)];
                    if (act == 8) left = 14 + 6 * Roll();
                }
                if (act == 2 && Roll() < 0.06) m.Clicks = 1;
                if (act == 5 && Roll() < 0.3) m.Wheel = (frame / 40 & 1) == 0 ? -1 : 1;
                m.X = Math.Max(0, Math.Min(2047, m.X + dx * dt)); m.Y = Math.Max(0, Math.Min(1535, m.Y + dy * dt));
                b.Step(dt, ref m);
                hash = Mix(Mix(Mix(Mix(hash, b.CenterX), b.CenterY), b.Alpha), b.Yaw);
                hash = Mix(Mix(Mix(Mix(Mix(hash, b.Pose.Yaw), b.Pose.Phase), b.Pose.Sit), b.Pose.ToyRoll), b.Pose.HeadYaw);
                bool draw = frame % 5 == 0;
                if (draw) Rig.Draw(r, ref b.Pose, h);
                t.Step(dt, b, r, h, draw);
                if (!draw || ++drawn % 4 != 0) continue;
                ulong pic = Mix(Start, r.Pixels); int prints = 0;
                foreach (Print p in t.Prints) if (p.Level > 0) { prints++; pic = Mix(pic, p.Pixels); pic = Mix(Mix(Mix(pic, p.X), p.Y), (ulong)p.Level); }
                text.Append(Skin.All[who].Id).Append(' ').Append(frame).Append(' ').Append(act).Append(' ').Append(b.Active ? 1 : 0).Append(' ').Append(prints).Append(' ').Append(hash.ToString("x16")).Append(' ').Append(pic.ToString("x16")).Append('\n');
            }
        }

        sealed class Seat : Sitter
        {
            readonly Renderer r = new Renderer();
            public Seat(Skin s, int seed) : base(s, seed) { }
            public ulong Step(ulong h, double dt, double dx, double dy, bool hover, bool outside, bool still)
            {
                Advance(dt, dx, dy, hover, outside, still); h = Mix(h, Opacity);
                if (Gone || !Moved()) return h;
                Pose p = Take(); Rig.Draw(r, ref p, Height * 2); return Mix(h, r.Pixels);
            }
        }

        static void Sit(StringBuilder text, int who)
        {
            state = (uint)(who * 131 + 3); var s = new Seat(Skin.All[who], who * 7 + 3); bool hover = false, outside = who % 2 == 0; double x = 0, y = 0; ulong h = Start;
            for (int i = 0; i < 900; i++)
            {
                if (Roll() < 0.02) hover = !hover;
                if (Roll() < 0.01) outside = !outside;
                x += Roll() * 40 - 20; y += Roll() * 20 - 10;
                h = s.Step(h, 1 / 30.0, x, y, hover, outside, i > 800);
                if (i % 50 == 49) text.Append("ngoi ").Append(Skin.All[who].Id).Append(' ').Append(i).Append(' ').Append(h.ToString("x16")).Append('\n');
            }
            for (int k = 0; k < Sitter.TrackCount; k++) { double a, c, o; Print p = Sitter.Track(Skin.All[who], k, 2, out a, out c, out o); h = Mix(Mix(Mix(Mix(h, p.Pixels), a), c), o); }
            text.Append("dau ").Append(Skin.All[who].Id).Append(' ').Append(h.ToString("x16")).Append('\n');
        }
    }
}
