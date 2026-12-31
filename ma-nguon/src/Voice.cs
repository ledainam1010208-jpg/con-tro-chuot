using System;
using System.Collections.Generic;
using System.IO;

namespace MeoConTro
{
    /// <summary>
    /// Tiếng kêu của từng con vật: tệp WAV 16 bit một kênh trong thư mục tieng, đầu tệp đúng 44 byte.
    /// Hai bản Windows và macOS dùng chung phần này; mỗi bản tự phát ra loa.
    /// </summary>
    static class Voice
    {
        static readonly Random rnd = new Random();
        static readonly Dictionary<Skin, byte[]> loaded = new Dictionary<Skin, byte[]>();

        /// <summary>
        /// Tệp WAV cho lần kêu này, luôn là cùng một mảng với mỗi con vật. Mỗi lần cao thấp hơn kém tối đa 6% cho đỡ giống máy:
        /// chỉ cần ghi lại tần số lấy mẫu ở đầu tệp.
        /// </summary>
        public static byte[] Call(Skin skin)
        {
            byte[] wav;
            if (!loaded.TryGetValue(skin, out wav))
                using (Stream s = typeof(Voice).Assembly.GetManifestResourceStream("tieng." + skin.Id + ".wav"))
                using (var m = new MemoryStream()) { s.CopyTo(m); loaded[skin] = wav = m.ToArray(); }
            int rate = (int)(22050 * (0.94 + 0.12 * rnd.NextDouble()));
            BitConverter.GetBytes(rate).CopyTo(wav, 24); BitConverter.GetBytes(rate * 2).CopyTo(wav, 28);
            return wav;
        }
    }
}
