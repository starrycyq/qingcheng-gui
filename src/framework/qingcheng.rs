/**
 * 清诚 AI 设计系统
 * Qing Cheng AI Design System
 *
 * 品牌 DNA:
 * 🔥 火焰 = 热情 · 真诚 · 精神 · 自由
 * 🌿 生长 = 活力 · 向上 · 力量 · 正直
 *
 * 口号: 把创造力还给所有人
 */
use super::{Border, Easing, Rgba, Shadow};

/// 主题模式
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    /// 获取当前主题的角色化色板模块路径
    /// 返回 (背景主色, 卡片背景, 主文字, 次文字, 默认边框)
    pub fn palette(
        self,
    ) -> (
        &'static str,
        &'static str,
        &'static str,
        &'static str,
        &'static str,
    ) {
        match self {
            Theme::Light => (
                "BG_PRIMARY",
                "BG_SECONDARY",
                "TEXT_PRIMARY",
                "TEXT_SECONDARY",
                "BORDER_DEFAULT",
            ),
            Theme::Dark => (
                "BG_PRIMARY",
                "BG_SECONDARY",
                "TEXT_PRIMARY",
                "TEXT_SECONDARY",
                "BORDER_DEFAULT",
            ),
        }
    }
}

// ========== 主题感知颜色 helper ==========
// 组件渲染时调用这些函数，根据 theme 返回亮/暗色板颜色

/// 页面背景色
pub fn bg_primary(theme: Theme) -> Rgba {
    match theme {
        Theme::Light => light::BG_PRIMARY,
        Theme::Dark => dark::BG_PRIMARY,
    }
}

/// 卡片/面板背景色
pub fn bg_secondary(theme: Theme) -> Rgba {
    match theme {
        Theme::Light => light::BG_SECONDARY,
        Theme::Dark => dark::BG_SECONDARY,
    }
}

/// 主文字色
pub fn text_primary(theme: Theme) -> Rgba {
    match theme {
        Theme::Light => light::TEXT_PRIMARY,
        Theme::Dark => dark::TEXT_PRIMARY,
    }
}

/// 次要文字色
pub fn text_secondary(theme: Theme) -> Rgba {
    match theme {
        Theme::Light => light::TEXT_SECONDARY,
        Theme::Dark => dark::TEXT_SECONDARY,
    }
}

/// 默认边框色
pub fn border_default(theme: Theme) -> Rgba {
    match theme {
        Theme::Light => light::BORDER_DEFAULT,
        Theme::Dark => dark::BORDER_DEFAULT,
    }
}

/// 解析后的颜色（use_theme_colors=true 时用）
pub struct ResolvedColors {
    pub background: Rgba,
    pub foreground: Rgba,
    pub border: Border,
}

/// 如果 style.use_theme_colors 为 true，从主题解析颜色；否则原样返回。
/// 组件 render 时调用：切换主题后无需逐个 update_style。
pub fn resolve_colors(style: &crate::framework::Style, theme: Theme) -> ResolvedColors {
    if style.use_theme_colors {
        ResolvedColors {
            background: bg_primary(theme),
            foreground: text_primary(theme),
            border: Border::new(1.0, border_default(theme)),
        }
    } else {
        ResolvedColors {
            background: style.background,
            foreground: style.foreground,
            border: style.border,
        }
    }
}

/// 悬停背景色
pub fn state_hover(theme: Theme) -> Rgba {
    match theme {
        Theme::Light => light::STATE_HOVER,
        Theme::Dark => dark::STATE_HOVER,
    }
}

/// 选中背景色
pub fn state_selected(theme: Theme) -> Rgba {
    match theme {
        Theme::Light => light::STATE_SELECTED,
        Theme::Dark => dark::STATE_SELECTED,
    }
}
#[allow(dead_code)]
pub mod flame {
    use super::Rgba;

    #[allow(dead_code)]
    pub const C50: Rgba = Rgba::new(1.0, 0.961, 0.949, 1.0); // #FFF5F2
    #[allow(dead_code)]
    pub const C100: Rgba = Rgba::new(1.0, 0.910, 0.878, 1.0); // #FFE8E0
    #[allow(dead_code)]
    pub const C200: Rgba = Rgba::new(1.0, 0.816, 0.753, 1.0); // #FFD0C0
    #[allow(dead_code)]
    pub const C300: Rgba = Rgba::new(1.0, 0.663, 0.533, 1.0); // #FFA988
    #[allow(dead_code)]
    pub const C400: Rgba = Rgba::new(1.0, 0.478, 0.345, 1.0); // #FF7A58
    #[allow(dead_code)]
    pub const C500: Rgba = Rgba::new(0.941, 0.353, 0.157, 1.0); // #F05A28 主色
    #[allow(dead_code)]
    pub const C600: Rgba = Rgba::new(0.878, 0.267, 0.082, 1.0); // #E04415
    #[allow(dead_code)]
    pub const C700: Rgba = Rgba::new(0.753, 0.208, 0.059, 1.0); // #C0350F
    #[allow(dead_code)]
    pub const C800: Rgba = Rgba::new(0.604, 0.176, 0.059, 1.0); // #9A2D0F
    #[allow(dead_code)]
    pub const C900: Rgba = Rgba::new(0.478, 0.149, 0.059, 1.0); // #7A260F
    #[allow(dead_code)]
    pub const C950: Rgba = Rgba::new(0.353, 0.114, 0.039, 1.0); // #5A1D0A
}

// ========== 生长色系 ==========
#[allow(dead_code)]
pub mod growth {
    use super::Rgba;

    #[allow(dead_code)]
    pub const C50: Rgba = Rgba::new(0.957, 0.976, 0.957, 1.0); // #F4F9F4
    #[allow(dead_code)]
    pub const C100: Rgba = Rgba::new(0.898, 0.941, 0.898, 1.0); // #E5F0E5
    #[allow(dead_code)]
    pub const C200: Rgba = Rgba::new(0.800, 0.878, 0.804, 1.0); // #CCE0CD
    #[allow(dead_code)]
    pub const C300: Rgba = Rgba::new(0.639, 0.769, 0.647, 1.0); // #A3C4A5
    #[allow(dead_code)]
    pub const C400: Rgba = Rgba::new(0.486, 0.702, 0.259, 1.0); // #7CB342
    #[allow(dead_code)]
    pub const C500: Rgba = Rgba::new(0.365, 0.580, 0.212, 1.0); // #5D9436
    #[allow(dead_code)]
    pub const C600: Rgba = Rgba::new(0.271, 0.478, 0.180, 1.0); // #457A2E
    #[allow(dead_code)]
    pub const C700: Rgba = Rgba::new(0.176, 0.373, 0.298, 1.0); // #2D5F4C 主色
    #[allow(dead_code)]
    pub const C800: Rgba = Rgba::new(0.137, 0.294, 0.239, 1.0); // #234B3D
    #[allow(dead_code)]
    pub const C900: Rgba = Rgba::new(0.114, 0.239, 0.196, 1.0); // #1D3D32
    #[allow(dead_code)]
    pub const C950: Rgba = Rgba::new(0.059, 0.161, 0.118, 1.0); // #0F291E
}

// ========== 中性色 ==========
#[allow(dead_code)]
pub mod neutral {
    use super::Rgba;

    #[allow(dead_code)]
    pub const C0: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0); // #FFFFFF
    #[allow(dead_code)]
    pub const C50: Rgba = Rgba::new(0.980, 0.980, 0.980, 1.0); // #FAFAFA
    #[allow(dead_code)]
    pub const C100: Rgba = Rgba::new(0.961, 0.961, 0.961, 1.0); // #F5F5F5
    #[allow(dead_code)]
    pub const C200: Rgba = Rgba::new(0.898, 0.898, 0.898, 1.0); // #E5E5E5
    #[allow(dead_code)]
    pub const C300: Rgba = Rgba::new(0.831, 0.831, 0.831, 1.0); // #D4D4D4
    #[allow(dead_code)]
    pub const C400: Rgba = Rgba::new(0.639, 0.639, 0.639, 1.0); // #A3A3A3
    #[allow(dead_code)]
    pub const C500: Rgba = Rgba::new(0.451, 0.451, 0.451, 1.0); // #737373
    #[allow(dead_code)]
    pub const C600: Rgba = Rgba::new(0.322, 0.322, 0.322, 1.0); // #525252
    #[allow(dead_code)]
    pub const C700: Rgba = Rgba::new(0.251, 0.251, 0.251, 1.0); // #404040
    #[allow(dead_code)]
    pub const C800: Rgba = Rgba::new(0.149, 0.149, 0.149, 1.0); // #262626
    #[allow(dead_code)]
    pub const C900: Rgba = Rgba::new(0.090, 0.090, 0.090, 1.0); // #171717
    pub const C950: Rgba = Rgba::new(0.039, 0.039, 0.039, 1.0); // #0A0A0A
}

// ========== 功能色 ==========
#[allow(dead_code)]
pub mod semantic {
    use super::Rgba;

    #[allow(dead_code)]
    pub const SUCCESS: Rgba = Rgba::new(0.133, 0.773, 0.369, 1.0); // #22C55E
    #[allow(dead_code)]
    pub const WARNING: Rgba = Rgba::new(0.961, 0.620, 0.043, 1.0); // #F59E0B
    #[allow(dead_code)]
    pub const ERROR: Rgba = Rgba::new(0.937, 0.267, 0.267, 1.0); // #EF4444
    #[allow(dead_code)]
    pub const INFO: Rgba = Rgba::new(0.231, 0.510, 0.965, 1.0); // #3B82F6
}

// ========== 亮色模式语义化颜色 ==========
//
// 给 agent 用的「角色化配色方案」：不挑零散灰阶，直接按角色取色，
// 背景/卡片/主文字/次要文字/边框 五个角色一一对应，照抄就能搭出层次。
// 配色经调校：暖灰背景（非纯白，避免刺眼）+ 深炭文字（非纯黑，柔和）+ flame 主色强调。
#[allow(dead_code)]
pub mod light {
    use super::Rgba;

    // 背景
    pub const BG_PRIMARY: Rgba = Rgba::new(0.980, 0.976, 0.972, 1.0); // #FAF9F8 暖白页面背景
    pub const BG_SECONDARY: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0); // #FFFFFF 卡片/面板背景
    pub const BG_TERTIARY: Rgba = Rgba::new(0.953, 0.949, 0.945, 1.0); // #F3F2F1 次级面板/悬停底
    pub const BG_ELEVATED: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0); // #FFFFFF 浮层（弹窗/下拉）

    // 文字
    pub const TEXT_PRIMARY: Rgba = Rgba::new(0.137, 0.137, 0.137, 1.0); // #232323 主文字（深炭，非纯黑）
    pub const TEXT_SECONDARY: Rgba = Rgba::new(0.345, 0.345, 0.345, 1.0); // #585858 次要文字（副标题/描述）
    pub const TEXT_TERTIARY: Rgba = Rgba::new(0.545, 0.545, 0.545, 1.0); // #8B8B8B 辅助文字（时间戳/占位）
    pub const TEXT_DISABLED: Rgba = Rgba::new(0.686, 0.686, 0.686, 1.0); // #AFAFAF 禁用文字
    pub const TEXT_INVERSE: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0); // #FFFFFF 深色背景上的反白文字

    // 边框
    pub const BORDER_DEFAULT: Rgba = Rgba::new(0.902, 0.898, 0.894, 1.0); // #E6E5E4 默认边框
    pub const BORDER_HOVER: Rgba = Rgba::new(0.784, 0.780, 0.776, 1.0); // #C8C7C6 悬停边框
    pub const BORDER_FOCUS: Rgba = Rgba::new(0.941, 0.353, 0.157, 1.0); // flame C500 聚焦边框

    // 状态背景
    pub const STATE_HOVER: Rgba = Rgba::new(0.953, 0.949, 0.945, 1.0); // #F3F2F1
    pub const STATE_PRESSED: Rgba = Rgba::new(0.902, 0.898, 0.894, 1.0); // #E6E5E4
    pub const STATE_SELECTED: Rgba = Rgba::new(1.0, 0.961, 0.949, 1.0); // flame C50 选中态
}

// ========== 暗色模式语义化颜色 ==========
#[allow(dead_code)]
pub mod dark {
    use super::Rgba;

    // 背景
    pub const BG_PRIMARY: Rgba = Rgba::new(0.090, 0.090, 0.090, 1.0); // #171717
    pub const BG_SECONDARY: Rgba = Rgba::new(0.149, 0.149, 0.149, 1.0); // #262626
    pub const BG_TERTIARY: Rgba = Rgba::new(0.251, 0.251, 0.251, 1.0); // #404040
    pub const BG_ELEVATED: Rgba = Rgba::new(0.149, 0.149, 0.149, 1.0); // elevated surface

    // 文字
    pub const TEXT_PRIMARY: Rgba = Rgba::new(0.961, 0.961, 0.961, 1.0); // #F5F5F5
    pub const TEXT_SECONDARY: Rgba = Rgba::new(0.831, 0.831, 0.831, 1.0); // #D4D4D4
    pub const TEXT_TERTIARY: Rgba = Rgba::new(0.639, 0.639, 0.639, 1.0); // #A3A3A3
    pub const TEXT_DISABLED: Rgba = Rgba::new(0.451, 0.451, 0.451, 1.0); // #737373
    pub const TEXT_INVERSE: Rgba = Rgba::new(0.090, 0.090, 0.090, 1.0); // #171717

    // 边框
    pub const BORDER_DEFAULT: Rgba = Rgba::new(0.322, 0.322, 0.322, 1.0); // #525252
    pub const BORDER_HOVER: Rgba = Rgba::new(0.451, 0.451, 0.451, 1.0); // #737373
    pub const BORDER_FOCUS: Rgba = Rgba::new(1.0, 0.478, 0.345, 1.0); // flame C400

    // 状态背景
    pub const STATE_HOVER: Rgba = Rgba::new(0.251, 0.251, 0.251, 1.0); // #404040
    pub const STATE_PRESSED: Rgba = Rgba::new(0.322, 0.322, 0.322, 1.0); // #525252
    pub const STATE_SELECTED: Rgba = Rgba::new(0.353, 0.114, 0.039, 1.0); // flame C950
}

// ========== 渐变颜色序列 (用于文字渐变) ==========
#[allow(dead_code)]
pub static GRADIENT_FLAME_COLORS: &[[f32; 4]] = &[
    [1.0, 0.478, 0.345, 1.0],
    [0.941, 0.353, 0.157, 1.0],
    [0.878, 0.267, 0.082, 1.0],
];

#[allow(dead_code)]
pub static GRADIENT_GROWTH_COLORS: &[[f32; 4]] = &[
    [0.486, 0.702, 0.259, 1.0],
    [0.365, 0.580, 0.212, 1.0],
    [0.176, 0.373, 0.298, 1.0],
];

#[allow(dead_code)]
pub static GRADIENT_BRAND_COLORS: &[[f32; 4]] =
    &[[0.941, 0.353, 0.157, 1.0], [0.176, 0.373, 0.298, 1.0]];

// ========== 阴影 ==========
#[allow(dead_code)]
pub fn shadow_soft() -> Shadow {
    Shadow::new(0.0, 2.0, 8.0, growth::C700.with_alpha(0.08))
}

#[allow(dead_code)]
pub fn shadow_float() -> Shadow {
    Shadow::new(0.0, 8.0, 32.0, flame::C500.with_alpha(0.15))
}

#[allow(dead_code)]
pub fn shadow_solid() -> Shadow {
    Shadow::new(0.0, 4.0, 16.0, growth::C700.with_alpha(0.2))
}

#[allow(dead_code)]
pub fn shadow_glow() -> Shadow {
    Shadow::new(0.0, 0.0, 24.0, flame::C500.with_alpha(0.3))
}

#[allow(dead_code)]
pub fn shadow_flame_hover() -> Shadow {
    Shadow::new(0.0, 4.0, 16.0, flame::C500.with_alpha(0.25))
}

#[allow(dead_code)]
pub fn shadow_growth_hover() -> Shadow {
    Shadow::new(0.0, 4.0, 16.0, growth::C700.with_alpha(0.25))
}

// ========== 圆角 ==========
#[allow(dead_code)]
pub const RADIUS_SM: f32 = 6.0;
#[allow(dead_code)]
pub const RADIUS_MD: f32 = 12.0;
#[allow(dead_code)]
pub const RADIUS_LG: f32 = 20.0;
#[allow(dead_code)]
pub const RADIUS_XL: f32 = 28.0;
#[allow(dead_code)]
pub const RADIUS_2XL: f32 = 36.0;
#[allow(dead_code)]
pub const RADIUS_FULL: f32 = 9999.0;

// ========== 间距 ==========
#[allow(dead_code)]
pub const SPACING_XS: f32 = 4.0;
#[allow(dead_code)]
pub const SPACING_SM: f32 = 8.0;
#[allow(dead_code)]
pub const SPACING_MD: f32 = 16.0;
#[allow(dead_code)]
pub const SPACING_LG: f32 = 24.0;
#[allow(dead_code)]
pub const SPACING_XL: f32 = 32.0;
#[allow(dead_code)]
pub const SPACING_2XL: f32 = 48.0;
#[allow(dead_code)]
pub const SPACING_3XL: f32 = 64.0;

// ========== 动效 ==========
#[allow(dead_code)]
pub const MOTION_FAST: f32 = 0.15; // 150ms
#[allow(dead_code)]
pub const MOTION_NORMAL: f32 = 0.3; // 300ms
#[allow(dead_code)]
pub const MOTION_SLOW: f32 = 0.5; // 500ms

/// 生长缓动 - 弹性效果
#[allow(dead_code)]
pub const EASE_GROW: Easing = Easing::CubicBezier(0.34, 1.56, 0.64, 1.0);

/// 默认缓动
#[allow(dead_code)]
pub const EASE_DEFAULT: Easing = Easing::CubicBezier(0.4, 0.0, 0.2, 1.0);

// ========== 字体 ==========
#[allow(dead_code)]
pub static FONT_FAMILY_ZH: &[&str] = &[
    "-apple-system",
    "BlinkMacSystemFont",
    "Segoe UI",
    "PingFang SC",
    "Hiragino Sans GB",
    "Microsoft YaHei",
    "Helvetica Neue",
    "Helvetica",
    "Arial",
    "sans-serif",
];

// ========== 字号 ==========
#[allow(dead_code)]
pub const FONT_SIZE_XS: f32 = 12.0;
#[allow(dead_code)]
pub const FONT_SIZE_SM: f32 = 14.0;
#[allow(dead_code)]
pub const FONT_SIZE_MD: f32 = 16.0;
#[allow(dead_code)]
pub const FONT_SIZE_LG: f32 = 18.0;
#[allow(dead_code)]
pub const FONT_SIZE_XL: f32 = 20.0;
#[allow(dead_code)]
pub const FONT_SIZE_2XL: f32 = 24.0;
#[allow(dead_code)]
pub const FONT_SIZE_3XL: f32 = 30.0;
#[allow(dead_code)]
pub const FONT_SIZE_4XL: f32 = 36.0;
#[allow(dead_code)]
pub const FONT_SIZE_5XL: f32 = 48.0;

// ========== 字重 ==========
#[allow(dead_code)]
pub const FONT_WEIGHT_NORMAL: f32 = 400.0;
#[allow(dead_code)]
pub const FONT_WEIGHT_MEDIUM: f32 = 500.0;
#[allow(dead_code)]
pub const FONT_WEIGHT_SEMIBOLD: f32 = 600.0;
#[allow(dead_code)]
pub const FONT_WEIGHT_BOLD: f32 = 700.0;
