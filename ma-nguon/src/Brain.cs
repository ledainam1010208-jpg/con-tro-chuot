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
        // --- Tự chơi khi vắng người ---
        /// <summary>false: chỉ ngồi, không tự chơi (dùng khi kiểm tra các động tác khác).</summary>
        public bool Playful = true;
        double calmSince = -1, playT = -1, playEnd, playRest = Config.PlayDelay, playTurn, playDir, toySize, toySide, toyFar, hitAt, nextBat, orbit;
        int played, bats, orbitWay; bool withToy, playBeat, orbits, strolling; double lastX, lastY, strollYaw, strollW, roomy;
        public bool Playing { get { return playT >= 0; } }
        public bool PlayingWithToy { get { return playT >= 0 && withToy; } }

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

            StepPlay(dt, ref m, moving || m.Down || m.Clicks > 0 || m.Wheel != 0 || m.Hide || rolling || morph >= 0 || (beatT >= 0 && !playBeat));
            double aim = KeepOnScreen(heading, ref m) + orbit;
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
                playBeat = false;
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
            StepStroll(dt, ref wantMove, ref wantRun);
            Pose.Move += (wantMove - Pose.Move) * Follow(dt, wantMove > Pose.Move ? 0.04 : 0.075);
            Pose.Run += (wantRun - Pose.Run) * Follow(dt, wantRun > Pose.Run ? 0.06 : 0.10);
            if (Pose.Move < 0.01 && !moving && !strolling) { Pose.Move = 0; Pose.Run = 0; Pose.Phase = 0; }
            Pose.Phase = (Pose.Phase + dt * (2.1 + 2.7 * Pose.Run) * (Pose.Move > 0 ? 1 : 0)) % 1000;

            // --- Ngồi ---
            bool busy = moving || m.Down || rolling || curl > 0 || (beatT >= 0 && !playBeat) || morph >= 0;
            if (busy) lastBusy = now;
            bool wantSit = now - lastBusy > Config.SitDelay;
            bool rest = wantSit && playT < 0;
            sit = Toward(sit, rest ? 1 : 0, dt / (rest ? Config.SitTime : playT >= 0 ? 0.24 : Config.StandTime));

            bool idleAnim = StepIdle();

            // --- Đuôi trễ sau hông, đánh ngược với thân khi vỗ ---
            double wantSwing = Clamp(turnRate * 0.06, -1.1, 1.1) + Math.Sin(Pose.Phase * Tau) * 0.16 * Pose.Move + Pose.Paw * (0.55 * Pose.Strike - 0.35 * Pose.Wind);
            swing += (wantSwing - swing) * Follow(dt, 0.07);

            // --- Ghép tư thế ---
            double body = Deep(yaw), s = Ease(sit), toViewer = Wrap(Math.PI / 2 - body), bias = 0;
            if (Math.Abs(toViewer) < 2.2) bias = Clamp(toViewer * 0.6, -Config.SitTurnToViewer, Config.SitTurnToViewer) * s;   // xoay nửa chừng, không chính diện hẳn
            Pose.Yaw = body + bias;
            if (strollW > 0) Pose.Yaw += Wrap(strollYaw - Pose.Yaw) * Ease(strollW);
            if (playTurn > 0) Pose.Yaw += Wrap(playDir - Pose.Yaw) * Ease(playTurn);
            Pose.HeadYaw = -Clamp(Wrap(Deep(headYaw) - body), -1.0, 1.0);
            Pose.HeadPitch = 0.06 * Pose.Run;
            Pose.Sit = s;
            Pose.Curl = Ease(curl);
            Pose.Roll = Wrap(roll) * Pose.Curl;
            Pose.TailSwing = swing;

            double ox, oy;
            Offset(yaw, out ox, out oy);
            double off = 1 + 0.27 * Ease(roomy) + Config.RunGap * Pose.Run + Config.BallGap / Math.Sqrt(ox * ox + oy * oy) * Pose.Curl;
            ox *= off; oy *= off;
            double lag = Math.Min(Config.LagTime, Config.LagMax / Math.Max(speed, 0.001));
            ox -= vx * lag; oy -= vy * lag;
            // Phần còn lấn mép (nhất là ở góc) thì đẩy mèo vào trong, tức là ra xa chấm chứ không đè lên chấm.
            CenterX = Clamp(m.X + ox * m.H, m.L + 0.42 * m.H, m.R - 0.42 * m.H); CenterY = Clamp(m.Y + oy * m.H, m.T + 0.62 * m.H, m.B - 0.58 * m.H);
            Pose.DotX = (m.X - CenterX) / m.H; Pose.DotY = (m.Y - CenterY) / m.H;
            Pose.AimX = Pose.DotX; Pose.AimY = Pose.DotY;
            if (toySize > 0) { V3 t = Rig.Ground(Pose.ToyAt); Pose.AimX = t.X; Pose.AimY = t.Y; }

            Alpha = Toward(Alpha, m.Hide ? 0 : 1, dt / Config.FadeTime);

            Active = busy || playT >= 0 || toySize > 0 || playTurn > 0 || strollW > 0 || idleAnim || Pose.Move > 0 || speed > 0.02 || Math.Abs(Wrap(aim - yaw)) > 0.004 || Math.Abs(swing) > 0.01
                || sit != (rest ? 1 : 0) || !wantSit || Pose.Wind > 0 || Pose.Strike > 0 || Alpha != (m.Hide ? 0 : 1);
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

        void StepPlay(double dt, ref Input m, bool disturbed)
        {
            if (beatT < 0) playBeat = false;
            if (disturbed) { if (playT >= 0) EndPlay(); calmSince = -1; played = 0; playRest = Config.PlayDelay; }
            else if (playT < 0)
            {
                if (!Playful || sit < 1 || Alpha < 1) calmSince = -1;
                else if (calmSince < 0) calmSince = now;
                else if (now - calmSince >= playRest) StartPlay(ref m);
            }
            if (playT >= 0)
            {
                playT += dt;
                if (!withToy) StepTease(); else if (Pose.Skin.Kind == Kind.Rabbit) StepCarrot(); else StepBall();
                if (playT >= playEnd) EndPlay();
            }
            bool toy = playT >= 0 && withToy && playT < playEnd - 0.35;
            // Quay người ngay cạnh con trỏ thì đầu có thể lướt qua nó: lùi ra trước khi quay, quay xong mới lại gần.
            roomy = Toward(roomy, playTurn > 0 || strollW > 0 || (playT >= 0 && (withToy || (orbits && playT > 1.5 && playT < 3.9))) ? 1 : 0, dt / 0.22);
            playTurn = Toward(playTurn, toy && playT > 0.22 ? 1 : 0, dt / (disturbed ? 0.10 : 0.32));
            toySize = Toward(toySize, toy && !(Pose.Toy == Toy.Carrot && Pose.ToyLeft <= 0) ? 1 : 0, dt / (disturbed ? 0.10 : 0.22));
            Pose.ToySize = Ease(toySize) * (1 + 0.25 * Math.Sin(Math.PI * toySize)); // nảy nhẹ khi hiện ra
            if (toySize <= 0) Pose.Toy = Toy.None;
            if (playT < 0) { Pose.Crouch = Toward(Pose.Crouch, 0, dt / 0.12); Pose.Eat = Toward(Pose.Eat, 0, dt / 0.12); }
        }

        void StartPlay(ref Input m)
        {
            playT = 0; bats = 0; hitAt = -9; calmSince = -1; orbit = 0; strolling = false;
            withToy = played == 0 ? rnd.Next(2) == 0 : !withToy;        // lần đầu ngẫu nhiên, sau đó thay phiên
            played++;
            playRest = played >= Config.PlayTimes ? Config.PlayRestLong : Config.PlayRestMin + rnd.NextDouble() * (Config.PlayRestMax - Config.PlayRestMin);
            if (withToy && !PlaceToy(ref m)) withToy = false;            // không đủ chỗ cho đồ chơi thì đùa với con trỏ
            orbitWay = rnd.Next(2) == 0 ? 1 : -1;
            // Chạy vòng quanh con trỏ chỉ khi bốn phía đều đủ chỗ
            orbits = m.X - m.L > 1.2 * m.H && m.R - m.X > 1.2 * m.H && m.Y - m.T > 1.4 * m.H && m.B - m.Y > 1.4 * m.H;
            nextBat = 0.95; toySide = 0;
            playEnd = withToy ? (Pose.Skin.Kind == Kind.Rabbit ? 6.9 : 7.2) : orbits ? 6.4 : 4.2;
        }

        /// <summary>Tìm hướng đặt đồ chơi: trong màn hình, không đè con trỏ, và ưu tiên góc nghiêng để thấy cả mặt con vật lẫn đường lăn.</summary>
        bool PlaceToy(ref Input m)
        {
            double best = 9;
            for (int i = 0; i < 24; i++)
            {
                double a = i * Tau / 24, cost = Math.Abs(Math.Sin(a) - 0.5);
                for (double r = 0.30; r <= 1.0; r += 0.115)
                for (double z = 0.1; z < 0.6; z += Pose.Skin.Kind == Kind.Dog ? 0.2 : 1)   // bóng của chó còn nảy lên cao
                for (double back = 1; back < 1.3; back += 0.27)                             // con vật lùi xa con trỏ một chút khi chơi
                {
                    V3 g = Rig.Ground(new V3(Math.Cos(a) * r, Math.Sin(a) * r, z)); double x = CenterX + g.X * m.H, y = CenterY + g.Y * m.H, dx = g.X - Pose.DotX * back, dy = g.Y - Pose.DotY * back;
                    if (x < m.L + 0.2 * m.H || x > m.R - 0.2 * m.H || y < m.T + 0.1 * m.H || y > m.B - 0.15 * m.H || dx * dx + dy * dy < 0.26 * 0.26) cost += 10;
                }
                if (Math.Abs(Wrap(a - Deep(yaw))) > 1.9) cost += 10;     // không quay đuôi vào con trỏ
                if (cost < best) { best = cost; playDir = a; }
            }
            if (best > 5) return false;
            Pose.Toy = Pose.Skin.Kind == Kind.Dog ? Toy.Ball : Pose.Skin.Kind == Kind.Rabbit ? Toy.Carrot : Toy.Yarn;
            Pose.ToyDir = playDir; Pose.ToyRoll = 0; Pose.ToyLeft = 1; toyFar = 0.9;
            MoveToy(0.9, 0, 0);
            return true;
        }

        void MoveToy(double far, double side, double high)
        {
            double r = Rig.ToyRadius(Pose.Toy), c = Math.Cos(playDir), s = Math.Sin(playDir);
            Pose.ToyRoll += (far - toyFar) / r; toyFar = far;
            Pose.ToyAt = new V3(far * c - side * s, far * s + side * c, r + high);
        }

        void EndPlay() { playT = -1; orbit = 0; strolling = false; }

        void Bat()
        {
            if (beatT >= 0) return;
            beatT = 0; beatSpeed = 1; beats = 0; again = pending = false; playBeat = true;
            Pose.Paw = Math.Cos(Pose.Yaw) < 0 ? 1 : -1;
        }

        static double Hump(double t, double a, double b, double soft) { return Ease((t - a) / soft) * (1 - Ease((t - b + soft) / soft)); }

        /// <summary>Đùa với con trỏ: rình và lắc mông, vỗ, chạy một vòng quanh nó, rồi vỗ tiếp.</summary>
        void StepTease()
        {
            double second = orbits ? 4.15 : 2.05;
            Pose.Crouch = Math.Max(Hump(playT, 0.20, 1.02, 0.16), Hump(playT, second, second + 0.72, 0.16));
            Pose.Wiggle = Math.Sin(playT * 2 * Math.PI * 4.2);
            double[] at = { 1.00, 1.32, second + 0.70, second + 1.00, second + 1.30 };
            if (bats < at.Length && playT >= at[bats]) { Bat(); bats++; }
            strolling = orbits && playT > 1.85 && playT < 3.85;
            orbit = !orbits || playT <= 1.85 ? 0 : orbitWay * Tau * Ease((playT - 1.85) / 2.0);
        }

        /// <summary>Mèo vờn cuộn len, chó hất bóng: vật chơi lăn ra xa rồi lăn về.</summary>
        void StepBall()
        {
            bool dog = Pose.Toy == Toy.Ball; const double Home = 0.54, Trip = 0.95;
            if (playT < 0.6) MoveToy(0.9 + (Home - 0.9) * Ease(playT / 0.6), 0, 0);
            if (playT >= nextBat && playT < playEnd - 1.5) { Bat(); hitAt = playT + 0.10; nextBat = playT + 1.12 + rnd.NextDouble() * 0.35; toySide = (rnd.NextDouble() - 0.5) * 0.36; }
            double t = (playT - hitAt) / Trip;
            if (t >= 0 && t < 1) MoveToy(Home + 0.32 * Math.Sin(Math.PI * t), toySide * Math.Sin(Math.PI * t), dog ? 0.42 * Math.Abs(Math.Sin(2 * Math.PI * t)) * (1 - 0.45 * t) : 0);
            else if (playT >= 0.6) MoveToy(Home, 0, 0);
            Pose.Crouch = Hump(playT, nextBat - 0.42, nextBat + 0.06, 0.14) * 0.8; Pose.Wiggle = Math.Sin(playT * 2 * Math.PI * 4.2);
        }

        /// <summary>Thỏ gặm cà rốt từng miếng cho tới hết, rồi nhảy mừng.</summary>
        void StepCarrot()
        {
            const double Bites = 6, From = 0.95, Each = 0.70; double t = playT - From, done = From + Bites * Each;
            MoveToy(0.52, 0, 0);
            Pose.ToyLeft = Clamp(1 - Math.Floor(Math.Max(0, t) / Each + 0.25) / Bites, 0, 1);
            double bite = t > 0 && playT < done ? 0.90 + 0.10 * Math.Sin(t / Each * Tau) * Math.Sin(playT * 34) : 1;
            Pose.Eat = Hump(playT, 0.55, done + 0.1, 0.22) * bite;
            strolling = playT > done + 0.35 && playT < done + 1.05;
        }

        /// <summary>Khi chạy vòng quanh con trỏ, thân quay theo hướng đang đi.</summary>
        void StepStroll(double dt, ref double move, ref double run)
        {
            if (strolling) { move = 0.9; run = 0.12; }                  // chạy quanh con trỏ hoặc nhảy mừng
            double dx = CenterX - lastX, dy = CenterY - lastY; lastX = CenterX; lastY = CenterY;
            bool around = strolling && !withToy;
            if (around && dx * dx + dy * dy > 0.01) { double a = Deep(Math.Atan2(dy, dx)); strollYaw = strollW <= 0 ? a : strollYaw + Wrap(a - strollYaw) * Follow(dt, 0.05); }
            strollW = Toward(strollW, around ? 1 : 0, dt / 0.18);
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
