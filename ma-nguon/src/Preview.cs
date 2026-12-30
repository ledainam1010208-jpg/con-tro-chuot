using System;
using System.Diagnostics;
using System.Drawing;
using System.Windows.Forms;

namespace MeoConTro
{
    /// <summary>Cửa sổ thử riêng, dùng đúng bộ não và bộ vẽ của ứng dụng, không đụng tới con trỏ hệ thống.</summary>
    sealed class Preview : Form
    {
        sealed class Canvas : Control { public Canvas() { SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.OptimizedDoubleBuffer | ControlStyles.UserPaint | ControlStyles.ResizeRedraw, true); } }

        readonly Canvas canvas = new Canvas { Dock = DockStyle.Fill };
        readonly Timer timer = new Timer { Interval = 15 };
        readonly Stopwatch clock = Stopwatch.StartNew();
        readonly Brain brain = new Brain(7);
        readonly Renderer ren = new Renderer();
        readonly Trail trail = new Trail(); int script; double t0, last; bool dark, down, was; int clicks, wheel; Point mouse;

        public Preview()
        {
            Text = "Mèo con trỏ: cửa sổ thử"; ClientSize = new Size(1100, 720); StartPosition = FormStartPosition.CenterScreen; AutoScaleMode = AutoScaleMode.Dpi;
            var side = new FlowLayoutPanel { Dock = DockStyle.Left, FlowDirection = FlowDirection.TopDown, AutoSize = true, Padding = new Padding(10), WrapContents = false };
            foreach (Skin k in Skin.All) { Skin one = k; Add(side, one.Name, delegate { brain.Skin = one; }); }
            side.Controls.Add(new Label { Height = 8 });
            for (int i = 0; i < Demo.Names.Length; i++) { int k = i; Add(side, Demo.Names[i], delegate { script = k; t0 = clock.Elapsed.TotalSeconds; }); }
            Add(side, "Theo chuột trong khung", delegate { script = -1; });
            Add(side, "Đổi nền sáng/tối", delegate { dark = !dark; });
            Controls.Add(canvas); Controls.Add(side);
            canvas.MouseMove += (s, e) => mouse = e.Location;
            canvas.MouseDown += (s, e) => { if (e.Button == MouseButtons.Left) { down = true; clicks++; } };
            canvas.MouseUp += (s, e) => { if (e.Button == MouseButtons.Left) down = false; };
            canvas.MouseWheel += (s, e) => wheel += e.Delta;
            canvas.MouseEnter += (s, e) => canvas.Focus();
            canvas.Paint += (s, e) => Draw(e.Graphics);
            timer.Tick += (s, e) => canvas.Invalidate();
            timer.Start();
        }

        static void Add(Control to, string text, EventHandler click)
        {
            var b = new Button { Text = text, AutoSize = true, MinimumSize = new Size(190, 34), Margin = new Padding(3, 3, 3, 5) };
            b.Click += click; to.Controls.Add(b);
        }

        void Draw(Graphics g)
        {
            double now = clock.Elapsed.TotalSeconds, h = 100 * DeviceDpi / 96.0;
            var m = new Input { H = h, Dip = h / Config.HeightDip, DragPx = 4, R = canvas.Width, B = canvas.Height };
            if (script >= 0)
            {
                double x, y; bool d, w, hide;
                Demo.Script(script, now - t0, out x, out y, out d, out w, out hide);
                m.X = canvas.Width / 2.0 + x * h * 0.62; m.Y = canvas.Height / 2.0 + y * h * 0.62;
                m.Down = d; m.Clicks = d && !was ? 1 : 0; was = d; m.Wheel = w ? Demo.WheelSign(script) : 0; m.Hide = hide;
            }
            else { m.X = mouse.X; m.Y = mouse.Y; m.Down = down; m.Clicks = clicks; m.Wheel = Math.Sign(wheel); }
            clicks = wheel = 0;
            double dt = now - last; brain.Step(dt, ref m); last = now;

            g.Clear(dark ? Color.FromArgb(24, 26, 30) : Color.FromArgb(238, 238, 234));
            Rig.Draw(ren, ref brain.Pose, h);
            trail.Step(dt, brain, ren, h, true);
            foreach (Print p in trail.Prints) if (p.Level > 0) Demo.Blit(g, p.Pixels, p.Size, (int)Math.Round(p.X), (int)Math.Round(p.Y), (double)p.Level / Print.Levels);
            Demo.Blit(g, ren.Pixels, ren.Size, (int)Math.Round(brain.CenterX), (int)Math.Round(brain.CenterY), brain.Alpha);
            g.SmoothingMode = System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
            if (!m.Hide) Demo.Dot(g, m.X, m.Y, h);
        }

        protected override void Dispose(bool disposing) { if (disposing) timer.Dispose(); base.Dispose(disposing); }
    }
}
