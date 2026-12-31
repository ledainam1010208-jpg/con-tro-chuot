using System;
using System.Collections.Generic;
using System.IO;
using System.Text;

namespace MeoConTro
{
    /// <summary>Kiểm tra logic không đụng tới hệ thống: MeoConTro.exe --selftest kq.txt</summary>
    static class SelfTest
    {
        static readonly StringBuilder log = new StringBuilder();
        static int failed;
        static Skin skin = Skin.All[0];

        static void Check(string name, bool ok, string info = "")
        {
            if (!ok) failed++;
            log.AppendLine((ok ? "ĐẠT  " : "HỎNG ") + name + (info == "" ? "" : "  [" + info + "]"));
        }

        static Input NewInput(double h) { return new Input { H = h, Dip = h / 52, DragPx = 4, L = -1e6, T = -1e6, R = 1e6, B = 1e6 }; }

        static void Go(Brain b, ref Input m, double t, double deg, double speed, Action each = null)
        {
            const double dt = 1 / 240.0;
            for (int n = (int)Math.Round(t / dt), i = 0; i < n; i++)
            {
                m.X += Math.Cos(deg * Math.PI / 180) * speed * dt * m.H; m.Y += Math.Sin(deg * Math.PI / 180) * speed * dt * m.H;
                b.Step(dt, ref m); m.Clicks = 0; m.Wheel = 0;
                if (each != null) each();
            }
        }

        static bool Wide(Print p) { int l = p.Size, r = 0; for (int i = 0; i < p.Pixels.Length; i++) if (((p.Pixels[i] >> 24) & 255) > 90) { l = Math.Min(l, i % p.Size); r = Math.Max(r, i % p.Size); } return r - l > 11; }

        /// <summary>Tỉ lệ diện tích chấm bị hình mèo (alpha cao) che.</summary>
        static double Covered(Renderer r, Brain b, double h)
        {
            Rig.Draw(r, ref b.Pose, h);
            double cx = r.Size * 0.5 + b.Pose.DotX * h, cy = r.Size * 0.5 + b.Pose.DotY * h, rad = h * Config.DotDiameter / 2;
            int hit = 0, all = 0;
            for (int y = (int)(cy - rad); y <= cy + rad; y++)
                for (int x = (int)(cx - rad); x <= cx + rad; x++)
                {
                    if ((x + .5 - cx) * (x + .5 - cx) + (y + .5 - cy) * (y + .5 - cy) > rad * rad) continue;
                    all++;
                    if (x >= 0 && y >= 0 && x < r.Size && y < r.Size && ((r.Pixels[y * r.Size + x] >> 24) & 255) > 150) hit++;
                }
            return all == 0 ? 0 : (double)hit / all;
        }

        public static int Run(string file)
        {
            const double h = 104;
            var ren = new Renderer();

            // 1. Chấm không bị thân mèo che ở mọi hướng, khi đứng, đi, chạy, ngồi.
            foreach (Skin one in Skin.All)
            foreach (var mode in new[] { "đứng", "đi", "chạy", "ngồi", "lăn", "quay đầu 180°" })
            {
                skin = one; double worst = 0; int at = 0; var bad = new List<int>();
                for (int deg = 0; deg < 360; deg += 5)
                {
                    var b = new Brain(1, skin); var m = NewInput(h);
                    double cover = 0; int n = 0;
                    Action look = () => { if (n++ % 6 == 0) cover = Math.Max(cover, Covered(ren, b, h)); };
                    if (mode == "đứng") { Go(b, ref m, 0.5, deg, 3); Go(b, ref m, 0.4, deg, 0); look(); }
                    else if (mode == "đi") { Go(b, ref m, 0.5, deg, 3); Go(b, ref m, 0.4, deg, 3, look); }
                    else if (mode == "chạy") { Go(b, ref m, 0.6, deg, 18); Go(b, ref m, 0.3, deg, 18, look); }
                    else if (mode == "ngồi") { Go(b, ref m, 0.5, deg, 3); Go(b, ref m, 1.2, deg, 0); look(); }
                    else if (mode == "lăn") { Go(b, ref m, 0.5, deg, 3); Go(b, ref m, 0.3, deg, 0); for (int k = 0; k < 24; k++) { m.Wheel = -1; Go(b, ref m, 0.05, 0, 0); if (k > 3) look(); n = 0; } }
                    else { Go(b, ref m, 0.5, deg, 4); Go(b, ref m, 0.35, deg + 180, 4, look); }
                    if (cover > worst) { worst = cover; at = deg; }
                    if (cover > 0.02) bad.Add(deg);
                }
                double limit = mode == "quay đầu 180°" ? 0.6 : 0.02;   // khi quay người, thân lướt ngang chấm trong chốc lát
                Check(one.Name + ": chấm không bị che khi " + mode, worst <= limit, "nặng nhất " + worst.ToString("0.00") + " ở " + at + "°; " + string.Join(",", bad));
            }

            skin = Skin.All[0];

            // 2. Một lần bấm ngắn vẫn đủ một nhịp khoảng 240 ms, chạm sát chấm, không che tâm chấm.
            {
                var b = new Brain(1, skin); var m = NewInput(h);
                Go(b, ref m, 0.5, 135, 3); Go(b, ref m, 0.3, 0, 0);
                m.Clicks = 1; double t = 0, len = 0, peak = 0, wind = 0;
                Go(b, ref m, 0.6, 0, 0, () => { t += 1 / 240.0; peak = Math.Max(peak, b.Pose.Strike); wind = Math.Max(wind, b.Pose.Wind); if (b.Pose.Strike > 0 || b.Pose.Wind > 0) len = t; });
                Check("bấm ngắn diễn đủ một nhịp ~240 ms", Math.Abs(len - 0.24) < 0.02 && peak > 0.99 && wind > 0.95, len.ToString("0.000") + " s");
            }
            // 3. Giữ nút: lặp và nhanh dần; kéo quá ngưỡng: dừng vỗ.
            {
                var b = new Brain(1, skin); var m = NewInput(h);
                var hits = new List<double>(); double t = 0; bool on = false;
                Action count = () => { t += 1 / 240.0; bool s = b.Pose.Strike > 0.98; if (s && !on) hits.Add(t); on = s; };
                m.Down = true; m.Clicks = 1;
                Go(b, ref m, 3, 0, 0, count);
                double first = hits[1] - hits[0], final = hits[hits.Count - 1] - hits[hits.Count - 2];
                Check("giữ nút thì vỗ lặp, nhanh dần", first > 0.23 && first < 0.28 && final > 0.14 && final < 0.17, hits.Count + " nhịp, " + first.ToString("0.000") + " -> " + final.ToString("0.000") + " s");
                int before = hits.Count;
                Go(b, ref m, 0.5, 0, 6, count);
                Check("kéo chuột thì dừng vỗ và chạy", b.Dragging && hits.Count <= before + 1 && b.Pose.Strike == 0 && b.Pose.Move > 0.5);
            }
            // 4. Bấm đúp: đúng hai nhịp.
            {
                var b = new Brain(1, skin); var m = NewInput(h); int hits = 0; bool on = false;
                Action count = () => { bool s = b.Pose.Strike > 0.98; if (s && !on) hits++; on = s; };
                m.Clicks = 1; Go(b, ref m, 0.18, 0, 0, count); m.Clicks = 1; Go(b, ref m, 1, 0, 0, count);
                Check("bấm đúp diễn đúng hai nhịp", hits == 2, hits + " nhịp");
            }
            // 5. Lăn: một nấc = một vòng rồi đứng dậy; cuộn dài không để lại hàng đợi; hai chiều ngược nhau.
            foreach (int dir in new[] { -1, 1 })
            {
                var b = new Brain(1, skin); var m = NewInput(h); double turned = 0, last = 0, t = 0, end = 0;
                Action spin = () => { t += 1 / 240.0; double d = b.Pose.Roll - last; last = b.Pose.Roll; if (d > 3) d -= Math.PI * 2; if (d < -3) d += Math.PI * 2; turned += d; if (b.Pose.Curl > 0) end = t; };
                m.Wheel = dir; Go(b, ref m, 3, 0, 0, spin);
                Check("một nấc cuộn " + (dir < 0 ? "xuống" : "lên") + " lăn đúng một vòng", Math.Abs(Math.Abs(turned) - Math.PI * 2) < 0.2 && Math.Sign(turned) == -dir * Config.WheelDownRoll && end < 1.4 && b.Pose.Curl == 0, (turned / Math.PI / 2).ToString("0.00") + " vòng, " + end.ToString("0.00") + " s");
                for (int i = 0; i < 60; i++) { m.Wheel = dir; Go(b, ref m, 0.05, 0, 0); }
                t = 0; end = 0; last = b.Pose.Roll; Go(b, ref m, 3, 0, 0, spin);
                Check("cuộn 60 nấc rồi thôi: đứng dậy trong 1,3 s", end < 1.3, end.ToString("0.00") + " s");
            }
            // 6. Ngồi sau 0,5 s; bật dậy khi có chuyển động; nghỉ hẳn thì ngừng vẽ.
            {
                var b = new Brain(1, skin) { Playful = false }; var m = NewInput(h); Go(b, ref m, 0.5, 0, 3);
                Go(b, ref m, 0.55, 0, 0); bool early = b.Pose.Sit < 0.05;
                Go(b, ref m, 0.5, 0, 0); bool sat = b.Pose.Sit == 1; int idle = 0, all = 0;
                Go(b, ref m, 6, 0, 0, () => { all++; if (!b.Active) idle++; });
                Go(b, ref m, 0.15, 0, 4);
                Check("ngồi sau khoảng 0,5 s, bật dậy khi di chuột", early && sat && b.Pose.Sit == 0);
                Check("ngồi yên thì phần lớn thời gian không vẽ", idle > all * 0.6, (100 * idle / all) + "%");
            }
            // Nhịp nghỉ thật của ứng dụng: 10 lần/giây, chỉ nhanh lên khi có cử động. Trong 60 giây phải thấy cả chớp mắt lẫn động đuôi.
            foreach (int deg in new[] { 170, 135, 90, 45, 10 })
            {
                var b = new Brain(3) { Playful = false }; var m = NewInput(65); Go(b, ref m, 0.5, deg, 3); Go(b, ref m, 1.5, 0, 0);
                int blinks = 0, flicks = 0, tailPixels = 0; double shut = 1, swing = 0; bool f0 = false; int[] still = null;
                for (double t = 0; t < 60;)
                {
                    double dt = b.Active ? 1 / 80.0 : 0.1; t += dt; b.Step(dt, ref m);
                    if (b.Pose.Lid < 0.5 && shut >= 0.5) blinks++;
                    shut = b.Pose.Lid; swing = Math.Abs(b.Pose.TailFlick);
                    bool on = swing > 0 || (f0 && b.Active);
                    if (on && !f0) flicks++;
                    f0 = on;
                    if (swing > 0.6 && b.Pose.Lid == 1) { Rig.Draw(ren, ref b.Pose, 65); int n = 0; for (int i = 0; still != null && i < still.Length; i++) if (still[i] != ren.Pixels[i]) n++; tailPixels = Math.Max(tailPixels, n); }
                    else if (swing == 0 && b.Pose.Lid == 1) { Rig.Draw(ren, ref b.Pose, 65); still = (int[])ren.Pixels.Clone(); }
                }
                Check("ngồi hướng " + deg + "°: có chớp mắt và thấy đuôi động", blinks >= 8 && blinks <= 25 && flicks >= 4 && tailPixels > 60, blinks + " lần chớp, " + flicks + " lần động đuôi, " + tailPixels + " điểm ảnh đổi");
            }
            // 7. Rung nhỏ không đổi hướng.
            {
                var b = new Brain(1, skin); var m = NewInput(h); Go(b, ref m, 0.5, 0, 3); Go(b, ref m, 1, 0, 0); double yaw = b.Pose.DotX;
                for (int i = 0; i < 60; i++) { m.X += i % 2 == 0 ? 1.5 : -1.5; Go(b, ref m, 0.02, 0, 0); }
                Check("rung dưới 2 DIP không đổi hướng", Math.Abs(b.Pose.DotX - yaw) < 0.05 && b.Pose.Sit == 1);
            }
            // 8. Bốn góc và bốn cạnh màn hình: mèo nằm gần trọn trong màn hình với mọi hướng tới.
            {
                double worst = 0, cover = 0;
                foreach (double x in new[] { 0.0, 960, 1919 }) foreach (double y in new[] { 0.0, 600, 1199 })
                    for (int deg = 0; deg < 360; deg += 45)
                    {
                        var b = new Brain(1, skin); var m = NewInput(65); m.L = m.T = 0; m.R = 1920; m.B = 1200;
                        m.X = x - Math.Cos(deg * Math.PI / 180) * 100; m.Y = y - Math.Sin(deg * Math.PI / 180) * 100;
                        Go(b, ref m, 0.5, deg, 100 / 65.0 / 0.5); Go(b, ref m, 0.3, 0, 0);
                        double cx = b.CenterX, cy = b.CenterY;
                        worst = Math.Max(worst, Math.Max(Math.Max(27 - cx, cx - 1893), Math.Max(40 - cy, cy - 1163)) / 65);
                        cover = Math.Max(cover, Covered(ren, b, 65));
                    }
                Check("ở góc và mép, mèo nằm trọn trong màn hình và không che chấm", worst < 0.02 && cover < 0.02, "lấn " + worst.ToString("0.00") + "H, che " + cover.ToString("0.00"));
            }
            // 9. Ẩn/hiện trong 80-120 ms.
            {
                var b = new Brain(1, skin); var m = NewInput(h); Go(b, ref m, 0.5, 0, 0); m.Hide = true; double t = 0, gone = 0;
                Go(b, ref m, 0.5, 0, 0, () => { t += 1 / 240.0; if (b.Alpha > 0) gone = t; }); m.Hide = false; Go(b, ref m, 0.12, 0, 0);
                Check("mờ đi trong 80-120 ms và hiện lại", gone > 0.08 && gone < 0.12 && b.Alpha == 1, gone.ToString("0.000") + " s");
            }
            // 10. Điểm ảnh alpha nhân sẵn hợp lệ, hình không chạm mép cửa sổ vẽ.
            {
                bool valid = true, inside = true;
                foreach (Skin one in Skin.All)
                for (int which = 0; which < Demo.Names.Length; which++)
                {
                    skin = one; var b = new Brain(1, skin); var m = NewInput(65); bool was = false;
                    for (double t = 0; t < 8; t += 1 / 60.0)
                    {
                        double x, y; bool down, wheel, hide; Demo.Script(which, t, out x, out y, out down, out wheel, out hide);
                        m.X = x * 65; m.Y = y * 65; m.Clicks = down && !was ? 1 : 0; m.Down = was = down; m.Wheel = wheel ? Demo.WheelSign(which) : 0; m.Hide = hide;
                        b.Step(1 / 60.0, ref m); Rig.Draw(ren, ref b.Pose, 65);
                        for (int i = 0; i < ren.Pixels.Length; i++)
                        {
                            int p = ren.Pixels[i], a = (p >> 24) & 255;
                            if (((p >> 16) & 255) > a || ((p >> 8) & 255) > a || (p & 255) > a) valid = false;
                            int px = i % ren.Size, py = i / ren.Size;
                            if (a > 200 && (px == 0 || py == 0 || px == ren.Size - 1 || py == ren.Size - 1)) inside = false;
                        }
                    }
                }
                Check("alpha nhân sẵn hợp lệ", valid); Check("không con nào bị cắt bởi cửa sổ vẽ", inside);
            }
            // Dấu chân: có khi đi và chạy, nằm sát con vật lúc đặt, không chồng, tự hết; đứng yên và lăn thì không có.
            foreach (Skin one in Skin.All)
            {
                bool near = true, apart = true, hind = false; int made = 0, still = 0, rolled = 0, alive = 0;
                foreach (double speed in new[] { 1.5, 4, 14 })
                {
                    var b = new Brain(1, one); var m = NewInput(65); var t = new Trail(); int count = 0;
                    Action step = () =>
                    {
                        Rig.Draw(ren, ref b.Pose, 65); t.Step(1 / 240.0, b, ren, 65, true);
                        foreach (Print p in t.Prints)
                        {
                            if (!p.Fresh) continue;
                            p.Fresh = false; count++;
                            if (one.Kind != Kind.Rabbit || (speed > 10 && p.Size > 0 && Wide(p))) hind = true;   // thỏ chạy nhanh vẫn phải có dấu chân sau dài
                            if (Math.Abs(p.X - b.CenterX) > 0.75 * 65 || p.Y < b.CenterY - 0.1 * 65 || p.Y > b.CenterY + 0.8 * 65) near = false;
                            foreach (Print q in t.Prints) if (q != p && q.Level > 0 && q.Age > 0 && q.Age < 0.5 && Math.Abs(p.X - q.X) + Math.Abs(p.Y - q.Y) < 0.14 * 65) apart = false;
                        }
                    };
                    Go(b, ref m, 1.5, 20, speed, step); made += count; if (count < 6) near = false;
                    Go(b, ref m, 0.3, 0, 0, step); count = 0; Go(b, ref m, 1.5, 0, 0, step); still += count;
                    if (t.Any) alive++;
                    count = 0; for (int i = 0; i < 20; i++) { m.Wheel = -1; Go(b, ref m, 0.05, 0, 0, step); } rolled += count;
                }
                Check(one.Name + ": dấu chân đúng chỗ, không chồng, tự mờ hết", near && apart && hind && still == 0 && rolled == 0 && alive == 0, made + " dấu" + (near ? "" : ", lệch/thiếu") + (apart ? "" : ", chồng") + (hind ? "" : ", thiếu chân sau") + ", đứng yên " + still + ", lăn " + rolled + ", còn sót " + alive);
            }
            // Đổi con: mọi cặp đều kết thúc đúng con mới và đứng dậy; đổi dồn dập thì về con chọn sau cùng.
            {
                bool ok = true, safe = true; double longest = 0;
                foreach (Skin from in Skin.All) foreach (Skin to in Skin.All)
                {
                    if (from == to) continue;
                    var b = new Brain(1, from); var m = NewInput(65); Go(b, ref m, 0.4, 30, 3); Go(b, ref m, 1.2, 0, 0);
                    b.Skin = to; double t = 0, end = 0;
                    Go(b, ref m, 1.6, 0, 0, () =>
                    {
                        t += 1 / 240.0; if (b.Pose.Next != null || b.Pose.Curl > 0 || b.Pose.Spark > 0) end = t;
                        if ((int)(t * 240) % 8 != 0) return;
                        Rig.Draw(ren, ref b.Pose, 65);
                        for (int i = 0; i < ren.Pixels.Length; i++)
                        {
                            int p = ren.Pixels[i], al = (p >> 24) & 255, x = i % ren.Size, y = i / ren.Size;
                            if (((p >> 16) & 255) > al || ((p >> 8) & 255) > al || (p & 255) > al || (al > 60 && (x == 0 || y == 0 || x == ren.Size - 1 || y == ren.Size - 1))) safe = false;
                        }
                    });
                    ok &= b.Pose.Skin == to && b.Pose.Next == null && b.Pose.Curl == 0; longest = Math.Max(longest, end);
                }
                Check("đổi con: cả 20 cặp đều ra đúng con mới", ok && longest < 1.2, "lâu nhất " + longest.ToString("0.00") + " s");
                Check("đổi con: hình hợp lệ và không bị cắt", safe);
                var c = new Brain(1, Skin.All[0]); var n = NewInput(65); Go(c, ref n, 0.5, 0, 3);
                foreach (int i in new[] { 1, 2, 3, 0, 4 }) { c.Skin = Skin.All[i]; Go(c, ref n, 0.23, 0, 20); }
                Go(c, ref n, 1.5, 0, 0);
                Check("đổi dồn dập khi đang chạy: dừng ở con chọn cuối", c.Pose.Skin == Skin.All[4] && c.Pose.Next == null && c.Pose.Curl == 0 && c.Skin == Skin.All[4]);
            }
            // 11. Tốc độ vẽ.
            foreach (Skin one in new[] { Skin.All[0], Skin.Find("tam-the"), Skin.Find("tho") })
            foreach (double size in new[] { 52.0, 65, 78, 104, 156 })
            {
                skin = one;
                var b = new Brain(1, skin); var m = NewInput(size); Go(b, ref m, 0.5, 20, 12);
                Rig.Draw(ren, ref b.Pose, size); var w = System.Diagnostics.Stopwatch.StartNew();
                for (int i = 0; i < 100; i++) Rig.Draw(ren, ref b.Pose, size);
                double ms = w.Elapsed.TotalMilliseconds / 100;
                Check("vẽ " + one.Name + " cao " + size + " px dưới 8 ms", ms < 8, ms.ToString("0.00") + " ms, khung " + ren.Size + " px");
            }

            // Tự chơi: đúng lúc, đủ hai kiểu, không che con trỏ, hình không bị cắt, và dừng ngay khi có người.
            foreach (Skin one in Skin.All)
            {
                double first = -1, worst = 0, toyGone = 0; bool tease = false, toy = false, inside = true, still = true, stops = true; int worstAt = 0;
                for (int deg = 0; deg < 360; deg += 15)
                {
                    var b = new Brain(deg + 1, one); var m = NewInput(65); m.L = m.T = -400; m.R = m.B = 400; double t = 0; int n = 0;
                    Go(b, ref m, 0.5, deg, 3); m.X = m.Y = 0; Go(b, ref m, 1.3, 0, 0); double x0 = m.X;
                    Go(b, ref m, 30, 0, 0, () =>
                    {
                        t += 1 / 240.0; if (b.Playing && first < 0) first = t; if (b.PlayingWithToy) toy = true; else if (b.Playing) tease = true;
                        if (!b.Playing || n++ % 12 != 0) return;
                        double c = Covered(ren, b, 65); if (b.Pose.Strike < 0.3 && c > worst) { worst = c; worstAt = deg; }
                        for (int i = 0; i < ren.Size; i++) foreach (int e in new[] { i, (ren.Size - 1) * ren.Size + i, i * ren.Size, i * ren.Size + ren.Size - 1 }) if (((ren.Pixels[e] >> 24) & 255) > 60) inside = false;
                    });
                    // Có người động vào giữa lúc chơi
                    double wait = 0; while (!b.PlayingWithToy && wait < 60) { Go(b, ref m, 0.25, 0, 0); wait += 0.25; }
                    Go(b, ref m, 1.5, 0, 0); double gone = 0; int k = 0; Go(b, ref m, 0.5, 40, 5, () => { k++; if (b.Pose.Toy != Toy.None) gone = k / 240.0; });
                    toyGone = Math.Max(toyGone, gone); if (b.Playing || b.Pose.Sit > 0 || b.Pose.Move < 0.5) stops = false;
                }
                var h2 = new Brain(5, one); var mh = NewInput(65); Go(h2, ref mh, 0.5, 0, 3); mh.Hide = true; Go(h2, ref mh, 12, 0, 0, () => { if (h2.Playing) still = false; });
                Check(one.Name + ": ngồi yên 5 giây thì tự chơi, đủ cả hai kiểu", first > 4.3 && first < 5.3 && tease && toy, "bắt đầu sau " + first.ToString("0.0") + " s");
                Check(one.Name + ": lúc chơi không che con trỏ, không bị cắt hình", worst <= 0.10 && inside, "che nhiều nhất " + worst.ToString("0.00") + " ở " + worstAt + "°" + (inside ? "" : ", bị cắt"));
                Check(one.Name + ": động chuột là bỏ chơi ngay; ở ô nhập chữ thì không chơi", stops && still && toyGone < 0.25, "đồ chơi biến mất sau " + toyGone.ToString("0.00") + " s");
            }

            // Touchpad: đường vuốt hai ngón ghi lại trên máy thật (touchpad cao 2742 đơn vị), và các động tác không được nhầm thành cuộn.
            {
                const double tall = 2742;
                Func<double[][], int[]> play = path =>
                {
                    var g = new TwoFingers(); int up = 0, dn = 0;
                    for (int i = 0; i + 1 < path.Length; i++)
                        for (int k = 0; k < 13; k++)                    // máy gửi khoảng 140 gói mỗi giây, mẫu ghi cách nhau 0,1 giây
                        {
                            double u = k / 13.0; Func<int, double> at = n => path[i][n] + (path[i + 1][n] - path[i][n]) * u;
                            int s = g.Frame(new[] { new Finger { Id = 0, X = at(0), Y = at(1) }, new Finger { Id = 1, X = at(2), Y = at(3) } }, 2, tall);
                            if (s < 0) up++; if (s > 0) dn++;
                        }
                    return new[] { up, dn };
                };
                int[] rise = play(new[] { new[] { 3024.0, 1341, 2407, 1851 }, new[] { 3057.0, 1166, 2403, 1707 }, new[] { 3067.0, 1005, 2399, 1547 }, new[] { 3105.0, 787, 2419, 1308 }, new[] { 3155.0, 609, 2460, 1085 } });
                int[] fall = play(new[] { new[] { 3174.0, 404, 2521, 801 }, new[] { 3137.0, 490, 2490, 883 }, new[] { 3067.0, 649, 2420, 1073 }, new[] { 3007.0, 786, 2363, 1263 }, new[] { 2956.0, 910, 2334, 1415 }, new[] { 2850.0, 1243, 2282, 1782 }, new[] { 2764.0, 1544, 2247, 2107 } });
                Check("touchpad: vuốt hai ngón lên và xuống đều nhận đúng chiều", rise[0] >= 8 && rise[1] == 0 && fall[1] >= 12 && fall[0] == 0, "lên " + rise[0] + " nấc, xuống " + fall[1] + " nấc");
                int[] slow = play(new[] { new[] { 1000.0, 1000, 1600, 1000 }, new[] { 1000.0, 1030, 1600, 1026 }, new[] { 1002.0, 1062, 1601, 1055 }, new[] { 1003.0, 1095, 1602, 1088 }, new[] { 1003.0, 1130, 1602, 1121 }, new[] { 1003.0, 1166, 1602, 1156 } });
                int[] rest = play(new[] { new[] { 1000.0, 1000, 1600, 1000 }, new[] { 1008.0, 1012, 1594, 993 }, new[] { 995.0, 990, 1607, 1010 }, new[] { 1004.0, 1009, 1599, 1004 } });
                int[] pinch = play(new[] { new[] { 1000.0, 900, 1600, 1500 }, new[] { 1100.0, 1050, 1500, 1350 }, new[] { 1200.0, 1150, 1400, 1250 } });
                int[] side = play(new[] { new[] { 1000.0, 1000, 1600, 1000 }, new[] { 1200.0, 1020, 1800, 1015 }, new[] { 1500.0, 1060, 2100, 1050 }, new[] { 1800.0, 1110, 2400, 1100 } });
                var one = new TwoFingers(); int single = 0; for (int i = 0; i < 60; i++) single += Math.Abs(one.Frame(new[] { new Finger { Id = 0, X = 1000, Y = 1000 + i * 20 } }, 1, tall));
                Check("touchpad: vuốt chậm vẫn nhận; để yên, chụm, vuốt ngang, một ngón thì không", slow[1] >= 2 && slow[0] == 0 && rest[0] + rest[1] + pinch[0] + pinch[1] + side[0] + side[1] + single == 0, "chậm " + slow[1] + ", yên " + (rest[0] + rest[1]) + ", chụm " + (pinch[0] + pinch[1]) + ", ngang " + (side[0] + side[1]) + ", một ngón " + single);
            }

            // Cài đặt: lưu rồi đọc lại đúng, tệp lạ hoặc hỏng thì dùng mặc định.
            {
                string tmp = Path.Combine(Path.GetTempPath(), "ctc-" + Guid.NewGuid().ToString("N"), "a.txt");
                bool fresh = Settings.Load(tmp).FirstRun;
                new Settings { Dot = true, Prints = false, Sound = false, Size = 175, Skin = Skin.Find("tho") }.Save(tmp);
                Settings s = Settings.Load(tmp);
                bool same = s.Dot && !s.Prints && !s.Sound && s.Size == 175 && s.Skin.Id == "tho" && !s.FirstRun;
                File.WriteAllText(tmp, "che-do=cham\r\nkich-thuoc=100\r\n"); Settings old = Settings.Load(tmp);      // tệp của bản đầu tiên
                File.WriteAllText(tmp, "kich-thuoc=9999\r\ncon-vat=rong\r\n===\r\nxyz"); Settings bad = Settings.Load(tmp);
                Directory.Delete(Path.GetDirectoryName(tmp), true);
                Check("cài đặt lưu và đọc lại đúng, tệp cũ và tệp hỏng vẫn dùng được", fresh && same && old.Dot && old.Prints && old.Sound && old.Size == 100 && bad.Size == 100 && bad.Skin == Skin.All[0]);
            }

            // Tiếng kêu: con nào cũng có tệp đúng định dạng, ngắn, không câm, không vỡ tiếng; mỗi lần cao thấp hơi khác nhau.
            foreach (Skin one in Skin.All)
            {
                int low = int.MaxValue, high = 0, peak = 0; byte[] wav = null;
                for (int i = 0; i < 200; i++) { wav = Voice.Call(one); int rate = BitConverter.ToInt32(wav, 24); low = Math.Min(low, rate); high = Math.Max(high, rate); if (BitConverter.ToInt32(wav, 28) != rate * 2) peak = 99999; }
                for (int i = 44; i < wav.Length; i += 2) peak = Math.Max(peak, Math.Abs((int)BitConverter.ToInt16(wav, i)));
                double seconds = (wav.Length - 44) / 44100.0;
                Check("tiếng kêu " + one.Name, Encoding.ASCII.GetString(wav, 0, 4) == "RIFF" && Encoding.ASCII.GetString(wav, 36, 4) == "data" && BitConverter.ToInt32(wav, 40) == wav.Length - 44
                    && seconds > 0.15 && seconds < 0.7 && peak > 6000 && peak < 20000 && low >= 20727 && high <= 23373 && high - low > 1500, seconds.ToString("0.00") + " giây, " + low + "-" + high + " Hz, đỉnh " + peak);
            }

            log.AppendLine(failed == 0 ? "TẤT CẢ ĐẠT" : failed + " MỤC HỎNG");
            File.WriteAllText(file, log.ToString(), Encoding.UTF8);
            return failed;
        }
    }
}
