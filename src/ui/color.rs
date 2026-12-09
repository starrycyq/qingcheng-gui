//! 旧版颜色系统 — 已废弃
//!
//! 本模块保留用于向后兼容。所有颜色值已同步至
//! [`crate::framework::qingcheng`] 设计系统 token。
//!
//! 新代码请直接使用 `crate::framework::qingcheng` 模块。

pub type Color = [f32; 4];

#[allow(dead_code)]
pub const WHITE: Color = [1.0, 1.0, 1.0, 1.0];
#[allow(dead_code)]
pub const BLACK: Color = [0.039, 0.039, 0.039, 1.0]; // neutral C950 #0A0A0A
#[allow(dead_code)]
pub const RED: Color = [0.937, 0.267, 0.267, 1.0]; // semantic ERROR #EF4444
#[allow(dead_code)]
pub const GREEN: Color = [0.133, 0.773, 0.369, 1.0]; // semantic SUCCESS #22C55E
#[allow(dead_code)]
pub const BLUE: Color = [0.231, 0.510, 0.965, 1.0]; // semantic INFO #3B82F6
#[allow(dead_code)]
pub const YELLOW: Color = [0.961, 0.620, 0.043, 1.0]; // semantic WARNING #F59E0B
#[allow(dead_code)]
pub const GRAY: Color = [0.451, 0.451, 0.451, 1.0]; // neutral C500 #737373
#[allow(dead_code)]
pub const DARK_GRAY: Color = [0.149, 0.149, 0.149, 1.0]; // neutral C800 #262626
#[allow(dead_code)]
pub const LIGHT_GRAY: Color = [0.831, 0.831, 0.831, 1.0]; // neutral C300 #D4D4D4

#[allow(dead_code)]
pub const BG_DARK: Color = [0.039, 0.039, 0.039, 1.0]; // dark BG_PRIMARY #0A0A0A
#[allow(dead_code)]
pub const BG_PANEL: Color = [0.090, 0.090, 0.090, 1.0]; // dark BG_SECONDARY #171717
#[allow(dead_code)]
pub const BG_HOVER: Color = [0.149, 0.149, 0.149, 1.0]; // neutral C800 #262626
#[allow(dead_code)]
pub const BG_ACTIVE: Color = [0.251, 0.251, 0.251, 1.0]; // neutral C600 #404040

#[allow(dead_code)]
pub fn hex(color: &str) -> Color {
    let hex = color.trim_start_matches('#');
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f32 / 255.0;
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f32 / 255.0;
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f32 / 255.0;
    [r, g, b, 1.0]
}
