using System;

namespace MeoConTro
{
    /// <summary>Trạng thái tư thế đã trộn; mọi trọng số trong khoảng 0..1.</summary>
    struct Pose
    {
        public double Yaw;                  // hướng thân trên màn hình: 0 = phải, 90° = xuống
        public double HeadYaw, HeadPitch;
        public double Phase, Move, Run;     // pha bước chân, biên độ bước, mức chạy
        public double Sit;
        public double Curl, Roll;           // cuộn tròn và góc lăn
        public double Wind, Strike;         // giơ chân và vỗ
        public int Paw;                     // +1 chân trước trái, -1 chân trước phải
        public double TailSwing, TailFlick;
        public double Lid;                  // 1 = mở mắt, 0 = nhắm
        public double DotX, DotY;           // chấm so với tâm mèo, theo H
        public Skin Skin, Next;             // con đang hiện; Next khác null khi đang đổi con
        public double AimX, AimY;           // chỗ vỗ chân: con trỏ, hoặc đồ chơi khi đang chơi
        public double Crouch, Wiggle, Eat;  // rình mồi, lắc mông, cúi gặm
        public Toy Toy;
        public V3 ToyAt;                    // tâm đồ chơi so với tâm con vật trên mặt đất: phải, về phía người xem, lên cao
        public double ToyDir, ToyRoll, ToySize, ToyLeft;
        public double Wipe, Spark;          // tiến độ quét lông và đốm sáng, 0..1
        public Skin Shown { get { return Next != null && Wipe >= 0.5 ? Next : Skin; } }
    }

    enum Toy { None, Yarn, Ball, Carrot }

    /// <summary>Khung xương 3D, dùng chung cho mèo, chó và thỏ. Trục thân: X tới trước, Y sang trái, Z lên trên, đơn vị H.</summary>
    static class Rig
    {
        const double Elev = 24 * Math.PI / 180;    // máy quay nhìn hơi chếch từ trên xuống
        static readonly double SinE = Math.Sin(Elev), CosE = Math.Cos(Elev);
        const double BallZ = 0.335;
        const double Grow = 1.07;

        struct View
        {
            public double CosY, SinY, CosR, SinR;
            public V3 Turn(V3 p)    // hướng: xoay lăn rồi xoay thân rồi chiếu
            {
                double x = p.X * CosR + p.Z * SinR, z = -p.X * SinR + p.Z * CosR;
                double wx = x * CosY + p.Y * SinY, wd = x * SinY - p.Y * CosY;
                return new V3(wx, wd * SinE - z * CosE, wd * CosE + z * SinE);
            }
            public V3 At(V3 p)
            {
                V3 v = Turn(p - new V3(0, 0, BallZ));
                return new V3(v.X, v.Y + (0.5 - BallZ) * CosE, v.Z) * Grow;
            }
        }

        static double Lerp(double a, double b, double t) { return a + (b - a) * t; }
        static double Clamp(double v, double a, double b) { return v < a ? a : v > b ? b : v; }
        static V3 P(double x, double y, double z) { return new V3(x, y, z); }

        /// <summary>Các khớp chính ở bốn tư thế đứng, chạy, ngồi, cuộn; bán kính ở ba tư thế đứng, ngồi, cuộn.</summary>
        sealed class Build { public V3[] Hip, Mid, Chest, Head; public double[] RHip, RMid, RChest, RNeck; public double RJoin; }

        static readonly Build CatBuild = new Build
        {
            Hip = new[] { P(-0.20, 0, 0.325), P(-0.25, 0, 0.32), P(-0.060, 0, 0.215), P(-0.05, 0, 0.32) },
            Mid = new[] { P(-0.03, 0, 0.330), P(-0.03, 0, 0.32), P(-0.030, 0, 0.325), P(-0.03, 0, 0.36) },
            Chest = new[] { P(0.13, 0, 0.350), P(0.17, 0, 0.335), P(0.035, 0, 0.440), P(0.05, 0, 0.32) },
            Head = new[] { P(0.250, 0, 0.610), P(0.33, 0, 0.560), P(0.080, 0, 0.675), P(0.185, 0, 0.415) },
            RHip = new[] { 0.160, 0.236, 0.275 }, RMid = new[] { 0.145, 0.205, 0.295 }, RChest = new[] { 0.160, 0.156, 0.265 }, RNeck = new[] { 0.152, 0.138, 0.230 }, RJoin = 0.172
        };
        static readonly Build DogBuild = new Build     // chân cao hơn, ngực nở
        {
            Hip = new[] { P(-0.20, 0, 0.360), P(-0.25, 0, 0.35), P(-0.060, 0, 0.215), P(-0.05, 0, 0.32) },
            Mid = new[] { P(-0.03, 0, 0.370), P(-0.03, 0, 0.35), P(-0.030, 0, 0.330), P(-0.03, 0, 0.36) },
            Chest = new[] { P(0.13, 0, 0.390), P(0.17, 0, 0.370), P(0.035, 0, 0.455), P(0.05, 0, 0.32) },
            Head = new[] { P(0.230, 0, 0.690), P(0.31, 0, 0.640), P(0.070, 0, 0.730), P(0.170, 0, 0.415) },
            RHip = new[] { 0.152, 0.228, 0.275 }, RMid = new[] { 0.148, 0.205, 0.295 }, RChest = new[] { 0.172, 0.170, 0.265 }, RNeck = new[] { 0.150, 0.142, 0.230 }, RJoin = 0.160
        };
        static readonly Build RabbitBuild = new Build  // mông to, ngực nhỏ, đầu thấp để chừa chỗ cho tai
        {
            Hip = new[] { P(-0.13, 0, 0.235), P(-0.19, 0, 0.265), P(-0.055, 0, 0.215), P(-0.05, 0, 0.32) },
            Mid = new[] { P(-0.02, 0, 0.250), P(-0.01, 0, 0.280), P(-0.025, 0, 0.305), P(-0.03, 0, 0.36) },
            Chest = new[] { P(0.10, 0, 0.275), P(0.16, 0, 0.290), P(0.035, 0, 0.400), P(0.05, 0, 0.32) },
            Head = new[] { P(0.175, 0, 0.475), P(0.255, 0, 0.460), P(0.075, 0, 0.570), P(0.170, 0, 0.405) },
            RHip = new[] { 0.205, 0.226, 0.275 }, RMid = new[] { 0.185, 0.196, 0.295 }, RChest = new[] { 0.142, 0.142, 0.265 }, RNeck = new[] { 0.125, 0.120, 0.215 }, RJoin = 0.145
        };

        static V3 Mix(V3[] j, ref Pose p) { return V3.Lerp(V3.Lerp(V3.Lerp(j[0], j[1], p.Run), j[2], p.Sit), j[3], p.Curl); }
        static double Mix(double[] r, ref Pose p) { return Mix(r[0], r[1], r[2], ref p); }
        static double Mix(double stand, double sit, double ball, ref Pose p) { return Lerp(Lerp(stand, sit, p.Sit), ball, p.Curl); }

        public static void Draw(Renderer r, ref Pose p, double hpx)
        {
            Skin skin = p.Shown;                                     // dáng đổi giữa chừng, lúc cả hai đều là quả cầu
            r.Begin(hpx); r.Skin = p.Skin; r.Next = p.Next; r.Wipe = p.Wipe;
            Build j = skin.Kind == Kind.Dog ? DogBuild : skin.Kind == Kind.Rabbit ? RabbitBuild : CatBuild;
            bool hops = skin.Kind == Kind.Rabbit;
            var v = new View { CosY = Math.Cos(p.Yaw), SinY = Math.Sin(p.Yaw), CosR = Math.Cos(p.Roll), SinR = Math.Sin(p.Roll) };
            double ground = (1 - p.Curl);
            double beat = Math.Sin(p.Phase * 4 * Math.PI) * p.Move * ground;
            double bob = hops ? 0 : beat * Lerp(0.012, 0.030, p.Run);
            // Thỏ nhảy: cả thân rời đất, đầu chồm lên lúc bật và chúi xuống lúc chạm đất.
            double cycle = p.Phase * 2 * Math.PI, hop = hops ? Math.Max(0, Math.Sin(cycle)) * p.Move * ground * Lerp(0.050, 0.120, p.Run) : 0;
            double tilt = hops ? Math.Cos(cycle) * p.Move * ground * 0.045 : 0;

            // Đích vỗ: điểm trên đường nhìn đi qua mép chấm, đổi ngược về tọa độ thân.
            V3 paw = StrikePoint(ref p, v);
            double up = Clamp((paw.Z - 0.30) / 0.35, 0, 1), k = p.Strike, w = p.Wind;
            double dip = k * (1 - up), rear = k * up;

            // Thân
            V3 hip = Mix(j.Hip, ref p) + P(0, 0, bob + hop - tilt * 0.5);
            V3 mid = Mix(j.Mid, ref p) + P(0.02 * k, 0, bob * 0.5 + hop - 0.03 * dip + 0.05 * rear);
            V3 chest = Mix(j.Chest, ref p) + P(0.045 * dip - 0.03 * w, 0, -bob * 0.8 + hop + tilt - 0.075 * dip + 0.11 * rear + 0.02 * w);
            V3 head = Mix(j.Head, ref p) + P(0.02 * dip - 0.085 * w, -p.Paw * 0.02 * w, -bob * 0.4 + hop + tilt - 0.085 * dip + 0.09 * rear + 0.035 * w);
            if (p.Crouch > 0 || p.Eat > 0)
            {
                double c = p.Crouch, e = p.Eat, sway = p.Wiggle * 0.035 * c;
                hip = hip + P(0, sway, 0.015 * c); mid = mid + P(0, sway * 0.5, -0.02 * c);
                chest = chest + P(0.02 * c, 0, -0.075 * c - 0.05 * e);
                head = head + P(0.03 * c + 0.07 * e, 0, -0.12 * c - (head.Z - 0.235) * e);
            }
            double rHip = Mix(j.RHip, ref p), rMid = Mix(j.RMid, ref p), rChest = Mix(j.RChest, ref p), rNeck = Mix(j.RNeck, ref p);

            V3 spine = (chest - hip).Unit(), back = P(-spine.Z, 0, spine.X);
            r.SetFrame(false, v.At(mid), v.Turn(spine), v.Turn(P(0, 1, 0)), v.Turn(back), Grow);
            Limb(r, v, hip, rHip, mid, rMid);
            Limb(r, v, mid, rMid, chest, rChest);
            V3 neck = V3.Lerp(chest, head, 0.55);
            Limb(r, v, chest, rChest, neck, rNeck);
            Limb(r, v, neck, rNeck, head, j.RJoin);

            DrawHead(r, v, ref p, head, dip + 0.30 * p.Crouch + 0.75 * p.Eat, skin);
            DrawToy(r, ref p, skin);
            DrawLegs(r, v, ref p, hip, chest, paw, skin.Kind, hop);
            if (hops) r.Ball(v.At(hip + P(-rHip * 0.90, 0, 0.035)), 0.078 * Grow, Part.Tail);   // đuôi bông
            else DrawTail(r, v, ref p, hip, rHip, skin.Kind == Kind.Dog);

            // Đốm sáng bắn ra khi đổi con, một nửa bay phía sau
            if (p.Spark > 0)
                for (int i = 0; i < 14; i++)
                {
                    double a = i * 2 * Math.PI / 14 + 0.35 * (i % 3), go = 1 - (1 - p.Spark) * (1 - p.Spark), far = 0.30 + (0.42 + 0.14 * (i % 3)) * go;
                    r.Ball(new V3(Math.Cos(a) * far, Math.Sin(a) * far * 0.9 + (0.5 - BallZ) * CosE - 0.10 * go, i % 2 == 0 ? 0.7 : -0.7), (0.030 + 0.014 * (i % 2)) * Math.Sqrt(1 - p.Spark), Part.Spark, i % 4);
                }

            // Bóng: elip mềm nằm trên mặt đất, lệch nhẹ sang phải như đèn trong video, co lại khi mèo nhấc người.
            r.GroundSin = SinE * Grow;
            r.ShadowAngle = p.Yaw;
            double lift = 1 - 0.12 * w - 0.10 * rear - 0.8 * Math.Max(0, bob) - 1.8 * hop;
            r.ShadowLong = Mix(0.47, 0.40, 0.40, ref p) * lift * Grow; r.ShadowWide = Mix(0.27, 0.34, 0.36, ref p) * lift * Grow;
            r.ShadowX = 0.11; r.ShadowY = (0.5 * CosE + 0.015) * Grow;
            r.ShadowAlpha = 0.24 * lift; r.Sheen = 0.5 + 0.5 * p.Curl;
            r.End();
        }

        static void Limb(Renderer r, View v, V3 a, double ra, V3 b, double rb, int part = Part.Body, double u0 = 0, double u1 = 1)
        {
            r.Limb(v.At(a), ra * Grow, v.At(b), rb * Grow, part, u0, u1);
        }

        static V3 StrikePoint(ref Pose p, View v)
        {
            double len = Math.Sqrt(p.AimX * p.AimX + p.AimY * p.AimY);
            double stop = Math.Max(0, 1 - (Config.DotDiameter / 2 + 0.070) / Math.Max(len, 0.2));   // dừng sát vành chấm
            double sx = p.AimX * stop / Grow, sy = p.AimY * stop / Grow - 0.5 * CosE;              // sy tính từ mặt đất tại gốc
            double wd = Clamp((sy + 0.06 * CosE) / SinE, -0.22, 0.60);
            double z = Clamp((wd * SinE - sy) / CosE, 0.05, 1.05);
            return P(sx * v.CosY + wd * v.SinY, sx * v.SinY - wd * v.CosY, z);
        }

        /// <summary>Điểm trên mặt đất (phải, về phía người xem, cao) đổi ra màn hình, theo H so với tâm con vật.</summary>
        public static V3 Ground(V3 g) { return new V3(g.X, g.Y * SinE - g.Z * CosE + 0.5 * CosE, g.Y * CosE + (g.Z - BallZ) * SinE) * Grow; }

        public static double ToyRadius(Toy t) { return t == Toy.Yarn ? 0.115 : t == Toy.Ball ? 0.090 : 0.055; }

        static void DrawToy(Renderer r, ref Pose p, Skin skin)
        {
            r.ToyShadow = 0;
            if (p.Toy == Toy.None || p.ToySize <= 0) return;
            double k = p.ToySize, rad = ToyRadius(p.Toy) * k;
            var v = new View { CosY = Math.Cos(p.ToyDir), SinY = Math.Sin(p.ToyDir), CosR = Math.Cos(p.ToyRoll), SinR = Math.Sin(p.ToyRoll) };
            V3 c = p.ToyAt, along = P(Math.Cos(p.ToyDir), Math.Sin(p.ToyDir), 0), across = P(-along.Y, along.X, 0), foot = Ground(P(c.X, c.Y, 0));
            r.YarnColor = skin.YarnColor;
            r.SetToyFrame(v.Turn(P(1, 0, 0)), v.Turn(P(0, 1, 0)), v.Turn(P(0, 0, 1)));
            r.ToyShadowX = foot.X + 0.03; r.ToyShadowY = foot.Y; r.ToyShadow = (p.Toy == Toy.Carrot ? 0.17 * p.ToyLeft + 0.05 : rad * 1.25) * k * (1 - 0.5 * Math.Min(1, c.Z));
            if (p.Toy == Toy.Carrot)
            {
                // Củ nằm ngang trước mặt, bị gặm ngắn dần từ phía chóp, chỗ gặm luôn ở trước miệng
                double len = 0.30 * p.ToyLeft;
                V3 tip = c - across * (0.10 * p.ToyLeft), top = tip + across * len; double thin = 0.054 - 0.036 * p.ToyLeft;
                r.Limb(Ground(tip), thin * k * Grow, Ground(top), 0.056 * k * Grow, Part.Toy, 2, 2);
                for (int i = -1; i <= 1; i++) r.Limb(Ground(top), 0.018 * k * Grow, Ground(top + across * 0.12 + along * (i * 0.05) + P(0, 0, 0.05 + 0.03 * (i & 1))), 0.012 * k * Grow, Part.Toy, 3, 3);
                return;
            }
            r.Ball(Ground(c), rad * Grow, Part.Toy, p.Toy == Toy.Yarn ? 0 : 1);
            if (p.Toy != Toy.Yarn) return;
            // Sợi len lòng thòng phía ngoài
            V3 at = P(c.X, c.Y, 0.012) + along * (rad * 0.7);
            for (int i = 1; i <= 5; i++)
            {
                V3 to = P(c.X, c.Y, 0.012) + along * (rad * 0.7 + 0.034 * i * k) + across * (0.035 * Math.Sin(i * 1.1 + p.ToyRoll * 0.4) * k);
                r.Limb(Ground(at), 0.013 * Grow * k, Ground(to), 0.013 * Grow * k, Part.Toy, 4, 4); at = to;
            }
        }

        static void DrawHead(Renderer r, View v, ref Pose p, V3 h, double dip, Skin skin)
        {
            double yaw = p.HeadYaw * (1 - p.Curl), pitch = p.HeadPitch + 0.42 * dip - 0.12 * p.Wind + 0.35 * p.Curl;
            double roll = p.Paw * (0.16 * p.Wind - 0.05 * p.Strike);
            double cy = Math.Cos(yaw), sy = Math.Sin(yaw), cp = Math.Cos(pitch), sp = Math.Sin(pitch), cr = Math.Cos(roll), sr = Math.Sin(roll);
            V3 f = P(cy * cp, sy * cp, -sp);                         // mặt nhìn tới
            V3 l0 = P(-sy, cy, 0), u0 = f.Cross(l0);
            V3 l = l0 * cr + u0 * sr, u = u0 * cr - l0 * sr;         // tai trái, đỉnh đầu

            r.SetFrame(true, v.At(h), v.Turn(f), v.Turn(l), v.Turn(u), Grow);

            double eyeSide = 0.36, eyeUp = -0.04, eyeFront = 0.92, eyeBase = 0.046, eyeOut = 0.189, eyeSize = 0.065;
            if (skin.Kind == Kind.Dog)
            {
                Limb(r, v, h + l * 0.042, 0.176, h - l * 0.042, 0.176, Part.Head);
                Limb(r, v, h + l * 0.050 - u * 0.045 + f * 0.030, 0.156, h - l * 0.050 - u * 0.045 + f * 0.030, 0.156, Part.Head);
                Limb(r, v, h + f * 0.090 - u * 0.060, 0.108, h + f * 0.205 - u * 0.075, 0.076, Part.Head);      // mõm dài
                r.Ball(v.At(h + f * 0.262 - u * 0.042), 0.038 * Grow, Part.Nose);
                // Tai cụp, bay lên khi chạy
                double flap = 0.040 * p.Run + 0.020 * p.Move * (1 + Math.Sin(p.Phase * 4 * Math.PI + 1)) + 0.05 * p.Curl;
                for (int s = -1; s <= 1; s += 2)
                {
                    V3 e0 = h + l * (s * 0.125) + u * 0.120 - f * 0.01, e1 = h + l * (s * (0.200 + flap * 0.4)) + u * (0.070 + flap) + f * 0.005, e2 = h + l * (s * (0.218 + flap)) + u * (-0.090 + flap * 2.2) + f * 0.025;
                    Limb(r, v, e0, 0.052, e1, 0.066, Part.Ear, 0, 0.4); Limb(r, v, e1, 0.066, e2, 0.048, Part.Ear, 0.4, 1);
                }
                eyeSide = 0.40; eyeUp = 0.12; eyeFront = 0.90; eyeBase = 0.042; eyeOut = 0.178; eyeSize = 0.046;
            }
            else if (skin.Kind == Kind.Rabbit)
            {
                Limb(r, v, h + l * 0.034, 0.158, h - l * 0.034, 0.158, Part.Head);
                Limb(r, v, h + l * 0.050 - u * 0.045 + f * 0.030, 0.132, h - l * 0.050 - u * 0.045 + f * 0.030, 0.132, Part.Head);
                Limb(r, v, h + f * 0.085 - u * 0.050, 0.092, h + f * 0.112 - u * 0.055, 0.080, Part.Head);
                r.Ball(v.At(h + f * 0.184 - u * 0.022), 0.022 * Grow, Part.Nose);
                // Tai dài: dựng khi nghỉ, ngả ra sau khi chạy, nảy theo bước nhảy, thỉnh thoảng giật một bên
                for (int s = -1; s <= 1; s += 2)
                {
                    double lay = 0.16 + 0.95 * p.Run + 0.22 * Math.Cos(p.Phase * 2 * Math.PI) * p.Move + 1.15 * p.Curl * (1 - 0.8 * p.Run), open = 0.17 + (s > 0 ? 0.45 * Math.Abs(p.TailFlick) : 0);
                    V3 dir = ((u * Math.Cos(lay) - f * Math.Sin(lay)) + l * (s * open)).Unit(), e0 = h + l * (s * 0.066) + u * 0.120 - f * 0.02;
                    Limb(r, v, e0, 0.044, e0 + dir * 0.120, 0.057, Part.Ear, 0, 0.35); Limb(r, v, e0 + dir * 0.120, 0.057, e0 + dir * 0.230, 0.054, Part.Ear, 0.35, 0.67); Limb(r, v, e0 + dir * 0.230, 0.054, e0 + dir * 0.345, 0.028, Part.Ear, 0.67, 1);
                }
                eyeSide = 0.66; eyeUp = 0.10; eyeFront = 0.74; eyeBase = 0.034; eyeOut = 0.158; eyeSize = 0.046;
            }
            else
            {
                // Sọ hơi dẹt ngang, má và mõm nhỏ
                Limb(r, v, h + l * 0.046, 0.186, h - l * 0.046, 0.186, Part.Head);
                Limb(r, v, h + l * 0.055 - u * 0.045 + f * 0.030, 0.165, h - l * 0.055 - u * 0.045 + f * 0.030, 0.165, Part.Head);
                Limb(r, v, h + f * 0.110 - u * 0.075, 0.098, h + f * 0.128 - u * 0.080, 0.085, Part.Head);
                if (!skin.Black) r.Ball(v.At(h + f * 0.206 - u * 0.046), 0.021 * Grow, Part.Nose);

                double fold = 0.05 * p.Run, tall = 0.375 - 0.075 * p.Curl;
                for (int s = -1; s <= 1; s += 2)
                {
                    V3 b0 = h + l * (s * 0.108) + u * 0.075 - f * 0.01, tip = h + l * (s * 0.158) + u * (tall - fold * 0.3) - f * (0.02 + fold);
                    V3 knee = V3.Lerp(b0, tip, 0.52) + l * (s * 0.006);
                    Limb(r, v, b0, 0.122, knee, 0.066, Part.Ear, 0, 0.52);
                    Limb(r, v, knee, 0.066, tip, 0.012, Part.Ear, 0.52, 1);
                }
            }

            for (int i = 0; i < 2; i++)
            {
                double s = i == 0 ? 1 : -1;
                V3 n = (f * eyeFront + l * (s * eyeSide) + u * eyeUp).Unit();
                V3 c = h + l * (s * eyeBase) + n * eyeOut;
                V3 eu = u - n * u.Dot(n); eu = eu.Unit();
                V3 er = n.Cross(eu) * -1;
                V3 nv = v.Turn(n), rv = v.Turn(er);
                if (rv.X < 0) rv = rv * -1;                           // điểm phản sáng luôn ở phía trên bên trái
                r.SetEye(i, v.At(c), rv, v.Turn(eu), nv, eyeSize * Grow, Lerp(-0.70, 1.1, p.Lid));
            }
        }

        static void DrawLegs(Renderer r, View v, ref Pose p, V3 hip, V3 chest, V3 strike, Kind kind, double hop)
        {
            bool rabbit = kind == Kind.Rabbit; double slim = rabbit ? 0.70 : 1, haunch = rabbit ? 1.18 : 1;
            for (int side = -1; side <= 1; side += 2)
            {
                int front = side > 0 ? Part.FrontL : Part.FrontR, hind = side > 0 ? Part.HindL : Part.HindR;
                // Đi: hai chân chéo cùng nhịp. Chạy: hai chân trước gần như cùng vươn, hai chân sau đạp ngược pha.
                double fp = p.Phase + (side > 0 ? 0 : Lerp(0.5, 0.14, p.Run)), hp = p.Phase + (side > 0 ? Lerp(0.5, 0.52, p.Run) : Lerp(0.0, 0.64, p.Run));
                V3 fs = chest + P(0.015, side * 0.078, -0.055), hs = hip + P(0.0, side * 0.085, -0.04);
                V3 ff = Foot(P(Lerp(0.155, 0.225, p.Run), side * 0.085, 0.062), fp, ref p), hf = Foot(P(Lerp(-0.205, -0.27, p.Run), side * 0.092, 0.062), hp, ref p);
                if (rabbit)
                {
                    // Hai chân trước đón đất trước, hai chân sau vung tới đáp vượt lên phía trước.
                    double a = p.Phase * 2 * Math.PI, reach = Lerp(0.070, 0.170, p.Run) * p.Move;
                    ff = P(Lerp(0.130, 0.190, p.Run) + Math.Cos(a - 0.7 * Math.PI) * reach, side * 0.060, 0.050 + hop + 0.03 * p.Move * Math.Max(0, Math.Sin(a + 0.4)));
                    hf = P(Lerp(-0.070, -0.130, p.Run) - Math.Cos(a - 0.35 * Math.PI) * reach, side * 0.115, 0.055 + hop + 0.03 * p.Move * Math.Max(0, Math.Sin(a - 1.3)));
                }
                // Báo vị trí bàn chân trên mặt đất cho phần dấu chân
                double fa = fp * 2 * Math.PI, ha = hp * 2 * Math.PI, ca = p.Phase * 2 * Math.PI; int at = side > 0 ? 0 : 1;
                r.Foot[at] = v.At(P(ff.X, ff.Y, 0)); r.Planted[at] = rabbit ? hop <= 0 && Math.Sin(ca + 0.4) <= 0 : Math.Sin(fa) <= 0;
                r.Foot[at + 2] = v.At(P(hf.X, hf.Y, 0)); r.Planted[at + 2] = rabbit ? hop <= 0 && Math.Sin(ca - 1.3) <= 0 : Math.Sin(ha) <= 0;
                ff = V3.Lerp(V3.Lerp(ff, P(0.125, side * 0.062, 0.060), p.Sit), P(0.08, side * 0.08, 0.22), p.Curl);
                hf = V3.Lerp(V3.Lerp(hf, P(0.040, side * 0.150, 0.062), p.Sit), P(0.0, side * 0.08, 0.20), p.Curl);

                if (side == p.Paw)
                {
                    V3 wind = rabbit ? P(chest.X - 0.02, side * 0.300, 0.470) : P(chest.X - 0.05, side * 0.385, 0.600);
                    ff = ff * (1 - p.Wind - p.Strike) + wind * p.Wind + strike * p.Strike;
                    fs = fs + P(0.03, side * 0.03, 0.045) * p.Wind;
                }
                V3 ankleF = V3.Lerp(fs, ff, 0.62), ankleH = V3.Lerp(hs, hf, 0.62) + P(-0.018 * (1 - p.Sit), 0, 0);
                double thick = side == p.Paw ? 0.012 * p.Strike : 0;
                Limb(r, v, fs, (0.085 + thick) * slim, ankleF, (0.066 + thick) * slim, front, 0, 0.62); Limb(r, v, ankleF, (0.066 + thick) * slim, ff, (0.062 + thick * 0.4) * slim, front, 0.62, 0.95);
                Limb(r, v, hs, Lerp(0.105, 0.130, p.Sit) * haunch, ankleH, 0.070 * haunch, hind, 0, 0.62); Limb(r, v, ankleH, 0.070 * haunch, hf, 0.062, hind, 0.62, 0.95);
                // Bàn chân tròn hơi nhô ra trước; chân sau của thỏ dài
                double toe = 0.026 * (1 - p.Curl);
                Limb(r, v, ff, 0.062 * slim, ff + P(toe, 0, 0), 0.060 * slim, front, 1, 1);
                Limb(r, v, hf, 0.062, hf + P(rabbit ? toe * 4.5 : toe, 0, 0), rabbit ? 0.050 : 0.060, hind, 1, 1);
            }
        }

        static V3 Foot(V3 rest, double phase, ref Pose p)
        {
            double a = phase * 2 * Math.PI, reach = Lerp(0.085, 0.175, p.Run) * p.Move, lift = Lerp(0.060, 0.110, p.Run) * p.Move;
            return rest + P(-Math.Cos(a) * reach, 0, Math.Max(0, Math.Sin(a)) * lift);
        }

        static void DrawTail(Renderer r, View v, ref Pose p, V3 hip, double rHip, bool dog)
        {
            const int N = 12;
            double len = dog ? Mix(0.36, 0.36, 0.20, ref p) : Mix(0.66, 0.46, 0.22, ref p), seg = len / N, flank = p.Sit * (v.CosY > 0.02 ? -1 : 1);   // ngồi thì đuôi vắt sang bên nhìn thấy được
            V3 at = hip + P(-rHip * Lerp(0.80, 0.52, p.Sit), flank * rHip * 0.68, Mix(0.055, -0.165, 0, ref p));
            // Chó vẫy đuôi khi đi và từng hồi khi ngồi
            double wag = dog ? Math.Sin(p.Phase * 4 * Math.PI) * 0.55 * p.Move + p.TailFlick * 0.8 : 0;
            double thick0 = dog ? 0.047 : 0.040, thick1 = dog ? 0.030 : 0.017;
            for (int i = 0; i < N; i++)
            {
                double s = (i + 0.5) / N;
                double stand = 148 - 125 * s + 82 * s * s, run = 178 - 62 * s, sit = 190 - 12 * s, ball = 230 + 120 * s;
                if (dog) { stand = 132 - 62 * s; run = 160 - 45 * s; }
                double a = Lerp(Lerp(Lerp(stand, run, p.Run), sit, p.Sit), ball, p.Curl) * Math.PI / 180;
                double side = p.TailSwing * (0.35 + s) + p.TailFlick * s * s * 1.6 + flank * (1.25 - 0.95 * s) + wag * (0.4 + s);
                double c = Math.Cos(a), flat = Math.Cos(side);
                V3 d = P(c * flat, Math.Sin(side) * Lerp(0.8, 1, Math.Abs(c)), Math.Sin(a) * (0.35 + 0.65 * flat)).Unit();
                V3 next = at + d * seg;
                double r0 = Lerp(thick0, thick1, (double)i / N), r1 = Lerp(thick0, thick1, (double)(i + 1) / N);
                if (p.Curl < 0.5 && next.Z < 0.035) next.Z = 0.035;   // đuôi nằm trên mặt đất, không xuyên qua
                Limb(r, v, at, r0, next, r1, Part.Tail, (double)i / N, (i + 1.0) / N);
                at = next;
            }
        }
    }
}
