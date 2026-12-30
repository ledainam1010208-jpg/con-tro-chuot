using System;
using System.IO;

namespace MeoConTro
{
    /// <summary>Vẽ một kịch bản cố định ra tệp thô để so phần lõi giữa hai hệ điều hành, không cần màn hình.</summary>
    static class CoreDump
    {
        public static void Write(string file)
        {
            using (var f = new BinaryWriter(File.Create(file)))
                foreach (Skin s in Skin.All)
                {
                    var b = new Brain(1, s); var r = new Renderer(); var t = new Trail(); const double h = 104, dt = 1 / 60.0;
                    var m = new Input { H = h, Dip = 2, DragPx = 8, L = 0, T = 0, R = 2880, B = 1800, X = 600, Y = 500 };
                    for (int i = 0; i < 420; i++)
                    {
                        double now = i * dt;                           // chạy, dừng ngồi, bấm, lăn, đổi con
                        if (now < 1) { m.X += 14; m.Y += Math.Sin(now * 6) * 5; }
                        m.Down = now > 2.6 && now < 3.6; m.Clicks = i == 157 ? 1 : 0; m.Wheel = now > 4 && now < 4.8 ? -1 : 0;
                        if (i == 330) b.Skin = Skin.All[(Array.IndexOf(Skin.All, s) + 1) % Skin.All.Length];
                        b.Step(dt, ref m); Rig.Draw(r, ref b.Pose, h); t.Step(dt, b, r, h, true);
                        if (i % 15 != 0) continue;
                        f.Write(r.Size); f.Write((float)b.CenterX); f.Write((float)b.CenterY);
                        foreach (int p in r.Pixels) f.Write(p);
                        int prints = 0; foreach (Print p in t.Prints) if (p.Level > 0) prints++;
                        f.Write(prints);
                    }
                }
        }
    }
}
