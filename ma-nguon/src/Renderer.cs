using System;

namespace MeoConTro
{
    struct V3
    {
        public double X, Y, Z;
        public V3(double x, double y, double z) { X = x; Y = y; Z = z; }
        public static V3 operator +(V3 a, V3 b) { return new V3(a.X + b.X, a.Y + b.Y, a.Z + b.Z); }
        public static V3 operator -(V3 a, V3 b) { return new V3(a.X - b.X, a.Y - b.Y, a.Z - b.Z); }
        public static V3 operator *(V3 a, double k) { return new V3(a.X * k, a.Y * k, a.Z * k); }
        public double Dot(V3 b) { return X * b.X + Y * b.Y + Z * b.Z; }
        public V3 Cross(V3 b) { return new V3(Y * b.Z - Z * b.Y, Z * b.X - X * b.Z, X * b.Y - Y * b.X); }
        public V3 Unit() { double l = Math.Sqrt(Dot(this)); return l < 1e-9 ? this : this * (1 / l); }
        public static V3 Lerp(V3 a, V3 b, double t) { return a + (b - a) * t; }
    }

    /// <summary>
    /// Vẽ con vật như một vật thể 3D: mỗi bộ phận là chuỗi hình cầu, chiếu song song, có z-buffer nên tự che khuất đúng.
    /// Tọa độ vào là không gian nhìn theo H: X sang phải, Y xuống dưới, Z về phía người xem.
    /// </summary>
    sealed unsafe class Renderer
    {
        public int Size { get; private set; }
        public int[] Pixels { get; private set; }   // BGRA alpha nhân sẵn

        const int MaxBalls = 1400;
        readonly float[] bx = new float[MaxBalls], by = new float[MaxBalls], bz = new float[MaxBalls], br = new float[MaxBalls];
        readonly byte[] part = new byte[MaxBalls]; readonly float[] along = new float[MaxBalls];
        int count;

        double hpx, scale;
        int ss, big;
        float[] zbuf; short[] owner; int[] cover;

        struct Eye { public V3 C, U, V, N; public double R, Lid; }
        readonly Eye[] eyes = new Eye[2];

        struct Frame { public V3 C, X, Y, Z; public double Inv; }
        Frame headFrame, bodyFrame;
        public Skin Skin = Skin.All[0], Next;
        public double Wipe;
        /// <summary>Bàn chân trên mặt đất (trước trái, trước phải, sau trái, sau phải), theo H so với tâm cửa sổ.</summary>
        public readonly V3[] Foot = new V3[4];
        public readonly bool[] Planted = new bool[4];
        static readonly int[] SparkColors = { 0xFFD45C, 0xFFFFFF, 0xFFA0B8, 0x90DAFF };

        // Bóng dưới chân
        public double ShadowX, ShadowY, ShadowLong, ShadowWide, ShadowAngle, ShadowAlpha, GroundSin, Sheen, ToyShadow, ToyShadowX, ToyShadowY;
        public int YarnColor; V3 toyX, toyY, toyZ;
        public void SetToyFrame(V3 x, V3 y, V3 z) { toyX = x; toyY = y; toyZ = z; }

        static readonly V3 Light = new V3(-0.30, -0.72, 0.62).Unit();

        public void Begin(double hPixels)
        {
            if (hPixels != hpx)
            {
                hpx = hPixels;
                ss = Math.Max(2, Math.Min(4, (int)Math.Ceiling(190 / hPixels)));
                Size = (int)Math.Ceiling(hPixels * Config.WindowSize);
                Size += Size & 1;
                big = Size * ss;
                Pixels = new int[Size * Size];
                zbuf = new float[big * big]; owner = new short[big * big]; cover = new int[Size * Size];
                scale = hpx * ss;
            }
            count = 0;
        }

        public void Ball(V3 c, double r, int of = Part.Body, double u = 0)
        {
            if (count >= MaxBalls || r <= 0) return;
            bx[count] = (float)(c.X * scale + big * 0.5); by[count] = (float)(c.Y * scale + big * 0.5);
            bz[count] = (float)(c.Z * scale); br[count] = (float)(r * scale); part[count] = (byte)of; along[count] = (float)u;
            count++;
        }

        /// <summary>Ống thon đầu tròn từ a đến b.</summary>
        public void Limb(V3 a, double ra, V3 b, double rb, int of = Part.Body, double u0 = 0, double u1 = 1)
        {
            double len = Math.Sqrt((b - a).Dot(b - a)) * scale;
            double step = Math.Max(0.9, Math.Min(ra, rb) * scale * (Skin.Black && Next == null ? 0.22 : 0.11));   // lông sáng lộ gờ giữa các hình cầu nên xếp dày hơn
            int n = Math.Max(1, Math.Min(60, (int)Math.Ceiling(len / step)));
            for (int i = 0; i <= n; i++) { double t = (double)i / n; Ball(V3.Lerp(a, b, t), ra + (rb - ra) * t, of, u0 + (u1 - u0) * t); }
        }

        /// <summary>Hệ trục của đầu hoặc thân, để tô lông theo bề mặt. unit là độ dài một đơn vị H của khung xương.</summary>
        public void SetFrame(bool head, V3 c, V3 x, V3 y, V3 z, double unit)
        {
            var f = new Frame { C = c * scale + new V3(big * 0.5, big * 0.5, 0), X = x, Y = y, Z = z, Inv = 1 / (scale * unit) };
            if (head) headFrame = f; else bodyFrame = f;
        }

        public void SetEye(int i, V3 c, V3 u, V3 v, V3 n, double r, double lid)
        {
            eyes[i] = new Eye { C = c * scale + new V3(big * 0.5, big * 0.5, 0), U = u, V = v, N = n, R = r * scale, Lid = lid };
        }

        public void End()
        {
            int nn = big * big;
            fixed (float* zb = zbuf) fixed (short* ow = owner)
            {
                for (int i = 0; i < nn; i++) { zb[i] = float.MinValue; ow[i] = -1; }
                for (int k = 0; k < count; k++)
                {
                    float cx = bx[k] - 0.5f, cy = by[k] - 0.5f, cz = bz[k], r = br[k], r2 = r * r;
                    int y0 = Math.Max(0, (int)Math.Ceiling(cy - r)), y1 = Math.Min(big - 1, (int)Math.Floor(cy + r));
                    for (int y = y0; y <= y1; y++)
                    {
                        float dy = y - cy, w2 = r2 - dy * dy;
                        if (w2 < 0) continue;                  // mép cầu, sai số làm tròn: căn số âm trên .NET mới ra 0 và chấm nhầm một điểm ở mép hình
                        float w = (float)Math.Sqrt(w2);
                        int x0 = Math.Max(0, (int)Math.Ceiling(cx - w)), x1 = Math.Min(big - 1, (int)Math.Floor(cx + w));
                        int o = y * big + x0;
                        for (int x = x0; x <= x1; x++, o++)
                        {
                            float dx = x - cx, q = w2 - dx * dx;
                            // căn bậc hai chỉ cần khi mặt cầu có thể nằm trước
                            if (cz + r <= zb[o]) continue;
                            float z = cz + (q > 0 ? (float)Math.Sqrt(q) : 0);
                            if (z > zb[o]) { zb[o] = z; ow[o] = (short)k; }
                        }
                    }
                }
            }
            Resolve();
        }

        void Resolve()
        {
            int full = ss * ss;
            Array.Clear(cover, 0, cover.Length);
            fixed (float* zb = zbuf) fixed (short* ow = owner) fixed (int* px = Pixels) fixed (int* cv = cover)
            {
                for (int y = 0; y < Size; y++)
                    for (int x = 0; x < Size; x++)
                    {
                        int hit = 0; double r = 0, g = 0, b = 0;
                        for (int sy = 0; sy < ss; sy++)
                        {
                            int o = (y * ss + sy) * big + x * ss;
                            for (int sx = 0; sx < ss; sx++, o++)
                            {
                                int k = ow[o];
                                if (k < 0) continue;
                                hit++;
                                Shade(k, x * ss + sx + 0.5, y * ss + sy + 0.5, zb[o], ref r, ref g, ref b);
                            }
                        }
                        int i = y * Size + x;
                        cv[i] = hit;
                        if (hit == 0) { px[i] = 0; continue; }
                        int a = 255 * hit / full;
                        px[i] = a << 24 | Math.Min(a, (int)(r / full + 0.5)) << 16 | Math.Min(a, (int)(g / full + 0.5)) << 8 | Math.Min(a, (int)(b / full + 0.5));
                    }

                // Viền mảnh và bóng nằm dưới thân. Mèo đen: viền sáng như quầng quanh mèo trong video. Lông màu: viền sẫm.
                double rimAlpha = Skin.Black ? 0.30 : 0.42, rimLight = Skin.Black ? 255 : 0;
                if (Next != null) { rimAlpha += ((Next.Black ? 0.30 : 0.42) - rimAlpha) * Wipe; rimLight += ((Next.Black ? 255 : 0) - rimLight) * Wipe; }
                double ca = Math.Cos(ShadowAngle), sa = Math.Sin(ShadowAngle);
                for (int y = 0; y < Size; y++)
                    for (int x = 0; x < Size; x++)
                    {
                        int i = y * Size + x;
                        if (cv[i] == full) continue;
                        double wx = (x + 0.5 - Size * 0.5) / hpx - ShadowX, wd = ((y + 0.5 - Size * 0.5) / hpx - ShadowY) / GroundSin;
                        double lx = (wx * ca + wd * sa) / ShadowLong, ly = (wx * sa - wd * ca) / ShadowWide;
                        double q = lx * lx + ly * ly, shadow = 0;
                        if (q < 1) { double t = 1 - q; shadow = ShadowAlpha * t * t * (3 - 2 * t); }
                        if (ToyShadow > 0)
                        {
                            double tx = ((x + 0.5 - Size * 0.5) / hpx - ToyShadowX) / ToyShadow, ty = ((y + 0.5 - Size * 0.5) / hpx - ToyShadowY) / (ToyShadow * GroundSin), tq = 1 - tx * tx - ty * ty;
                            if (tq > 0) shadow = Math.Max(shadow, 0.26 * tq * tq * (3 - 2 * tq));
                        }

                        int near = 0;
                        for (int dy = -1; dy <= 1; dy++)
                            for (int dx = -1; dx <= 1; dx++)
                            {
                                int xx = x + dx, yy = y + dy;
                                if (xx >= 0 && yy >= 0 && xx < Size && yy < Size) near = Math.Max(near, cv[yy * Size + xx]);
                            }
                        double rim = rimAlpha * near / full;
                        if (shadow == 0 && rim == 0) continue;

                        // viền phủ lên bóng, tất cả dưới con vật
                        double under = rim + shadow * (1 - rim), white = rimLight * rim;
                        int p = px[i];
                        double keep = 1 - ((p >> 24) & 255) / 255.0;
                        int add = (int)(white * keep);
                        px[i] = (int)Math.Min(255, ((p >> 24) & 255) + 255 * under * keep) << 24
                            | Math.Min(255, ((p >> 16) & 255) + add) << 16 | Math.Min(255, ((p >> 8) & 255) + add) << 8 | Math.Min(255, (p & 255) + add);
                    }
            }
        }

        /// <summary>Màu đồ chơi: 0 cuộn len, 1 bóng tennis, 2 củ cà rốt, 3 lá, 4 sợi len. Hoa văn xoay theo đồ chơi khi lăn.</summary>
        int ToyColor(int what, V3 n)
        {
            if (what == 2) return 0xF0822E;
            if (what == 3) return 0x58A84A;
            if (what == 4) return YarnColor;
            double a = n.Dot(toyX), b = n.Dot(toyY), c = n.Dot(toyZ);
            if (what == 1) return Math.Abs(c - 0.55 * Math.Sin(2 * Math.Atan2(b, a))) < 0.13 ? 0xFAFAF0 : 0xC6DC3C;
            // Các lớp sợi quấn theo ba hướng khác nhau
            double wind = c > 0.35 ? a + b * 0.6 : a > 0 ? b * 0.9 + c * 0.7 : c - b * 0.8;
            return Math.Sin(wind * 24) > 0.45 ? (YarnColor >> 1) & 0x7F7F7F | 0x202020 : YarnColor;
        }

        static void Add(int c, double k, ref double r, ref double g, ref double b) { r += ((c >> 16) & 255) * k; g += ((c >> 8) & 255) * k; b += (c & 255) * k; }

        void Shade(int k, double x, double y, double z, ref double r, ref double g, ref double b)
        {
            if (part[k] == Part.Spark) { Add(SparkColors[(int)along[k]], 1, ref r, ref g, ref b); return; }
            if (part[k] == Part.Toy)
            {
                double iv = 1.0 / br[k]; V3 m = new V3((x - bx[k]) * iv, (y - by[k]) * iv, (z - bz[k]) * iv);
                Add(ToyColor((int)along[k], m), (0.58 + 0.22 * (m.Dot(Light) + 1)) * (0.84 + 0.16 * Math.Min(1, m.Z * 2)), ref r, ref g, ref b);
                return;
            }
            Skin skin = Skin;
            if (Next != null)
            {
                // Đường quét từ trên xuống, hơi gợn sóng, có một vệt sáng ở mép
                double edge = (y - bodyFrame.C.Y) / (scale * 0.46) + 1.75 - 3.5 * Wipe - 0.10 * Math.Sin(x / scale * 20);
                if (Math.Abs(edge) < 0.055) { Add(0xFFF3C8, 1, ref r, ref g, ref b); return; }
                if (edge < 0) skin = Next;
            }
            if (part[k] == Part.Head)
                for (int e = 0; e < 2; e++)
                {
                    double qx = x - eyes[e].C.X, qy = y - eyes[e].C.Y, qz = z - eyes[e].C.Z, R = eyes[e].R;
                    if (qx * qx + qy * qy + qz * qz > R * R * 1.6) continue;
                    V3 q = new V3(qx, qy, qz);
                    double u = q.Dot(eyes[e].U) / R, v = q.Dot(eyes[e].V) / R, d = Math.Sqrt(u * u + v * v);
                    if (d > 1 || q.Dot(eyes[e].N) < -0.6 * R) continue;
                    if (v > eyes[e].Lid) break;                                   // mí mắt sụp từ trên xuống
                    double hu = u + 0.22, hv = v - 0.24;
                    bool shut = !skin.Black && eyes[e].Lid < -0.2;                // lông màu: mắt nhắm là một nét sẫm
                    Add(shut ? skin.Ring : hu * hu + hv * hv < skin.GlintSize ? skin.Glint : d > skin.RingAt ? skin.Ring : d > skin.IrisAt ? skin.Iris : skin.Pupil, 1, ref r, ref g, ref b);
                    return;
                }
            double ir = 1.0 / br[k];
            double l = ((x - bx[k]) * Light.X + (y - by[k]) * Light.Y + (z - bz[k]) * Light.Z) * ir;
            if (!skin.Black)
            {
                bool head = part[k] == Part.Head || part[k] == Part.Ear;
                V3 n = new V3((x - bx[k]) * ir, (y - by[k]) * ir, (z - bz[k]) * ir), at = new V3(x, y, z) - (head ? headFrame.C : bodyFrame.C);
                Frame f = head ? headFrame : bodyFrame;
                int c = skin.Paint(part[k], along[k], at.Dot(f.X) * f.Inv, at.Dot(f.Y) * f.Inv, at.Dot(f.Z) * f.Inv, n.Dot(f.X));
                // Ánh sáng mềm, tối dần về phía dưới và ở rìa để thấy khối tròn
                Add(c, (0.58 + 0.22 * (l + 1)) * (0.84 + 0.16 * Math.Min(1, n.Z * 2)), ref r, ref g, ref b);
                return;
            }
            double s = l > 0 ? l * l * l * l * Sheen : 0, w = l > 0 ? l * 4 * Sheen : 0;
            r += 11 + w + 34 * s; g += 13 + w + 34 * s; b += 17 + w * 1.2 + 41 * s;
        }
    }
}
