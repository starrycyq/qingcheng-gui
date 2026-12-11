use super::Easing;
use crate::text::{FontStyle, TextStyle as RenderTextStyle};

pub type Color = [f32; 4];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Rgba {
    pub const WHITE: Self = Self::new(1.0, 1.0, 1.0, 1.0);
    #[allow(dead_code)]
    pub const BLACK: Self = Self::new(0.0, 0.0, 0.0, 1.0);
    pub const TRANSPARENT: Self = Self::new(0.0, 0.0, 0.0, 0.0);

    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    #[allow(dead_code)]
    pub fn from_hex(hex: &str) -> Self {
        let hex = hex.trim_start_matches('#');
        // 长度不足时返回透明色，避免切片 panic
        if hex.len() < 6 {
            return Self::new(0.0, 0.0, 0.0, 0.0);
        }
        let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f32 / 255.0;
        let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f32 / 255.0;
        let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f32 / 255.0;
        let a = if hex.len() >= 8 {
            u8::from_str_radix(&hex[6..8], 16).unwrap_or(255) as f32 / 255.0
        } else {
            1.0
        };
        Self { r, g, b, a }
    }

    pub fn to_array(&self) -> Color {
        [self.r, self.g, self.b, self.a]
    }

    pub fn with_alpha(&self, a: f32) -> Self {
        Self { a, ..*self }
    }

    pub fn darken(&self, amount: f32) -> Self {
        Self {
            r: (self.r * (1.0 - amount)).max(0.0),
            g: (self.g * (1.0 - amount)).max(0.0),
            b: (self.b * (1.0 - amount)).max(0.0),
            a: self.a,
        }
    }

    pub fn lighten(&self, amount: f32) -> Self {
        Self {
            r: (self.r + (1.0 - self.r) * amount).min(1.0),
            g: (self.g + (1.0 - self.g) * amount).min(1.0),
            b: (self.b + (1.0 - self.b) * amount).min(1.0),
            a: self.a,
        }
    }
}

impl Default for Rgba {
    fn default() -> Self {
        Self::new(1.0, 1.0, 1.0, 1.0)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Shadow {
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur: f32,
    pub color: Rgba,
}

impl Shadow {
    pub const fn new(offset_x: f32, offset_y: f32, blur: f32, color: Rgba) -> Self {
        Self {
            offset_x,
            offset_y,
            blur,
            color,
        }
    }

    pub fn none() -> Self {
        Self {
            offset_x: 0.0,
            offset_y: 0.0,
            blur: 0.0,
            color: Rgba::new(0.0, 0.0, 0.0, 0.0),
        }
    }
}

impl Default for Shadow {
    fn default() -> Self {
        Self::none()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Border {
    pub width: f32,
    pub color: Rgba,
}

impl Border {
    pub const fn new(width: f32, color: Rgba) -> Self {
        Self { width, color }
    }

    pub fn none() -> Self {
        Self {
            width: 0.0,
            color: Rgba::new(0.0, 0.0, 0.0, 0.0),
        }
    }
}

impl Default for Border {
    fn default() -> Self {
        Self::none()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Padding {
    pub left: f32,
    pub right: f32,
    pub top: f32,
    pub bottom: f32,
}

impl Padding {
    pub const fn new(left: f32, right: f32, top: f32, bottom: f32) -> Self {
        Self {
            left,
            right,
            top,
            bottom,
        }
    }

    pub const fn all(value: f32) -> Self {
        Self {
            left: value,
            right: value,
            top: value,
            bottom: value,
        }
    }

    pub const fn symmetric(horizontal: f32, vertical: f32) -> Self {
        Self {
            left: horizontal,
            right: horizontal,
            top: vertical,
            bottom: vertical,
        }
    }
}

impl Default for Padding {
    fn default() -> Self {
        Self::all(0.0)
    }
}

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct Margin {
    #[allow(dead_code)]
    pub left: f32,
    #[allow(dead_code)]
    pub right: f32,
    #[allow(dead_code)]
    pub top: f32,
    #[allow(dead_code)]
    pub bottom: f32,
}

impl Margin {
    #[allow(dead_code)]
    pub const fn new(left: f32, right: f32, top: f32, bottom: f32) -> Self {
        Self {
            left,
            right,
            top,
            bottom,
        }
    }

    pub const fn all(value: f32) -> Self {
        Self {
            left: value,
            right: value,
            top: value,
            bottom: value,
        }
    }

    #[allow(dead_code)]
    pub const fn symmetric(horizontal: f32, vertical: f32) -> Self {
        Self {
            left: horizontal,
            right: horizontal,
            top: vertical,
            bottom: vertical,
        }
    }
}

impl Default for Margin {
    fn default() -> Self {
        Self::all(0.0)
    }
}

#[derive(Clone, Debug)]
pub struct TextStyle {
    pub size: f32,
    pub color: Rgba,
    pub font_family: String,
    pub font_style: FontStyle,
    #[allow(dead_code)]
    pub line_height: f32,
    pub letter_spacing: f32,
    pub align: TextAlign,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum TextAlign {
    Left,
    #[allow(dead_code)]
    Center,
    #[allow(dead_code)]
    Right,
}

impl Default for TextStyle {
    fn default() -> Self {
        use crate::framework::qingcheng;
        Self {
            size: 14.0,
            color: qingcheng::dark::TEXT_PRIMARY,
            font_family: "default".to_string(),
            font_style: FontStyle::Regular,
            line_height: 1.5,
            letter_spacing: 0.0,
            align: TextAlign::Left,
        }
    }
}

impl TextStyle {
    #[allow(dead_code)]
    pub fn to_render_style(&self) -> RenderTextStyle {
        RenderTextStyle {
            size: self.size,
            color: self.color.to_array(),
            font_style: self.font_style,
            ..Default::default()
        }
    }
}

#[derive(Clone, Debug)]
pub struct Style {
    pub background: Rgba,
    pub hover_background: Option<Rgba>,
    pub active_background: Option<Rgba>,
    #[allow(dead_code)]
    pub disabled_background: Option<Rgba>,
    pub foreground: Rgba,
    pub border: Border,
    pub hover_border: Option<Border>,
    pub shadow: Shadow,
    pub hover_shadow: Option<Shadow>,
    #[allow(dead_code)]
    pub focus_border: Option<Border>,
    #[allow(dead_code)]
    pub focus_background: Option<Rgba>,
    #[allow(dead_code)]
    pub focus_ring: Option<Rgba>,
    pub corner_radius: f32,
    pub padding: Padding,
    #[allow(dead_code)]
    pub margin: Margin,
    pub text_style: TextStyle,
    pub opacity: f32,
    #[allow(dead_code)]
    pub transition_duration: f32,
    #[allow(dead_code)]
    pub transition_easing: Easing,
    /// 为 true 时，render 自动从主题解析颜色（切换主题后无需逐个 update_style）
    pub use_theme_colors: bool,
}

impl Default for Style {
    fn default() -> Self {
        use crate::framework::qingcheng;
        Self {
            background: Rgba::TRANSPARENT, // 透明：容器默认不画背景，显示父容器背景
            hover_background: None,
            active_background: None,
            disabled_background: None,
            foreground: qingcheng::light::TEXT_PRIMARY, // #232323 深炭：亮色主题默认文字色
            border: Border::none(),
            hover_border: None,
            shadow: Shadow::none(),
            hover_shadow: None,
            focus_border: None,
            focus_background: None,
            focus_ring: None,
            corner_radius: qingcheng::RADIUS_SM, // 6px
            padding: Padding::symmetric(12.0, 8.0),
            margin: Margin::all(0.0),
            text_style: TextStyle::default(),
            opacity: 1.0,
            transition_duration: 0.2,
            transition_easing: Easing::EaseOutQuad,
            use_theme_colors: false,
        }
    }
}

impl Style {
    pub fn background(mut self, color: Rgba) -> Self {
        self.background = color;
        self
    }

    /// 标记此样式为「主题自动」：render 时从当前主题解析颜色，
    /// 切换主题后无需逐个 update_style。
    pub fn auto_theme(mut self) -> Self {
        self.use_theme_colors = true;
        self
    }

    pub fn hover_background(mut self, color: Rgba) -> Self {
        self.hover_background = Some(color);
        self
    }

    pub fn active_background(mut self, color: Rgba) -> Self {
        self.active_background = Some(color);
        self
    }

    pub fn foreground(mut self, color: Rgba) -> Self {
        self.foreground = color;
        self
    }

    pub fn border(mut self, border: Border) -> Self {
        self.border = border;
        self
    }

    pub fn shadow(mut self, shadow: Shadow) -> Self {
        self.shadow = shadow;
        self
    }

    pub fn corner_radius(mut self, radius: f32) -> Self {
        self.corner_radius = radius;
        self
    }

    pub fn padding(mut self, padding: Padding) -> Self {
        self.padding = padding;
        self
    }

    #[allow(dead_code)]
    pub fn margin(mut self, margin: Margin) -> Self {
        self.margin = margin;
        self
    }

    #[allow(dead_code)]
    pub fn text_style(mut self, style: TextStyle) -> Self {
        self.text_style = style;
        self
    }

    #[allow(dead_code)]
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = opacity;
        self
    }

    #[allow(dead_code)]
    pub fn disabled_background(mut self, color: Rgba) -> Self {
        self.disabled_background = Some(color);
        self
    }

    #[allow(dead_code)]
    pub fn hover_border(mut self, border: Border) -> Self {
        self.hover_border = Some(border);
        self
    }

    #[allow(dead_code)]
    pub fn hover_shadow(mut self, shadow: Shadow) -> Self {
        self.hover_shadow = Some(shadow);
        self
    }

    #[allow(dead_code)]
    pub fn focus_border(mut self, border: Border) -> Self {
        self.focus_border = Some(border);
        self
    }

    #[allow(dead_code)]
    pub fn focus_background(mut self, color: Rgba) -> Self {
        self.focus_background = Some(color);
        self
    }

    #[allow(dead_code)]
    pub fn focus_ring(mut self, color: Rgba) -> Self {
        self.focus_ring = Some(color);
        self
    }

    #[allow(dead_code)]
    pub fn transition_duration(mut self, duration: f32) -> Self {
        self.transition_duration = duration;
        self
    }

    #[allow(dead_code)]
    pub fn transition_easing(mut self, easing: Easing) -> Self {
        self.transition_easing = easing;
        self
    }

    /// 获取指定状态下的背景色
    #[allow(dead_code)]
    pub fn background_for_state(
        &self,
        hovered: bool,
        pressed: bool,
        enabled: bool,
        focused: bool,
    ) -> Rgba {
        if !enabled {
            return self.disabled_background.unwrap_or(self.background);
        }
        if focused {
            return self.focus_background.unwrap_or_else(|| {
                if pressed {
                    self.active_background.unwrap_or(self.background)
                } else {
                    self.background
                }
            });
        }
        if pressed {
            return self.active_background.unwrap_or(self.background);
        }
        if hovered {
            return self.hover_background.unwrap_or(self.background);
        }
        self.background
    }

    /// 获取指定状态下的边框
    #[allow(dead_code)]
    pub fn border_for_state(&self, hovered: bool, focused: bool) -> Border {
        if focused {
            return self.focus_border.unwrap_or_else(|| {
                if hovered {
                    self.hover_border.unwrap_or(self.border)
                } else {
                    self.border
                }
            });
        }
        if hovered {
            return self.hover_border.unwrap_or(self.border);
        }
        self.border
    }

    /// 获取指定状态下的阴影
    #[allow(dead_code)]
    pub fn shadow_for_state(&self, hovered: bool) -> Shadow {
        if hovered {
            return self.hover_shadow.unwrap_or(self.shadow);
        }
        self.shadow
    }

    /// 获取指定状态下的焦点环颜色
    #[allow(dead_code)]
    pub fn focus_ring_color(&self) -> Option<Rgba> {
        self.focus_ring
    }
}

pub mod presets {
    use super::*;

    pub fn primary() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::flame::C500)
            .hover_background(qingcheng::flame::C400)
            .active_background(qingcheng::flame::C600)
            .foreground(Rgba::WHITE)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 10.0))
            .shadow(qingcheng::shadow_flame_hover())
    }

    pub fn danger() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::semantic::ERROR)
            .hover_background(qingcheng::semantic::ERROR.lighten(0.1))
            .active_background(qingcheng::semantic::ERROR.darken(0.1))
            .foreground(Rgba::WHITE)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 10.0))
            .shadow(Shadow::new(
                0.0,
                2.0,
                8.0,
                qingcheng::semantic::ERROR.with_alpha(0.25),
            ))
    }

    pub fn success() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::semantic::SUCCESS)
            .hover_background(qingcheng::semantic::SUCCESS.lighten(0.1))
            .active_background(qingcheng::semantic::SUCCESS.darken(0.1))
            .foreground(Rgba::WHITE)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 10.0))
    }

    pub fn warning() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::semantic::WARNING)
            .hover_background(qingcheng::semantic::WARNING.lighten(0.1))
            .active_background(qingcheng::semantic::WARNING.darken(0.1))
            .foreground(qingcheng::neutral::C900)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 10.0))
    }

    #[allow(dead_code)]
    pub fn ghost() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(Rgba::TRANSPARENT)
            .hover_background(qingcheng::neutral::C800.with_alpha(0.5))
            .foreground(qingcheng::dark::TEXT_SECONDARY)
            .border(Border::new(1.0, qingcheng::dark::BORDER_DEFAULT))
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 10.0))
    }

    #[allow(dead_code)]
    pub fn card() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::dark::BG_SECONDARY)
            .foreground(qingcheng::dark::TEXT_PRIMARY)
            .corner_radius(qingcheng::RADIUS_LG)
            .padding(Padding::all(qingcheng::SPACING_MD))
            .shadow(qingcheng::shadow_solid())
            .border(Border::new(1.0, qingcheng::dark::BORDER_DEFAULT))
    }

    #[allow(dead_code)]
    pub fn input() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::dark::BG_PRIMARY)
            .foreground(qingcheng::dark::TEXT_PRIMARY)
            .corner_radius(qingcheng::RADIUS_SM)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 10.0))
            .border(Border::new(1.0, qingcheng::dark::BORDER_DEFAULT))
    }

    #[allow(dead_code)]
    pub fn tag(color: Rgba) -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(color.with_alpha(0.15))
            .foreground(color)
            .corner_radius(qingcheng::RADIUS_SM)
            .padding(Padding::symmetric(qingcheng::SPACING_SM, 4.0))
            .border(Border::new(1.0, color.with_alpha(0.3)))
    }

    // ========== 清诚主题预设 ==========
    pub fn qingcheng_flame() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::flame::C500)
            .hover_background(qingcheng::flame::C400)
            .active_background(qingcheng::flame::C600)
            .disabled_background(qingcheng::neutral::C300)
            .foreground(Rgba::WHITE)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 10.0))
            .shadow(qingcheng::shadow_soft())
            .hover_shadow(qingcheng::shadow_flame_hover())
            .focus_ring(qingcheng::flame::C500)
            .transition_duration(qingcheng::MOTION_FAST)
            .transition_easing(qingcheng::EASE_DEFAULT)
    }

    pub fn qingcheng_growth() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::growth::C700)
            .hover_background(qingcheng::growth::C600)
            .active_background(qingcheng::growth::C800)
            .disabled_background(qingcheng::neutral::C300)
            .foreground(Rgba::WHITE)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 10.0))
            .shadow(qingcheng::shadow_soft())
            .hover_shadow(qingcheng::shadow_growth_hover())
            .focus_ring(qingcheng::growth::C700)
            .transition_duration(qingcheng::MOTION_FAST)
            .transition_easing(qingcheng::EASE_DEFAULT)
    }

    #[allow(dead_code)]
    pub fn qingcheng_brand() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::flame::C500)
            .hover_background(qingcheng::flame::C400)
            .active_background(qingcheng::growth::C700)
            .foreground(Rgba::WHITE)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD as f32, 10.0))
            .shadow(qingcheng::shadow_float())
    }

    pub fn qingcheng_ghost() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(Rgba::TRANSPARENT)
            .hover_background(qingcheng::neutral::C100)
            .active_background(qingcheng::neutral::C200)
            .foreground(qingcheng::neutral::C600)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 10.0))
            .hover_border(Border::new(1.0, qingcheng::neutral::C300))
    }

    pub fn qingcheng_card() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(Rgba::WHITE)
            .foreground(qingcheng::neutral::C800)
            .corner_radius(qingcheng::RADIUS_LG)
            .padding(Padding::all(qingcheng::SPACING_LG))
            .shadow(qingcheng::shadow_soft())
            .hover_shadow(qingcheng::shadow_float())
            .border(Border::new(1.0, qingcheng::neutral::C200))
    }

    pub fn qingcheng_input() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(Rgba::WHITE)
            .foreground(qingcheng::neutral::C800)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 12.0))
            .border(Border::new(1.0, qingcheng::neutral::C300))
            .hover_border(Border::new(1.0, qingcheng::neutral::C400))
            .focus_border(Border::new(1.5, qingcheng::flame::C500))
            .focus_background(Rgba::WHITE)
            .transition_duration(qingcheng::MOTION_FAST)
            .transition_easing(qingcheng::EASE_DEFAULT)
    }

    // ========== 亮色主题语义化预设 ==========
    pub fn light_surface() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::light::BG_PRIMARY)
            .foreground(qingcheng::light::TEXT_PRIMARY)
            .corner_radius(qingcheng::RADIUS_MD)
    }

    pub fn light_surface_secondary() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::light::BG_SECONDARY)
            .foreground(qingcheng::light::TEXT_PRIMARY)
            .corner_radius(qingcheng::RADIUS_MD)
    }

    pub fn light_button_primary() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::flame::C500)
            .hover_background(qingcheng::flame::C400)
            .active_background(qingcheng::flame::C600)
            .foreground(qingcheng::light::TEXT_INVERSE)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 10.0))
            .shadow(qingcheng::shadow_soft())
            .focus_ring(qingcheng::flame::C500)
            .transition_duration(qingcheng::MOTION_FAST)
            .transition_easing(qingcheng::EASE_DEFAULT)
    }

    pub fn light_button_secondary() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::light::BG_SECONDARY)
            .hover_background(qingcheng::light::STATE_HOVER)
            .active_background(qingcheng::light::STATE_PRESSED)
            .foreground(qingcheng::light::TEXT_PRIMARY)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 10.0))
            .border(Border::new(1.0, qingcheng::light::BORDER_DEFAULT))
    }

    pub fn light_button_ghost() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(Rgba::TRANSPARENT)
            .hover_background(qingcheng::light::STATE_HOVER)
            .active_background(qingcheng::light::STATE_PRESSED)
            .foreground(qingcheng::light::TEXT_SECONDARY)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 10.0))
    }

    pub fn light_card() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::light::BG_PRIMARY)
            .foreground(qingcheng::light::TEXT_PRIMARY)
            .corner_radius(qingcheng::RADIUS_LG)
            .padding(Padding::all(qingcheng::SPACING_LG))
            .shadow(qingcheng::shadow_soft())
            .border(Border::new(1.0, qingcheng::light::BORDER_DEFAULT))
    }

    pub fn light_input() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::light::BG_PRIMARY)
            .foreground(qingcheng::light::TEXT_PRIMARY)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 12.0))
            .border(Border::new(1.0, qingcheng::light::BORDER_DEFAULT))
            .hover_border(Border::new(1.0, qingcheng::light::BORDER_HOVER))
            .focus_border(Border::new(1.5, qingcheng::light::BORDER_FOCUS))
            .focus_background(qingcheng::light::BG_PRIMARY)
            .transition_duration(qingcheng::MOTION_FAST)
            .transition_easing(qingcheng::EASE_DEFAULT)
    }

    #[allow(dead_code)]
    pub fn light_tag(color: Rgba) -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(color.with_alpha(0.1))
            .foreground(color)
            .corner_radius(qingcheng::RADIUS_SM)
            .padding(Padding::symmetric(qingcheng::SPACING_SM, 4.0))
    }

    // ========== 暗色主题语义化预设 ==========
    #[allow(dead_code)]
    pub fn dark_surface() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::dark::BG_PRIMARY)
            .foreground(qingcheng::dark::TEXT_PRIMARY)
            .corner_radius(qingcheng::RADIUS_MD)
    }

    #[allow(dead_code)]
    pub fn dark_button_primary() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::flame::C500)
            .hover_background(qingcheng::flame::C400)
            .active_background(qingcheng::flame::C600)
            .foreground(qingcheng::dark::TEXT_INVERSE)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 10.0))
            .shadow(qingcheng::shadow_glow())
    }

    #[allow(dead_code)]
    pub fn dark_button_secondary() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::dark::BG_SECONDARY)
            .hover_background(qingcheng::dark::STATE_HOVER)
            .active_background(qingcheng::dark::STATE_PRESSED)
            .foreground(qingcheng::dark::TEXT_PRIMARY)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 10.0))
            .border(Border::new(1.0, qingcheng::dark::BORDER_DEFAULT))
    }

    #[allow(dead_code)]
    pub fn dark_card() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::dark::BG_SECONDARY)
            .foreground(qingcheng::dark::TEXT_PRIMARY)
            .corner_radius(qingcheng::RADIUS_LG)
            .padding(Padding::all(qingcheng::SPACING_LG))
            .shadow(qingcheng::shadow_solid())
            .border(Border::new(1.0, qingcheng::dark::BORDER_DEFAULT))
    }

    #[allow(dead_code)]
    pub fn dark_input() -> Style {
        use crate::framework::qingcheng;
        Style::default()
            .background(qingcheng::dark::BG_PRIMARY)
            .foreground(qingcheng::dark::TEXT_PRIMARY)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD, 12.0))
            .border(Border::new(1.0, qingcheng::dark::BORDER_DEFAULT))
            .hover_border(Border::new(1.0, qingcheng::dark::BORDER_HOVER))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rgba_new() {
        let color = Rgba::new(0.5, 0.3, 0.8, 1.0);
        assert_eq!(color.r, 0.5);
        assert_eq!(color.g, 0.3);
        assert_eq!(color.b, 0.8);
        assert_eq!(color.a, 1.0);
    }

    #[test]
    fn test_rgba_from_hex() {
        let color = Rgba::from_hex("#FF0000");
        assert_eq!(color.r, 1.0);
        assert_eq!(color.g, 0.0);
        assert_eq!(color.b, 0.0);
        assert_eq!(color.a, 1.0);

        let color = Rgba::from_hex("#00FF00");
        assert_eq!(color.r, 0.0);
        assert_eq!(color.g, 1.0);
        assert_eq!(color.b, 0.0);

        let color = Rgba::from_hex("#0000FF");
        assert_eq!(color.r, 0.0);
        assert_eq!(color.g, 0.0);
        assert_eq!(color.b, 1.0);
    }

    #[test]
    fn test_rgba_with_alpha() {
        let color = Rgba::new(1.0, 0.5, 0.0, 1.0);
        let transparent = color.with_alpha(0.5);
        assert_eq!(transparent.a, 0.5);
        assert_eq!(transparent.r, 1.0);
    }

    #[test]
    fn test_rgba_darken() {
        let color = Rgba::new(1.0, 1.0, 1.0, 1.0);
        let darkened = color.darken(0.5);
        assert_eq!(darkened.r, 0.5);
        assert_eq!(darkened.g, 0.5);
        assert_eq!(darkened.b, 0.5);
    }

    #[test]
    fn test_rgba_lighten() {
        let color = Rgba::new(0.0, 0.0, 0.0, 1.0);
        let lightened = color.lighten(0.5);
        assert_eq!(lightened.r, 0.5);
        assert_eq!(lightened.g, 0.5);
        assert_eq!(lightened.b, 0.5);
    }

    #[test]
    fn test_rgba_to_array() {
        let color = Rgba::new(0.2, 0.4, 0.6, 0.8);
        let array = color.to_array();
        assert_eq!(array, [0.2, 0.4, 0.6, 0.8]);
    }

    #[test]
    fn test_padding_all() {
        let padding = Padding::all(10.0);
        assert_eq!(padding.left, 10.0);
        assert_eq!(padding.right, 10.0);
        assert_eq!(padding.top, 10.0);
        assert_eq!(padding.bottom, 10.0);
    }

    #[test]
    fn test_padding_symmetric() {
        let padding = Padding::symmetric(20.0, 10.0);
        assert_eq!(padding.left, 20.0);
        assert_eq!(padding.right, 20.0);
        assert_eq!(padding.top, 10.0);
        assert_eq!(padding.bottom, 10.0);
    }

    #[test]
    fn test_border_new() {
        let border = Border::new(2.0, Rgba::new(1.0, 0.0, 0.0, 1.0));
        assert_eq!(border.width, 2.0);
        assert_eq!(border.color.r, 1.0);
    }

    #[test]
    fn test_shadow_new() {
        let shadow = Shadow::new(5.0, 10.0, 20.0, Rgba::new(0.0, 0.0, 0.0, 0.5));
        assert_eq!(shadow.offset_x, 5.0);
        assert_eq!(shadow.offset_y, 10.0);
        assert_eq!(shadow.blur, 20.0);
        assert_eq!(shadow.color.a, 0.5);
    }

    // ===== 额外边界测试 =====

    #[test]
    fn test_rgba_from_hex_with_alpha() {
        let color = Rgba::from_hex("#FF000080");
        assert_eq!(color.r, 1.0);
        assert_eq!(color.g, 0.0);
        assert_eq!(color.b, 0.0);
        assert!((color.a - 0.502).abs() < 0.01); // 128/255 ≈ 0.502
    }

    #[test]
    fn test_rgba_from_hex_lowercase() {
        let color = Rgba::from_hex("#ff8a4c");
        assert!((color.r - 1.0).abs() < 0.01);
        assert!((color.g - 0.541).abs() < 0.01);
        assert!((color.b - 0.298).abs() < 0.01);
    }

    #[test]
    fn test_rgba_from_hex_invalid_defaults_to_zero() {
        let color = Rgba::from_hex("ZZZZZZ");
        assert_eq!(color.r, 0.0);
        assert_eq!(color.g, 0.0);
        assert_eq!(color.b, 0.0);
    }

    #[test]
    fn test_rgba_constants() {
        assert_eq!(Rgba::WHITE, Rgba::new(1.0, 1.0, 1.0, 1.0));
        assert_eq!(Rgba::TRANSPARENT, Rgba::new(0.0, 0.0, 0.0, 0.0));
        assert_eq!(Rgba::BLACK, Rgba::new(0.0, 0.0, 0.0, 1.0));
    }

    #[test]
    fn test_rgba_darken_zero_no_change() {
        let color = Rgba::new(0.5, 0.3, 0.8, 1.0);
        let darkened = color.darken(0.0);
        assert_eq!(darkened, color);
    }

    #[test]
    fn test_rgba_darken_full_to_black() {
        let color = Rgba::new(0.5, 0.3, 0.8, 1.0);
        let darkened = color.darken(1.0);
        assert_eq!(darkened.r, 0.0);
        assert_eq!(darkened.g, 0.0);
        assert_eq!(darkened.b, 0.0);
        assert_eq!(darkened.a, 1.0); // alpha 不变
    }

    #[test]
    fn test_rgba_lighten_zero_no_change() {
        let color = Rgba::new(0.5, 0.3, 0.8, 1.0);
        let lightened = color.lighten(0.0);
        assert_eq!(lightened, color);
    }

    #[test]
    fn test_rgba_lighten_full_to_white() {
        let color = Rgba::new(0.5, 0.3, 0.8, 0.5);
        let lightened = color.lighten(1.0);
        assert_eq!(lightened.r, 1.0);
        assert_eq!(lightened.g, 1.0);
        assert_eq!(lightened.b, 1.0);
        assert_eq!(lightened.a, 0.5); // alpha 不变
    }

    #[test]
    fn test_rgba_darken_clamps_negative() {
        let color = Rgba::new(0.1, 0.1, 0.1, 1.0);
        let darkened = color.darken(0.5);
        assert_eq!(darkened.r, 0.05);
        // darken 不应产生负值
        let over_dark = color.darken(2.0);
        assert_eq!(over_dark.r, 0.0);
    }

    #[test]
    fn test_rgba_lighten_clamps_above_one() {
        let color = Rgba::new(0.9, 0.9, 0.9, 1.0);
        let lightened = color.lighten(0.5);
        assert!(lightened.r <= 1.0);
        let over_light = color.lighten(2.0);
        assert_eq!(over_light.r, 1.0);
    }

    #[test]
    fn test_rgba_default_is_white() {
        let color = Rgba::default();
        assert_eq!(color, Rgba::WHITE);
    }

    #[test]
    fn test_border_none() {
        let border = Border::none();
        assert_eq!(border.width, 0.0);
        assert_eq!(border.color, Rgba::TRANSPARENT);
    }

    #[test]
    fn test_border_default_is_none() {
        let border = Border::default();
        assert_eq!(border.width, 0.0);
    }

    #[test]
    fn test_shadow_none() {
        let shadow = Shadow::none();
        assert_eq!(shadow.offset_x, 0.0);
        assert_eq!(shadow.offset_y, 0.0);
        assert_eq!(shadow.blur, 0.0);
        assert_eq!(shadow.color, Rgba::TRANSPARENT);
    }

    #[test]
    fn test_shadow_default_is_none() {
        let shadow = Shadow::default();
        assert_eq!(shadow.blur, 0.0);
    }

    #[test]
    fn test_padding_new() {
        let p = Padding::new(1.0, 2.0, 3.0, 4.0);
        assert_eq!(p.left, 1.0);
        assert_eq!(p.right, 2.0);
        assert_eq!(p.top, 3.0);
        assert_eq!(p.bottom, 4.0);
    }

    #[test]
    fn test_padding_default_is_zero() {
        let p = Padding::default();
        assert_eq!(p.left, 0.0);
        assert_eq!(p.right, 0.0);
        assert_eq!(p.top, 0.0);
        assert_eq!(p.bottom, 0.0);
    }

    #[test]
    fn test_style_background_for_state() {
        let style = Style::default()
            .background(Rgba::new(0.5, 0.5, 0.5, 1.0))
            .hover_background(Rgba::new(0.6, 0.6, 0.6, 1.0))
            .active_background(Rgba::new(0.4, 0.4, 0.4, 1.0));

        // 默认状态
        assert_eq!(
            style.background_for_state(false, false, true, false),
            Rgba::new(0.5, 0.5, 0.5, 1.0)
        );
        // 悬停
        assert_eq!(
            style.background_for_state(true, false, true, false),
            Rgba::new(0.6, 0.6, 0.6, 1.0)
        );
        // 按下
        assert_eq!(
            style.background_for_state(false, true, true, false),
            Rgba::new(0.4, 0.4, 0.4, 1.0)
        );
        // 禁用（fallback 到 background）
        assert_eq!(
            style.background_for_state(true, false, false, false),
            Rgba::new(0.5, 0.5, 0.5, 1.0)
        );
    }

    #[test]
    fn test_style_border_for_state() {
        let normal = Border::new(1.0, Rgba::new(0.0, 0.0, 0.0, 1.0));
        let hover = Border::new(2.0, Rgba::new(1.0, 0.0, 0.0, 1.0));
        let style = Style::default().border(normal).hover_border(hover);

        let b = style.border_for_state(false, false);
        assert_eq!(b.width, 1.0);
        let b = style.border_for_state(true, false);
        assert_eq!(b.width, 2.0);
    }

    #[test]
    fn test_style_shadow_for_state() {
        let normal = Shadow::new(0.0, 2.0, 4.0, Rgba::new(0.0, 0.0, 0.0, 0.1));
        let hover = Shadow::new(0.0, 4.0, 12.0, Rgba::new(0.0, 0.0, 0.0, 0.2));
        let style = Style::default().shadow(normal).hover_shadow(hover);

        assert_eq!(style.shadow_for_state(false).blur, 4.0);
        assert_eq!(style.shadow_for_state(true).blur, 12.0);
    }

    #[test]
    fn test_style_default_has_sensible_values() {
        let style = Style::default();
        assert_eq!(style.opacity, 1.0);
        assert!(style.corner_radius >= 0.0);
        assert_eq!(style.padding.left, 12.0);
    }

    #[test]
    fn test_margin_all() {
        let m = Margin::all(15.0);
        assert_eq!(m.left, 15.0);
        assert_eq!(m.right, 15.0);
        assert_eq!(m.top, 15.0);
        assert_eq!(m.bottom, 15.0);
    }

    #[test]
    fn test_margin_default_is_zero() {
        let m = Margin::default();
        assert_eq!(m.left, 0.0);
    }
}
