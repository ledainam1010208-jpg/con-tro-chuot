using System;

namespace MeoConTro
{
    enum Kind { Cat, Dog, Rabbit }

    static class Part { public const int Body = 0, Head = 1, Ear = 2, FrontL = 3, FrontR = 4, HindL = 5, HindR = 6, Tail = 7, Nose = 8, Spark = 9, Toy = 10; }

    /// <summary>
    /// Một con vật: dáng (Kind) và bộ lông. Màu được tính trên bề mặt 3D nên vằn và mảng xoay theo thân.
    /// Màu là 0xRRGGBB.
    /// </summary>
    sealed class Skin
    {
        public string Id, Name;
        public Kind Kind;
        /// <summary>Mèo đen trong video: lông bóng nhẹ, viền sáng. Các con khác: lông màu, viền sẫm để nổi trên nền trắng.</summary>
        public bool Black;
        public int Ring, Iris, Pupil, Glint = 0xFAFAFA;
        public double RingAt = 0.84, IrisAt = 0.52, GlintSize = 0.032;

        public static readonly Skin[] All =
        {
            new Skin { Id = "den", Name = "Mèo đen", Black = true, Ring = 0xD09E54, Iris = 0x5C300E, Pupil = 0x0A0605, Glint = 0xFAE2BE, RingAt = 0.70, IrisAt = 0.50 },
            new Skin { Id = "cam", Name = "Mèo cam", Ring = 0x3E2212, Iris = 0x96BA4A, Pupil = 0x0A0806 },
            new Skin { Id = "tam-the", Name = "Mèo tam thể", Ring = 0x30221C, Iris = 0xE2B03E, Pupil = 0x0A0806 },
            new Skin { Id = "cho", Name = "Chó", Kind = Kind.Dog, Ring = 0x301A0E, Iris = 0x462614, Pupil = 0x100A08, RingAt = 0.80, GlintSize = 0.075 },
            new Skin { Id = "tho", Name = "Thỏ", Kind = Kind.Rabbit, Ring = 0x3C2226, Iris = 0x5C2C34, Pupil = 0x180C10, GlintSize = 0.075 },
        };

        public static Skin Find(string id) { return Array.Find(All, s => s.Id == id); }

        /// <summary>Màu cuộn len của từng con mèo.</summary>
        public int YarnColor { get { return Black ? 0xDE4650 : Id == "cam" ? 0x4A8AD8 : 0xE56C9E; } }

        /// <summary>Màu dấu chân; mèo tam thể để lại dấu hai màu.</summary>
        public int PrintColor(int foot)
        {
            return Black ? 0x4C4A56 : Kind == Kind.Dog ? Cocoa : Kind == Kind.Rabbit ? 0xD98C9A : Id == "cam" || foot % 3 == 0 ? Rust : 0x4A4446;
        }

        const int Orange = 0xEE9440, Rust = 0xC8661F, Cream = 0xFCE4BE, White = 0xF8F4EC, Coal = 0x2E2A2C, Pink = 0xF0A8A0, Caramel = 0xD29A58, Cocoa = 0x7E4C2A;

        static bool In(double x, double y, double z, double cx, double cy, double cz, double rx, double ry, double rz)
        {
            x = (x - cx) / rx; y = (y - cy) / ry; z = (z - cz) / rz;
            return x * x + y * y + z * z < 1;
        }

        /// <summary>
        /// Màu lông tại một điểm. Đầu và tai: tọa độ quanh tâm đầu; phần còn lại: quanh giữa thân, X dọc sống lưng.
        /// nx là thành phần pháp tuyến hướng ra trước, u là vị trí 0..1 dọc theo chân, tai hoặc đuôi.
        /// </summary>
        public int Paint(int part, double u, double x, double y, double z, double nx)
        {
            double ay = Math.Abs(y);
            if (part == Part.Nose) return Kind == Kind.Dog ? 0x221A1A : 0xE58A8A;
            bool paw = part >= Part.FrontL && part <= Part.HindR, bib = z < -0.085 || x - 0.9 * z > 0.18;   // bụng và yếm trước ngực

            if (Kind == Kind.Rabbit) return part == Part.Ear && nx > 0.45 && u > 0.12 && u < 0.93 ? 0xF4B8B8 : White;

            if (Kind == Kind.Dog)
            {
                if (part == Part.Ear) return Cocoa;
                if (part == Part.Head) return x > 0.155 || z < -0.075 || (ay < 0.030 && x > 0 && z > 0) ? 0xFBEBD2 : Caramel;
                if (paw) return u > 0.70 ? 0xFBEBD2 : Caramel;
                if (part == Part.Tail) return u > 0.72 ? 0xFBEBD2 : Caramel;
                return bib ? 0xFBEBD2 : Caramel;
            }

            bool ear = part == Part.Ear, inner = ear && nx > 0.55 && u > 0.10 && u < 0.82;
            bool muzzle = part == Part.Head && (In(x, y, z, 0.17, 0, -0.090, 0.11, 0.105, 0.070) || (z < -0.125 && x > 0));
            if (Id == "cam")
            {
                if (inner) return Pink;
                if (ear) return Orange;
                if (muzzle) return Cream;
                if (part == Part.Head)
                    return (z > 0.070 && (ay < 0.013 || Math.Abs(ay - 0.052) < 0.013)) || (ay > 0.145 && x < 0.12 && (Math.Abs(z + 0.005) < 0.012 || Math.Abs(z + 0.055) < 0.012)) ? Rust : Orange;
                if (paw) return u > 0.80 ? Cream : Math.Abs(u - 0.50) < 0.06 || Math.Abs(u - 0.25) < 0.05 ? Rust : Orange;
                if (part == Part.Tail) return u > 0.90 || Math.Sin(u * 34) > 0.35 ? Rust : Orange;
                if (bib) return Cream;
                return z > -0.055 && Math.Sin(x * 58 + ay * 4) > 0.42 + Math.Max(0, 0.06 - z) * 5 ? Rust : Orange;
            }

            // Tam thể: nền trắng, mảng đen và cam không đối xứng
            if (inner) return Pink;
            if (ear) return y > 0 ? Coal : Orange;
            if (muzzle) return White;
            if (part == Part.Head)
                return In(x, y, z, 0.02, 0.165, 0.085, 0.24, 0.135, 0.150) ? Coal : In(x, y, z, -0.03, -0.150, 0.110, 0.20, 0.125, 0.150) || In(x, y, z, -0.20, 0.02, 0.02, 0.10, 0.12, 0.12) ? Orange : White;
            if (part == Part.Tail) return u < 0.22 ? Orange : u < 0.62 ? Coal : u < 0.78 ? Orange : Coal;
            if (part == Part.HindR) return u < 0.55 ? Orange : White;
            if (part == Part.HindL) return u < 0.40 ? Coal : White;
            if (paw) return part == Part.FrontL && u > 0.28 && u < 0.62 ? Orange : White;
            double round = 0.15 / Math.Max(0.05, Math.Sqrt(y * y + z * z)); y *= round; z *= round;    // mảng bám theo da, thân phồng khi cuộn vẫn còn mảng
            return In(x, y, z, -0.20, 0.12, 0.05, 0.15, 0.14, 0.14) || In(x, y, z, 0.13, -0.11, 0.10, 0.11, 0.11, 0.12) ? Coal
                : In(x, y, z, -0.20, -0.12, 0.05, 0.16, 0.14, 0.13) || In(x, y, z, 0.03, 0.10, 0.11, 0.10, 0.14, 0.10) ? Orange : White;
        }
    }
}
