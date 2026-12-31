using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Runtime.InteropServices;

namespace MeoConTro
{
    /// <summary>Kịch bản chuột giả, dùng chung cho cửa sổ thử, bảng ảnh và tự kiểm tra.</summary>
    static class Demo
    {
        public static readonly string[] Names = { "Chạy 8 hướng", "Dừng rồi ngồi", "Lăn tới (cuộn xuống)", "Lăn lùi (cuộn lên)", "Vỗ một lần", "Giữ nút, vỗ lặp", "Qua ô nhập chữ", "Để yên rồi tự chơi" };

        /// <summary>Đặt P (theo H, quanh gốc 0), nút, nấc cuộn cho thời điểm t của kịch bản.</summary>
        public static void Script(int which, double t, out double x, out double y, out bool down, out bool wheel, out bool hide)
        {
            x = y = 0; down = wheel = hide = false;
            switch (which)
            {
                case 0:     // đường bát giác, mỗi cạnh 0,9 giây
                    double k = (t / 0.9) % 8; int side = (int)k;
                    for (int i = 0; i < side; i++) { x += Math.Cos(i * Math.PI / 4) * 3.4; y += Math.Sin(i * Math.PI / 4) * 3.4; }
                    x += Math.Cos(side * Math.PI / 4) * 3.4 * (k - side) - 1.7; y += Math.Sin(side * Math.PI / 4) * 3.4 * (k - side) - 4.1;
                    break;
                case 1: { double u = t % 4.5; x = u < 1.2 ? 3 - u * 5 : -3 + Math.Max(0, u - 3.6) * 6.67; break; }
                case 2: case 3: wheel = t % 5 < 3.0; break;
                case 4: down = t % 1.2 < 0.09; break;
                case 5: down = t % 3.5 < 2.4; break;
                case 6: { double u = t % 3; x = Math.Sin(u / 3 * Math.PI * 2) * 3; hide = Math.Abs(x) < 1.2; break; }
            }
        }

        public static int WheelSign(int which) { return which == 3 ? 1 : -1; }

        // ---------- Bảng 25 tư thế để đối chiếu với Khung-hinh.png ----------

        sealed class Run
        {
            public readonly Brain B; public Input M;
            public Run(double h, Skin skin) { B = new Brain(1, skin); M = new Input { H = h, Dip = h / Config.HeightDip, DragPx = 4, L = -1e6, T = -1e6, R = 1e6, B = 1e6 }; }
            /// <summary>Chạy t giây với vận tốc (H/giây) theo góc độ.</summary>
            public Run Go(double t, double deg = 0, double speed = 0, bool down = false, int wheel = 0, bool hide = false)
            {
                const double dt = 1 / 240.0;
                for (int n = (int)Math.Round(t / dt), i = 0; i < n; i++)
                {
                    M.X += Math.Cos(deg * Math.PI / 180) * speed * dt * M.H; M.Y += Math.Sin(deg * Math.PI / 180) * speed * dt * M.H;
                    M.Clicks = down && !M.Down ? 1 : 0; M.Down = down; M.Wheel = i % 12 == 0 ? wheel : 0; M.Hide = hide;
                    B.Step(dt, ref M);
                }
                return this;
            }
        }

        static Run Rolled(Run r, double deg)
        {
            r.Go(0.4, 14, 3).Go(0.5);
            double turned = 0, last = 0;
            while (turned < deg) { r.Go(1 / 240.0, wheel: -1); double d = r.B.Pose.Roll - last; last = r.B.Pose.Roll; if (d < -3) d += Math.PI * 2; turned += d * 180 / Math.PI; }
            return r;
        }

        static Run Cell(int i, double h, Skin skin)
        {
            var r = new Run(h, skin);
            switch (i)
            {
                case 0: return r.Go(0.6, -60, 3).Go(0.25);
                case 1: return r.Go(0.755, 6, 15);
                case 2: return r.Go(0.70, 118, 9);
                case 3: return r.Go(0.62, 188, 3);
                case 4: return r.Go(0.6, 78, 3).Go(0.3);
                case 5: return Rolled(r, 362);
                case 6: return Rolled(r, 108);
                case 7: return Rolled(r, 215);
                case 8: return Rolled(r, 262);
                case 9: return Rolled(r, 722);
                case 10: return r.Go(0.6, 176, 3).Go(0.40);
                case 11: return r.Go(0.6, 176, 3).Go(0.70);
                case 12: return r.Go(0.6, 176, 3).Go(0.76);
                case 13: return r.Go(0.6, 176, 3).Go(0.82);
                case 14: return r.Go(0.6, 176, 3).Go(1.10);
                case 15: return r.Go(0.7, 90, 2.5);
                case 16: return r.Go(0.7, 90, 2.5).Go(0.07, 90, 2.5, hide: true);
                case 17: return r.Go(0.7, 90, 2.5).Go(0.4, 90, 2.5, hide: true);
                case 18: return r.Go(0.7, -56, 2.5, hide: true).Go(0.055, -56, 2.5);
                case 19: return r.Go(0.7, -56, 2.5, hide: true).Go(0.35, -56, 1);
                case 20: return r.Go(0.6, 135, 3).Go(0.3);
                case 21: return r.Go(0.6, 135, 3).Go(0.3).Go(0.066, down: true);
                case 22: return r.Go(0.6, 135, 3).Go(0.3).Go(0.135, down: true);
                case 23: return r.Go(0.6, 135, 3).Go(0.3).Go(0.28, down: true);
                default: return r.Go(0.6, 135, 3).Go(0.3).Go(0.38, down: true);
            }
        }

        public static void Sheet(string file, bool dark, Skin skin)
        {
            const int W = 256, HH = 226; const double h = 132;
            using (var bmp = new Bitmap(W * 5 + 60, HH * 5 + 60, PixelFormat.Format32bppPArgb))
            using (var g = Graphics.FromImage(bmp))
            {
                g.SmoothingMode = SmoothingMode.AntiAlias;
                g.Clear(dark ? Color.FromArgb(24, 26, 30) : Color.FromArgb(214, 214, 209));
                var ren = new Renderer();
                for (int i = 0; i < 25; i++)
                {
                    var r = Cell(i, h, skin);
                    int x = 10 + (i % 5) * (W + 10), y = 10 + (i / 5) * (HH + 10);
                    g.SetClip(new Rectangle(x, y, W, HH));
                    // đặt khung sao cho cả mèo và chấm nằm giữa ô
                    double cx = x + W / 2.0 - r.B.Pose.DotX * h * 0.35, cy = y + HH / 2.0 + 14 - r.B.Pose.DotY * h * 0.25;
                    Rig.Draw(ren, ref r.B.Pose, h);
                    Blit(g, ren.Pixels, ren.Size, (int)Math.Round(cx), (int)Math.Round(cy), r.B.Alpha);
                    if (r.B.Alpha > 0.5 || i == 18) Dot(g, cx + r.B.Pose.DotX * h, cy + r.B.Pose.DotY * h, h);
                    g.ResetClip();
                }
                bmp.Save(file, ImageFormat.Png);
            }
        }

        public static void Dot(Graphics g, double x, double y, double h)
        {
            float d = (float)(h * Config.DotDiameter), rim = Math.Max(0.8f, d * 0.10f);
            using (var w = new SolidBrush(Color.FromArgb(150, 255, 255, 255))) g.FillEllipse(w, (float)x - d / 2 - rim, (float)y - d / 2 - rim, d + 2 * rim, d + 2 * rim);
            g.FillEllipse(Brushes.Black, (float)x - d / 2, (float)y - d / 2, d, d);
        }

        public static void Blit(Graphics g, int[] pixels, int size, int cx, int cy, double alpha)
        {
            if (alpha <= 0) return;
            var pin = GCHandle.Alloc(pixels, GCHandleType.Pinned);
            try
            {
                using (var b = new Bitmap(size, size, size * 4, PixelFormat.Format32bppPArgb, pin.AddrOfPinnedObject()))
                using (var at = new ImageAttributes())
                {
                    at.SetColorMatrix(new ColorMatrix { Matrix33 = (float)alpha });
                    g.InterpolationMode = InterpolationMode.NearestNeighbor;
                    g.PixelOffsetMode = PixelOffsetMode.Half;
                    g.DrawImage(b, new Rectangle(cx - size / 2, cy - size / 2, size, size), 0, 0, size, size, GraphicsUnit.Pixel, at);
                    g.PixelOffsetMode = PixelOffsetMode.Default;
                }
            }
            finally { pin.Free(); }
        }
    }
}
