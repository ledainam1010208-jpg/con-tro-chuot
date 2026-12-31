namespace MeoConTro
{
    /// <summary>Mọi thông số cảm giác nằm ở đây. Độ dài tính theo H (chiều cao mèo đứng), thời gian tính bằng giây.</summary>
    static class Config
    {
        public const double HeightDip = 52;         // H ở cỡ 100%, DPI 96
        public const double DotDiameter = 0.10;     // đường kính chấm / H
        public const double WindowSize = 2.7;       // cạnh cửa sổ vẽ / H

        // Vị trí tâm mèo so với chấm, mỗi 22,5°, bắt đầu từ hướng sang phải, theo chiều kim đồng hồ trên màn hình.
        // Đã đo bằng --selftest để thân mèo không che chấm ở bất kỳ hướng nào.
        public static readonly double[] OffsetX = { -0.55, -0.46, -0.36, -0.21, 0.00, 0.21, 0.36, 0.46, 0.55, 0.53, 0.47, 0.27, 0.00, -0.27, -0.47, -0.53 };
        public static readonly double[] OffsetY = { -0.40, -0.46, -0.52, -0.66, -0.66, -0.66, -0.52, -0.46, -0.40, 0.00, 0.42, 0.66, 0.74, 0.66, 0.42, 0.00 };
        public const double RunGap = 0.08;          // chạy thì chân vươn dài, lùi thêm theo tỉ lệ này

        public const double TurnTau = 0.045;        // thân xoay theo hướng chuột
        public const double HeadTau = 0.028;        // đầu quay trước thân
        public const double Depth = 1.7;            // >1: hướng chéo thấy mặt (hoặc lưng) rõ hơn, như nhìn mặt đất chếch xuống
        public const double VelocityTau = 0.050;    // lọc vận tốc chuột
        public const double DeadZoneDip = 2;        // rung nhỏ hơn mức này không đổi hướng
        public const double StopDelay = 0.09;       // không có dịch chuyển bao lâu thì coi là dừng
        public const double WalkSpeed = 2.0;        // H/giây, bắt đầu ra dáng đi
        public const double RunSpeed = 13.0;        // H/giây, chạy hết cỡ
        public const double FleeRollSpeed = 9.0;    // di chuột nhanh hơn mức này thì bỏ lăn để chạy
        public const double LagTime = 0.010;        // quán tính thân: quãng trễ = vận tốc * LagTime
        public const double LagMax = 0.07;

        public const double SitDelay = 0.5, SitTime = 0.30, StandTime = 0.10;
        public const double SitTurnToViewer = 0.75; // rad, thân xoay nhẹ về phía người xem khi ngồi

        public const double LiftEnd = 0.065, ReachEnd = 0.115, HoldEnd = 0.150, SwipeEnd = 0.240;
        public const double RepeatSlow = 0.255, RepeatFast = 0.155;
        public const int RepeatRamp = 6;            // số nhịp để đi từ chậm tới nhanh

        public const double RollTurn = 0.90;        // một vòng lăn
        public const double RollLinger = 0.16;      // ngừng cuộn bao lâu thì bắt đầu mở người
        public const double CurlTime = 0.12;
        public const double BallGap = 0.17;         // khi cuộn tròn, mèo lùi xa chấm thêm
        public const int WheelDownRoll = +1;        // cuộn xuống: +1 lộn tới, -1 lộn lùi

        public const double FadeTime = 0.10;

        public const double PrintHold = 0.35, PrintLife = 1.10;    // dấu chân giữ rõ rồi mờ hẳn
        public const double PrintGap = 0.15;        // hai dấu gần nhau hơn mức này thì bỏ bớt

        public const double MorphStart = 0.12, MorphEnd = 0.58;    // lông con cũ quét sang con mới trong lúc xoay
        public const double SparkStart = 0.30, SparkEnd = 0.95;
        public const double PlayDelay = 5.0;        // ngồi yên bao lâu thì tự chơi
        public const double PlayRestMin = 7, PlayRestMax = 14;     // nghỉ giữa hai lần chơi
        public const int PlayTimes = 5;             // chơi chừng này lần mà vẫn vắng người thì chơi thưa hẳn, đỡ tốn pin
        public const double PlayRestLong = 50;

        public const double MorphSpin = 1.35;       // xoay nhanh hơn khi lăn thường
    }
}
