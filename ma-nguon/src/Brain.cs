using System;

namespace MeoConTro
{
    /// <summary>Đầu vào mỗi khung hình. Tọa độ và biên màn hình tính bằng pixel thật.</summary>
    struct Input
    {
        public double X, Y, H, Dip, DragPx;
        public double L, T, R, B;
        public bool Down, Hide;
        public int Clicks, Wheel;    // số lần nhấn và số nấc cuộn (âm = xuống) từ khung trước
    }

    /// <summary>Biến chuyển động chuột thành tư thế mèo. Không biết gì về Windows nên chạy thử và kiểm tra được.</summary>
    sealed class Brain
    {
        const double Tau = Math.PI * 2;
        readonly Random rnd;
        double now, px, py, vx, vy, anchorX, anchorY, lastMove = -9, lastBusy;
        bool started;
        double heading = Math.PI / 4, yaw = Math.PI / 4, headYaw = Math.PI / 4;
        double sit, curl, roll, rollVel, lastWheel = -9; int rollDir; bool rolling;
        double beatT = -1, beatSpeed = 1; int beats; bool again, pending, wasDown, dragging; double downX, downY;
        double blinkAt = 2, flickAt = 3, swing; bool blinking, flicking;

        public Pose Pose;
        double morph = -1;

        /// <summary>Đổi con vật: con cũ cuộn tròn, xoay một vòng, lông quét sang con mới rồi mở người.</summary>
        public Skin Skin
        {
            get { return Pose.Next ?? Pose.Skin; }
            set
            {
                if (value == Skin) return;
                if (!started) { Pose.Skin = value; return; }          // chưa hiện lần nào thì không cần hiệu ứng
                Pose.Skin = Pose.Shown;                               // đổi tiếp khi đang đổi dở: đi từ con đang thấy
                Pose.Next = value; Pose.Wipe = 0; morph = 0;
                if (!rolling && curl == 0) { roll = 0; rollVel = 0; }
                rolling = true; lastWheel = now; rollDir = 1; beatT = -1;
            }
        }
        /// <summary>Hướng đi trên màn hình.</summary>
        public double Yaw { get { return yaw; } }
        public double CenterX, CenterY;
        public double Alpha { get; private set; }
        /// <summary>false khi mèo đứng yên hẳn, không cần vẽ lại.</summary>
        public bool Active { get; private set; }
        public bool Rolling { get { return rolling; } }
        public bool Dragging { get { return dragging; } }
        public double Speed { get { return Math.Sqrt(vx * vx + vy * vy); } }

        public Brain(int seed, Skin skin = null) { rnd = new Random(seed); Pose.Skin = skin ?? Skin.All[0]; Pose.Paw = 1; Pose.Lid = 1; }

        static double Clamp(double v, double a, double b) { return v < a ? a : v > b ? b : v; }
        static double Wrap(double a) { a %= Tau; return a > Math.PI ? a - Tau : a < -Math.PI ? a + Tau : a; }
        static double Ease(double t) { t = Clamp(t, 0, 1); return t * t * (3 - 2 * t); }
        static double Follow(double dt, double tau) { return 1 - Math.Exp(-dt / tau); }
        static double Toward(double v, double target, double step) { return v < target ? Math.Min(target, v + step) : Math.Max(target, v - step); }

        /// <summary>Đổi hướng trên màn hình thành hướng trên mặt đất nhìn chếch.</summary>
        static double Deep(double a) { return Math.Atan2(Math.Sin(a) * Config.Depth, Math.Cos(a)); }

        public static void Offset(double angle, out double x, out double y)
        {
            double k = angle / (Math.PI / 8); k -= Math.Floor(k / 16) * 16;
            int i = (int)k % 16, j = (i + 1) % 16; double t = k - Math.Floor(k);
            x = Config.OffsetX[i] + (Config.OffsetX[j] - Config.OffsetX[i]) * t;
            y = Config.OffsetY[i] + (Config.OffsetY[j] - Config.OffsetY[i]) * t;
        }

        /// <summary>Gần mép màn hình thì chọn phía đặt mèo gần hướng cũ nhất mà không bị cắt.</summary>
        static double KeepOnScreen(double want, ref Input m)
        {
            double best = want, cost = double.MaxValue;
            for (int i = 0; i <= 12; i++)
                for (int s = -1; s <= 1; s += 2)
                {
                    double a = want + s * i * Math.PI / 12, ox, oy;
                    Offset(a, out ox, out oy);
                    double cx = m.X + ox * m.H, cy = m.Y + oy * m.H;
                    double over = Math.Max(0, m.L - (cx - 0.36 * m.H)) + Math.Max(0, cx + 0.36 * m.H - m.R)
                                + Math.Max(0, m.T - (cy - 0.52 * m.H)) + Math.Max(0, cy + 0.52 * m.H - m.B);
                    if (i == 0 && over == 0) return want;
                    double c = over / m.H * 8 + i * 0.08;
                    if (c < cost) { cost = c; best = a; }
                }
            return best;
        }

        public void Step(double dt, ref Input m)
        {
            if (!started) { started = true; px = anchorX = m.X; py = anchorY = m.Y; }
            dt = Clamp(dt, 0.0005, 0.15);
            now += dt;

            // --- Vận tốc và hướng ---
            double a = Follow(dt, Config.VelocityTau);
            vx += ((m.X - px) / dt / m.H - vx) * a; vy += ((m.Y - py) / dt / m.H - vy) * a;
            px = m.X; py = m.Y;
            double ax = m.X - anchorX, ay = m.Y - anchorY, speed = Speed;
            if (ax * ax + ay * ay > Config.DeadZoneDip * Config.DeadZoneDip * m.Dip * m.Dip)
            {
                heading = speed > 0.3 ? Math.Atan2(vy, vx) : Math.Atan2(ay, ax);
                anchorX = m.X; anchorY = m.Y; lastMove = now;
            }
            bool moving = now - lastMove < Config.StopDelay;

            double aim = KeepOnScreen(heading, ref m);
            double before = yaw;
            yaw = Wrap(yaw + Clamp(Wrap(aim - yaw) * Follow(dt, Config.TurnTau), -22 * dt, 22 * dt));
            headYaw = Wrap(headYaw + Clamp(Wrap(aim - headYaw) * Follow(dt, Config.HeadTau), -34 * dt, 34 * dt));
            double turnRate = Wrap(yaw - before) / dt;

            // --- Nút chuột, kéo, vỗ ---
            if (m.Clicks > 0 || (m.Down && !wasDown)) { downX = m.X; downY = m.Y; dragging = false; }
            if (m.Down && !dragging && Math.Max(Math.Abs(m.X - downX), Math.Abs(m.Y - downY)) > m.DragPx) dragging = true;
            if (!m.Down) dragging = false;
            wasDown = m.Down;
            if (m.Clicks > 0)
            {
                if (beatT < 0)
                {
                    beatT = 0; beatSpeed = 1; beats = 0; again = pending = false;
                    Pose.Paw = Math.Cos(yaw) < 0 ? 1 : -1;       // giơ chân ở phía người xem để thấy rõ
                }
                else pending = true;                              // bấm đúp: nối thêm đúng một nhịp
                rolling = false;
            }
            if (dragging) { beatT = -1; pending = false; }
            StepSwipe(dt, m.Down && !dragging);

            // --- Lăn khi cuộn ---
            if (m.Wheel != 0 && !dragging)
            {
                if (!rolling && curl == 0) { roll = 0; rollVel = 0; }
                rolling = true; lastWheel = now;
                rollDir = m.Wheel < 0 ? Config.WheelDownRoll : -Config.WheelDownRoll;
            }
            StepRoll(dt, speed);
            StepMorph(dt);

            // --- Bước chân ---
            double wantMove = moving && !rolling ? Clamp(speed / Config.WalkSpeed, 0.35, 1) : 0;
            double wantRun = moving && !rolling ? Ease((speed - Config.WalkSpeed) / (Config.RunSpeed - Config.WalkSpeed)) : 0;
            Pose.Move += (wantMove - Pose.Move) * Follow(dt, wantMove > Pose.Move ? 0.04 : 0.075);
            Pose.Run += (wantRun - Pose.Run) * Follow(dt, wantRun > Pose.Run ? 0.06 : 0.10);
            if (Pose.Move < 0.01 && !moving) { Pose.Move = 0; Pose.Run = 0; Pose.Phase = 0; }
            Pose.Phase = (Pose.Phase + dt * (2.1 + 2.7 * Pose.Run) * (Pose.Move > 0 ? 1 : 0)) % 1000;

            // --- Ngồi ---
            bool busy = moving || m.Down || rolling || curl > 0 || beatT >= 0 || morph >= 0;
            if (busy) lastBusy = now;
            bool wantSit = now - lastBusy > Config.SitDelay;
            sit = Toward(sit, wantSit ? 1 : 0, dt / (wantSit ? Config.SitTime : Config.StandTime));

            bool idleAnim = StepIdle();

            // --- Đuôi trễ sau hông, đánh ngược với thân khi vỗ ---
            double wantSwing = Clamp(turnRate * 0.06, -1.1, 1.1) + Math.Sin(Pose.Phase * Tau) * 0.16 * Pose.Move + Pose.Paw * (0.55 * Pose.Strike - 0.35 * Pose.Wind);
            swing += (wantSwing - swing) * Follow(dt, 0.07);

            // --- Ghép tư thế ---
            double body = Deep(yaw), s = Ease(sit), toViewer = Wrap(Math.PI / 2 - body), bias = 0;
            if (Math.Abs(toViewer) < 2.2) bias = Clamp(toViewer * 0.6, -Config.SitTurnToViewer, Config.SitTurnToViewer) * s;   // xoay nửa chừng, không chính diện hẳn
            Pose.Yaw = body + bias;
            Pose.HeadYaw = -Clamp(Wrap(Deep(headYaw) - body), -1.0, 1.0);
            Pose.HeadPitch = 0.06 * Pose.Run;
            Pose.Sit = s;
            Pose.Curl = Ease(curl);
            Pose.Roll = Wrap(roll) * Pose.Curl;
            Pose.TailSwing = swing;

            double ox, oy;
            Offset(yaw, out ox, out oy);
            double off = 1 + Config.RunGap * Pose.Run + Config.BallGap / Math.Sqrt(ox * ox + oy * oy) * Pose.Curl;
            ox *= off; oy *= off;
            double lag = Math.Min(Config.LagTime, Config.LagMax / Math.Max(speed, 0.001));
            ox -= vx * lag; oy -= vy * lag;
            // Phần còn lấn mép (nhất là ở góc) thì đẩy mèo vào trong, tức là ra xa chấm chứ không đè lên chấm.
            CenterX = Clamp(m.X + ox * m.H, m.L + 0.42 * m.H, m.R - 0.42 * m.H); CenterY = Clamp(m.Y + oy * m.H, m.T + 0.62 * m.H, m.B - 0.58 * m.H);
            Pose.DotX = (m.X - CenterX) / m.H; Pose.DotY = (m.Y - CenterY) / m.H;

            Alpha = Toward(Alpha, m.Hide ? 0 : 1, dt / Config.FadeTime);

            Active = busy || idleAnim || Pose.Move > 0 || speed > 0.02 || Math.Abs(Wrap(aim - yaw)) > 0.004 || Math.Abs(swing) > 0.01
                || sit != (wantSit ? 1 : 0) || !wantSit || Pose.Wind > 0 || Pose.Strike > 0 || Alpha != (m.Hide ? 0 : 1);
        }

        void StepSwipe(double dt, bool hold)
        {
            if (beatT < 0)
            {
                double keep = Math.Exp(-dt / 0.035);
                Pose.Wind = Pose.Wind < 0.01 ? 0 : Pose.Wind * keep; Pose.Strike = Pose.Strike < 0.01 ? 0 : Pose.Strike * keep;
                return;
            }
            double old = beatT; beatT += dt * beatSpeed;
            if (old < Config.HoldEnd && beatT >= Config.HoldEnd)
            {
                again = hold || pending;
                if (hold && beats == 0) beatSpeed = (Config.SwipeEnd - Config.LiftEnd) / Config.RepeatSlow;
            }
            if (beatT >= Config.SwipeEnd)
            {
                if (again && (hold || pending))
                {
                    // Các nhịp nối bắt đầu từ lúc chân đã giơ sẵn, nhanh dần khi giữ nút.
                    double period = Config.RepeatSlow + (Config.RepeatFast - Config.RepeatSlow) * Math.Min(1.0, (double)beats / Config.RepeatRamp);
                    beats++;
                    beatT = Config.LiftEnd + (beatT - Config.SwipeEnd);
                    beatSpeed = (Config.SwipeEnd - Config.LiftEnd) / period;
                }
                else if (pending) { beatT = 0; beatSpeed = 1; }
                else { beatT = -1; Pose.Strike = 0; return; }      // chân đang giơ (nếu có) tự hạ dần
                again = pending = false;
            }
            double t = beatT;
            if (t < Config.LiftEnd) { Pose.Wind = Math.Max(Pose.Wind, Ease(t / Config.LiftEnd)); Pose.Strike = 0; }
            else if (t < Config.ReachEnd) { double e = Ease((t - Config.LiftEnd) / (Config.ReachEnd - Config.LiftEnd)); Pose.Wind = 1 - e; Pose.Strike = e; }
            else if (t < Config.HoldEnd) { Pose.Wind = 0; Pose.Strike = 1; }
            else { double e = Ease((t - Config.HoldEnd) / (Config.SwipeEnd - Config.HoldEnd)); Pose.Strike = 1 - e; Pose.Wind = again ? e : 0; }
        }

        void StepMorph(double dt)
        {
            if (morph < 0) return;
            morph += dt;
            Pose.Wipe = Ease((morph - Config.MorphStart) / (Config.MorphEnd - Config.MorphStart));
            Pose.Spark = Clamp((morph - Config.SparkStart) / (Config.SparkEnd - Config.SparkStart), 0, 1);
            if (Pose.Next != null && Pose.Wipe >= 1) { Pose.Skin = Pose.Next; Pose.Next = null; }
            if (morph >= Config.SparkEnd) { morph = -1; Pose.Spark = 0; }
        }

        void StepRoll(double dt, double speed)
        {
            if (rolling && speed > Config.FleeRollSpeed && Pose.Next == null) rolling = false;
            bool open = !rolling;
            if (rolling)
            {
                double w = Tau / Config.RollTurn * (morph >= 0 ? Config.MorphSpin : 1), want = rollDir * w;
                if (now - lastWheel > Config.RollLinger)
                {
                    // Lăn nốt vòng đang dở theo đúng chiều rồi mở người; không tích lũy vòng.
                    double done = roll * rollDir, full = Math.Ceiling(done / Tau - 0.08) * Tau;
                    if (full < Tau) full = Tau;
                    double left = full - done;
                    want = rollDir * Clamp(left / 0.07, 0.8, w);
                    if (left < 0.40) open = true;
                    if (left < 0.03) { rolling = false; roll = 0; rollVel = 0; }
                }
                rollVel += (want - rollVel) * Follow(dt, 0.05);
                if (rolling && curl > 0.25) roll += rollVel * dt;
                if (Math.Abs(roll) > Tau * 2) roll -= Math.Sign(roll) * Tau;      // nối pha liên tục
            }
            curl = Toward(curl, open ? 0 : 1, dt / Config.CurlTime);
            if (curl == 0 && !rolling) roll = 0;
        }

        bool StepIdle()
        {
            // Lúc nghỉ chỉ kiểm tra 10 lần/giây, nên bắt đầu tính từ khung đầu tiên nhìn thấy để không mất phần đầu động tác.
            if (!blinking && now >= blinkAt) { blinking = true; blinkAt = now; }
            if (!flicking && now >= flickAt) { flicking = true; flickAt = now; }
            double b = now - blinkAt, f = now - flickAt;
            Pose.Lid = b < 0 ? 1 : b < 0.06 ? 1 - b / 0.06 : b < 0.10 ? 0 : b < 0.18 ? (b - 0.10) / 0.08 : 1;
            if (b > 0.18) { blinking = false; blinkAt = now + 2.2 + rnd.NextDouble() * 3.6; }
            Pose.TailFlick = f < 0 || sit < 1 ? 0 : Math.Sin(f / 0.9 * Tau * (Pose.Skin.Kind == Kind.Dog ? 4 : 1)) * Math.Sin(f / 0.9 * Math.PI);
            if (f > 0.9) { flicking = false; flickAt = now + 4 + rnd.NextDouble() * 6; }
            return (b >= 0 && b <= 0.18) || (sit == 1 && f >= 0 && f <= 0.9);
        }
    }
}
