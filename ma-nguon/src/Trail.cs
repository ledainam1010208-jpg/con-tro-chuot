using System;

namespace MeoConTro
{
    /// <summary>Một dấu chân nằm yên trên màn hình và mờ dần.</summary>
    sealed class Print
    {
        public const int Levels = 16;
        public double X, Y, Age;        // tâm dấu, pixel thật
        public int[] Pixels;            // BGRA alpha nhân sẵn
        public int Size, Level;         // Level: độ đậm 0..Levels
        public bool Fresh;              // vừa đặt, chưa đưa lên màn hình
    }

    /// <summary>Đặt dấu chân đúng lúc và đúng chỗ bàn chân chạm đất.</summary>
    sealed class Trail
    {
        public readonly Print[] Prints = new Print[32];
        readonly bool[] was = { true, true, true, true };
        int next;

        public Trail() { for (int i = 0; i < Prints.Length; i++) Prints[i] = new Print(); }

        /// <summary>Còn dấu nào đang hiện không.</summary>
        public bool Any { get { return Array.Exists(Prints, p => p.Level > 0); } }

        public void Clear() { foreach (Print p in Prints) { p.Level = 0; p.Fresh = false; } }

        /// <summary>drawn: khung hình này có vẽ con vật, tức là vị trí bàn chân trong r là mới.</summary>
        public void Step(double dt, Brain b, Renderer r, double h, bool drawn)
        {
            foreach (Print p in Prints)
            {
                if (p.Level == 0) continue;
                p.Age += dt;
                p.Level = (int)Math.Ceiling(Print.Levels * Math.Min(1, (Config.PrintLife - p.Age) / (Config.PrintLife - Config.PrintHold)));
                if (p.Level < 0) p.Level = 0;
            }
            if (!drawn) return;
            bool walking = b.Pose.Move > 0.3 && b.Pose.Curl < 0.1 && b.Alpha > 0.6;
            for (int i = 0; i < 4; i++)
            {
                bool landed = r.Planted[i] && !was[i];
                was[i] = r.Planted[i];
                if (!landed || !walking) continue;
                double x = b.CenterX + r.Foot[i].X * h, y = b.CenterY + r.Foot[i].Y * h, gap = Config.PrintGap * h;
                // Đi chậm thì chân sau giẫm lên dấu chân trước: không chồng dấu. Hai chân chạm đất cùng lúc (thỏ) thì giữ cả hai.
                if (Array.Exists(Prints, p => p.Level > 0 && p.Age > 0 && p.Age < 0.5 && (p.X - x) * (p.X - x) + (p.Y - y) * (p.Y - y) < gap * gap)) continue;
                Print q = Prints[next]; next = (next + 1) % Prints.Length;
                q.X = x; q.Y = y; q.Age = 0; q.Level = Print.Levels; q.Fresh = true;
                Stamp(q, b.Pose.Shown, i, b.Yaw + (i % 2 == 0 ? -0.12 : 0.12), h);
            }
        }

        // Hình dấu chân: các elip (tới trước, sang phải, bán kính dọc, bán kính ngang), đơn vị là cỡ bàn chân.
        static readonly double[][] CatPaw = { new[] { -0.36, 0, 0.40, 0.52 }, new[] { 0.24, -0.76, 0.24, 0.19 }, new[] { 0.68, -0.29, 0.26, 0.20 }, new[] { 0.68, 0.29, 0.26, 0.20 }, new[] { 0.24, 0.76, 0.24, 0.19 } };
        static readonly double[][] DogPaw = { new[] { -0.40, 0, 0.40, 0.54 }, new[] { 0.20, -0.74, 0.30, 0.20 }, new[] { 0.66, -0.29, 0.31, 0.20 }, new[] { 0.66, 0.29, 0.31, 0.20 }, new[] { 0.20, 0.74, 0.30, 0.20 },
                                              new[] { 1.12, -0.32, 0.11, 0.08 }, new[] { 1.12, 0.32, 0.11, 0.08 } };
        static readonly double[][] RabbitFront = { new[] { 0.0, 0, 0.46, 0.29 } }, RabbitHind = { new[] { 0.0, 0, 1.15, 0.46 } };

        public static void Stamp(Print p, Skin skin, int foot, double angle, double h)
        {
            double[][] shape = skin.Kind == Kind.Dog ? DogPaw : skin.Kind == Kind.Cat ? CatPaw : foot < 2 ? RabbitFront : RabbitHind;
            double unit = h * (skin.Kind == Kind.Cat ? 0.094 : 0.104), ca = Math.Cos(angle), sa = Math.Sin(angle);
            int size = (int)Math.Ceiling(unit * 2.7) + 2, color = skin.PrintColor(foot); const int S = 5;
            if (p.Pixels == null || p.Size != size) { p.Size = size; p.Pixels = new int[size * size]; }
            for (int y = 0; y < size; y++)
                for (int x = 0; x < size; x++)
                {
                    int ink = 0, halo = 0;
                    for (int k = 0; k < S * S; k++)
                    {
                        double dx = (x + (k % S + 0.5) / S - size / 2.0) / unit, dy = (y + (k / S + 0.5) / S - size / 2.0) / unit / 0.82;   // mặt đất nhìn chếch nên dẹt nhẹ
                        double u = dx * ca + dy * sa, w = dy * ca - dx * sa; bool isInk = false, isHalo = false;
                        foreach (double[] e in shape)
                        {
                            double a = u - e[0], c = w - e[1];
                            isInk |= a * a / (e[2] * e[2]) + c * c / (e[3] * e[3]) < 1;
                            isHalo |= a * a / ((e[2] + 0.10) * (e[2] + 0.10)) + c * c / ((e[3] + 0.10) * (e[3] + 0.10)) < 1;
                        }
                        if (isInk) ink++; else if (isHalo) halo++;
                    }
                    // Quầng sáng rất nhạt quanh dấu để vẫn thấy trên nền tối.
                    double ai = 0.70 * ink / (S * S), ah = 0.16 * halo / (S * S), al = 255 * (ai + ah);
                    int A = (int)al;
                    p.Pixels[y * size + x] = A << 24 | Math.Min(A, (int)(((color >> 16) & 255) * ai + 255 * ah)) << 16
                        | Math.Min(A, (int)(((color >> 8) & 255) * ai + 255 * ah)) << 8 | Math.Min(A, (int)((color & 255) * ai + 255 * ah));
                }
        }
    }
}
