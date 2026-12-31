using System;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Imaging;

namespace MeoConTro
{
    /// <summary>Con vật ngồi trong cửa sổ WPF. Vẽ ở luồng khác để con vật ngoài màn hình vẫn chạy mượt.</summary>
    sealed class Resident : Sitter
    {
        public readonly Image Image = new Image { IsHitTestVisible = false, Stretch = Stretch.None, HorizontalAlignment = HorizontalAlignment.Center };
        WriteableBitmap bitmap; bool busy; double scale;

        public Resident(Skin skin, int seed) : base(skin, seed) { }

        public void Step(double dt, double dx, double dy, bool hover, bool outside, bool still, double dpi)
        {
            Advance(dt, dx, dy, hover, outside, still);
            Image.Opacity = Opacity;
            Image.Visibility = Gone ? Visibility.Hidden : Visibility.Visible;

            if (busy || Gone || !(scale != dpi || Moved())) return;
            busy = true; scale = dpi;
            Pose copy = Take();
            Task.Run(() => Rig.Draw(ren, ref copy, Height * dpi)).ContinueWith(t => Show(dpi), TaskScheduler.FromCurrentSynchronizationContext());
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
            for (int i = 0; i < TrackCount; i++)
            {
                double x, y, opacity;
                Print p = Track(skin, i, dpi, out x, out y, out opacity);
                var b = BitmapSource.Create(p.Size, p.Size, 96 * dpi, 96 * dpi, PixelFormats.Pbgra32, null, p.Pixels, p.Size * 4);
                var img = new Image { Source = b, Stretch = Stretch.None, Opacity = opacity };
                Canvas.SetLeft(img, x - p.Size / dpi / 2); Canvas.SetTop(img, y - p.Size / dpi / 2);
                c.Children.Add(img);
            }
            return c;
        }
    }
}
