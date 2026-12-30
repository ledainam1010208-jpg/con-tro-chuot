using System;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Imaging;

namespace MeoConTro
{
    /// <summary>
    /// Một con vật ngồi trong nhà: nhìn theo con trỏ, đứng dậy khi được rê chuột tới, cuộn tròn biến đi khi được gọi ra ngoài.
    /// Vẽ ở luồng khác để con vật ngoài màn hình vẫn chạy mượt.
    /// </summary>
    sealed class Resident
    {
        public const double Height = 96;               // chiều cao con vật, đơn vị WPF
        const double Leave = 0.55;
        public readonly Image Image = new Image { IsHitTestVisible = false, Stretch = Stretch.None, HorizontalAlignment = HorizontalAlignment.Center };
        readonly Renderer ren = new Renderer(); readonly double turn; readonly Random rnd;
        WriteableBitmap bitmap; Pose pose, drawn; bool busy; double scale;
        double look, nod, stand, away, now, blinkAt, flickAt; bool first = true;

        public Resident(Skin skin, int seed)
        {
            rnd = new Random(seed); turn = (rnd.NextDouble() - 0.5) * 0.5;         // mỗi con ngồi hơi lệch một kiểu
            pose = new Pose { Skin = skin, Lid = 1, Sit = 1, Paw = 1, Yaw = Math.PI / 2 + turn };
            blinkAt = 1 + rnd.NextDouble() * 4; flickAt = 2 + rnd.NextDouble() * 5;
        }

        static double Clamp(double v, double a, double b) { return v < a ? a : v > b ? b : v; }
        static double Ease(double t) { t = Clamp(t, 0, 1); return t * t * (3 - 2 * t); }

        /// <summary>dx, dy: con trỏ so với đầu con vật. outside: đang ở ngoài chạy theo chuột. still: người dùng tắt hiệu ứng chuyển động.</summary>
        public void Step(double dt, double dx, double dy, bool hover, bool outside, bool still, double dpi)
        {
            now += dt;
            if (first || still) away = outside ? 1 : 0;
            else away = Clamp(away + (outside ? dt : -dt) / Leave, 0, 1);

            // Đầu quay về phía con trỏ, coi như con trỏ nằm trên mặt kính cách một quãng
            double a = first ? 1 : 1 - Math.Exp(-dt / 0.09);
            look += (Clamp(Math.Atan2(dx, 230) + turn, -0.95, 0.95) - look) * a;
            nod += (Clamp(Math.Atan2(dy, 330), -0.30, 0.38) - nod) * a;
            stand = Clamp(stand + (hover ? dt : -dt) / 0.16, 0, 1);

            double b = now - blinkAt, f = now - flickAt, span = pose.Skin.Kind == Kind.Dog ? 1.2 : 0.9;
            pose.Lid = still || b < 0 ? 1 : b < 0.06 ? 1 - b / 0.06 : b < 0.10 ? 0 : b < 0.18 ? (b - 0.10) / 0.08 : 1;
            if (b > 0.18) blinkAt = now + 2 + rnd.NextDouble() * 4;
            if (hover && f < 0) { flickAt = now; f = 0; }                           // được để ý thì vẫy đuôi
            pose.TailFlick = still || f < 0 || f > span ? 0 : Math.Sin(f / span * Math.PI * 2 * (pose.Skin.Kind == Kind.Dog ? 5 : 1)) * Math.Sin(f / span * Math.PI);
            if (f > span) flickAt = now + (hover ? 0.2 : 4 + rnd.NextDouble() * 6);

            pose.HeadYaw = look; pose.HeadPitch = nod; pose.Sit = 1 - Ease(stand);
            pose.Curl = Ease(away / 0.35); pose.Roll = Ease(away) * Math.PI * 2 * pose.Curl;
            pose.Spark = away <= 0.45 || away >= 1 ? 0 : (away - 0.45) / 0.55;
            Image.Opacity = 1 - Ease((away - 0.55) / 0.35);
            Image.Visibility = away >= 1 ? Visibility.Hidden : Visibility.Visible;

            if (busy || away >= 1 || !(first || scale != dpi || Moved())) { first = false; return; }
            first = false; busy = true; scale = dpi; drawn = pose;
            Pose copy = pose;
            Task.Run(() => Rig.Draw(ren, ref copy, Height * dpi)).ContinueWith(t => Show(dpi), TaskScheduler.FromCurrentSynchronizationContext());
        }

        bool Moved()
        {
            return Math.Abs(pose.HeadYaw - drawn.HeadYaw) + Math.Abs(pose.HeadPitch - drawn.HeadPitch) > 0.012 || pose.Lid != drawn.Lid || pose.TailFlick != drawn.TailFlick
                || pose.Sit != drawn.Sit || pose.Curl != drawn.Curl || pose.Roll != drawn.Roll || pose.Spark != drawn.Spark;
        }

        void Show(double dpi)
        {
            if (bitmap == null || bitmap.PixelWidth != ren.Size || bitmap.DpiX != 96 * dpi)
                Image.Source = bitmap = new WriteableBitmap(ren.Size, ren.Size, 96 * dpi, 96 * dpi, PixelFormats.Pbgra32, null);
            bitmap.WritePixels(new Int32Rect(0, 0, ren.Size, ren.Size), ren.Pixels, ren.Size * 4, 0);
            busy = false;
        }

        /// <summary>Hàng dấu chân con vật để lại ở chỗ ngồi khi ra ngoài.</summary>
        public static Canvas Tracks(Skin skin, double dpi)
        {
            var c = new Canvas { IsHitTestVisible = false };
            for (int i = 0; i < 6; i++)
            {
                var p = new Print(); int foot = i % 4;
                Trail.Stamp(p, skin, foot, 0.42, Height * 1.25 * dpi);
                var b = BitmapSource.Create(p.Size, p.Size, 96 * dpi, 96 * dpi, PixelFormats.Pbgra32, null, p.Pixels, p.Size * 4);
                var img = new Image { Source = b, Stretch = Stretch.None, Opacity = 0.95 - i * 0.12 };
                Canvas.SetLeft(img, -34 + i * 15 - p.Size / dpi / 2); Canvas.SetTop(img, -12 + i * 6 + (i % 2 == 0 ? -7 : 7) - p.Size / dpi / 2);
                c.Children.Add(img);
            }
            return c;
        }
    }
}
