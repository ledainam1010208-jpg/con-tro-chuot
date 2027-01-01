//! Mọi thông số cảm giác, chép từ Config.cs của bản Windows. Độ dài tính theo H (chiều cao mèo đứng), thời gian tính bằng giây.

pub const HEIGHT_DIP: f64 = 52.0; // H ở cỡ 100%
pub const DOT_DIAMETER: f64 = 0.10; // đường kính chấm / H
pub const WINDOW_SIZE: f64 = 2.7; // cạnh hình vẽ / H

/// Vị trí tâm mèo so với chấm, mỗi 22,5°, bắt đầu từ hướng sang phải, theo chiều kim đồng hồ trên màn hình.
pub const OFFSET_X: [f64; 16] = [-0.55, -0.46, -0.36, -0.21, 0.00, 0.21, 0.36, 0.46, 0.55, 0.53, 0.47, 0.27, 0.00, -0.27, -0.47, -0.53];
pub const OFFSET_Y: [f64; 16] = [-0.40, -0.46, -0.52, -0.66, -0.66, -0.66, -0.52, -0.46, -0.40, 0.00, 0.42, 0.66, 0.74, 0.66, 0.42, 0.00];
pub const RUN_GAP: f64 = 0.08; // chạy thì chân vươn dài, lùi thêm theo tỉ lệ này

pub const TURN_TAU: f64 = 0.045; // thân xoay theo hướng chuột
pub const HEAD_TAU: f64 = 0.028; // đầu quay trước thân
pub const DEPTH: f64 = 1.7; // >1: hướng chéo thấy mặt (hoặc lưng) rõ hơn, như nhìn mặt đất chếch xuống
pub const VELOCITY_TAU: f64 = 0.050; // lọc vận tốc chuột
pub const DEAD_ZONE_DIP: f64 = 2.0; // rung nhỏ hơn mức này không đổi hướng
pub const STOP_DELAY: f64 = 0.09; // không có dịch chuyển bao lâu thì coi là dừng
pub const WALK_SPEED: f64 = 2.0; // H/giây, bắt đầu ra dáng đi
pub const RUN_SPEED: f64 = 13.0; // H/giây, chạy hết cỡ
pub const FLEE_ROLL_SPEED: f64 = 9.0; // di chuột nhanh hơn mức này thì bỏ lăn để chạy
pub const LAG_TIME: f64 = 0.010; // quán tính thân: quãng trễ = vận tốc * LAG_TIME
pub const LAG_MAX: f64 = 0.07;

pub const SIT_DELAY: f64 = 0.5;
pub const SIT_TIME: f64 = 0.30;
pub const STAND_TIME: f64 = 0.10;
pub const SIT_TURN_TO_VIEWER: f64 = 0.75; // rad, thân xoay nhẹ về phía người xem khi ngồi

pub const LIFT_END: f64 = 0.065;
pub const REACH_END: f64 = 0.115;
pub const HOLD_END: f64 = 0.150;
pub const SWIPE_END: f64 = 0.240;
pub const REPEAT_SLOW: f64 = 0.255;
pub const REPEAT_FAST: f64 = 0.155;
pub const REPEAT_RAMP: f64 = 6.0; // số nhịp để đi từ chậm tới nhanh

pub const ROLL_TURN: f64 = 0.90; // một vòng lăn
pub const ROLL_LINGER: f64 = 0.16; // ngừng cuộn bao lâu thì bắt đầu mở người
pub const CURL_TIME: f64 = 0.12;
pub const BALL_GAP: f64 = 0.17; // khi cuộn tròn, mèo lùi xa chấm thêm
pub const WHEEL_DOWN_ROLL: f64 = 1.0; // cuộn xuống: +1 lộn tới, -1 lộn lùi

pub const FADE_TIME: f64 = 0.10;

pub const PRINT_HOLD: f64 = 0.35; // dấu chân giữ rõ rồi mờ hẳn
pub const PRINT_LIFE: f64 = 1.10;
pub const PRINT_GAP: f64 = 0.15; // hai dấu gần nhau hơn mức này thì bỏ bớt

pub const MORPH_START: f64 = 0.12; // lông con cũ quét sang con mới trong lúc xoay
pub const MORPH_END: f64 = 0.58;
pub const SPARK_START: f64 = 0.30;
pub const SPARK_END: f64 = 0.95;
pub const MORPH_SPIN: f64 = 1.35; // xoay nhanh hơn khi lăn thường

pub const PLAY_DELAY: f64 = 5.0; // ngồi yên bao lâu thì tự chơi
pub const PLAY_REST_MIN: f64 = 7.0; // nghỉ giữa hai lần chơi
pub const PLAY_REST_MAX: f64 = 14.0;
pub const PLAY_TIMES: i32 = 5; // chơi chừng này lần mà vẫn vắng người thì chơi thưa hẳn, đỡ tốn pin
pub const PLAY_REST_LONG: f64 = 50.0;
