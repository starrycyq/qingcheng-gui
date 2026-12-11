use crate::framework::{ComponentBase, Event, Size, Style};
use crate::impl_component_base;
use crate::renderer::Renderer;
use crate::text::TextStyle as RenderTextStyle;

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub enum BadgeVariant {
    Default,
    Primary,
    Success,
    Warning,
    Error,
    Info,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum BadgeShape {
    Rounded,
    Pill,
    Square,
    Dot,
}

pub struct Badge {
    pub base: ComponentBase,
    text: String,
    variant: BadgeVariant,
    shape: BadgeShape,
}

impl Badge {
    pub fn new(id: &str, text: &str) -> Self {
        let mut base = ComponentBase::new(id);
        base.style = Self::style_for_variant(BadgeVariant::Default);
        base.size = Size::new(0.0, 0.0);

        Self {
            base,
            text: text.to_string(),
            variant: BadgeVariant::Default,
            shape: BadgeShape::Rounded,
        }
    }

    pub fn with_variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self.base.style = Self::style_for_variant(variant);
        self
    }

    pub fn with_shape(mut self, shape: BadgeShape) -> Self {
        self.shape = shape;
        self
    }

    #[allow(dead_code)]
    pub fn dot(id: &str) -> Self {
        let mut base = ComponentBase::new(id);
        base.style = Self::style_for_variant(BadgeVariant::Error);
        base.size = Size::new(8.0, 8.0);

        Self {
            base,
            text: String::new(),
            variant: BadgeVariant::Error,
            shape: BadgeShape::Dot,
        }
    }

    fn style_for_variant(variant: BadgeVariant) -> Style {
        use crate::framework::qingcheng;

        let (bg, fg) = match variant {
            BadgeVariant::Default => (qingcheng::neutral::C200, qingcheng::neutral::C700),
            BadgeVariant::Primary => (qingcheng::flame::C500, qingcheng::neutral::C0),
            BadgeVariant::Success => (qingcheng::semantic::SUCCESS, qingcheng::neutral::C0),
            BadgeVariant::Warning => (qingcheng::semantic::WARNING, qingcheng::neutral::C900),
            BadgeVariant::Error => (qingcheng::semantic::ERROR, qingcheng::neutral::C0),
            BadgeVariant::Info => (qingcheng::semantic::INFO, qingcheng::neutral::C0),
        };

        Style::default()
            .background(bg)
            .foreground(fg)
            .corner_radius(qingcheng::RADIUS_SM)
    }

    fn corner_radius_for_shape(&self) -> f32 {
        use crate::framework::qingcheng;

        match self.shape {
            BadgeShape::Rounded => qingcheng::RADIUS_SM,
            BadgeShape::Pill => qingcheng::RADIUS_FULL,
            BadgeShape::Square => 0.0,
            BadgeShape::Dot => qingcheng::RADIUS_FULL,
        }
    }
}

impl_component_base!(Badge {
    /// Component trait 钩子：动态改徽标文字（点在 Dot 形态下无意义）
    fn set_text(&mut self, text: &str) {
        self.text = text.to_string();
    }

    fn size_hint(&self) -> Size {
        if self.shape == BadgeShape::Dot {
            Size::new(8.0, 8.0)
        } else {
            if self.base.size.width > 0.0 || self.base.size.height > 0.0 {
                return self.base.size.clone();
            }
            if self.base.rect.w > 0.0 || self.base.rect.h > 0.0 {
                return Size::new(self.base.rect.w, self.base.rect.h);
            }
            let text_width: f32 = self.text.chars().map(|c| {
                if (c as u32) > 127 { 14.0 } else { 8.0 }
            }).sum();
            let w = text_width.max(1.0) + 20.0;
            let h = 24.0;
            Size::new(w, h)
        }
    }

    fn update(&mut self, _dt: f32, _events: &[Event]) -> Vec<crate::framework::Action> {
        Vec::new()
    }

    fn render(&self, renderer: &mut Renderer) {
        if !self.base.visible {
            return;
        }
        let rect = self.base.effective_rect();
        if rect.w <= 0.0 || rect.h <= 0.0 {
            return;
        }

        let style = &self.base.style;
        let alpha = self.base.effective_opacity();
        let radius = self.corner_radius_for_shape();

        renderer.draw_rounded_rect(
            rect.x, rect.y, rect.w, rect.h, radius,
            style.background.with_alpha(alpha).to_array()
        );

        if style.border.width > 0.0 {
            renderer.draw_rounded_rect_border(
                rect.x, rect.y, rect.w, rect.h, radius, style.border.width,
                style.border.color.with_alpha(alpha).to_array()
            );
        }

        if self.shape != BadgeShape::Dot && !self.text.is_empty() {
            let text_style = RenderTextStyle {
                size: 12.0,
                color: style.foreground.with_alpha(alpha).to_array(),
                font_style: crate::text::FontStyle::Regular,
                shadow: None,
                outline: None,
                letter_spacing: 0.3,
                line_height: 1.0,
                underline: false,
                underline_color: [0.0, 0.0, 0.0, 0.0],
                glow: None,
                gradient: None,
            };

            let (tw, _th) = renderer.text_renderer.measure_text(
                &self.text, 12.0, "",
                crate::text::FontStyle::Regular, 0.3,
            );

            let available_w = rect.w - 12.0;
            let display_text: String;
            let display_tw: f32;

            if tw > available_w && available_w > 0.0 {
                let ellipsis = "...";
                let (ew, _) = renderer.text_renderer.measure_text(
                    ellipsis, 12.0, "",
                    crate::text::FontStyle::Regular, 0.3,
                );
                let max_w = available_w - ew;
                let mut truncated = String::new();
                for ch in self.text.chars() {
                    let test = truncated.clone() + &ch.to_string();
                    let (cw, _) = renderer.text_renderer.measure_text(
                        &test, 12.0, "",
                        crate::text::FontStyle::Regular, 0.3,
                    );
                    if cw > max_w { break; }
                    truncated.push(ch);
                }
                display_text = truncated + ellipsis;
                let (dw, _) = renderer.text_renderer.measure_text(
                    &display_text, 12.0, "",
                    crate::text::FontStyle::Regular, 0.3,
                );
                display_tw = dw;
            } else {
                display_text = self.text.clone();
                display_tw = tw;
            }

            let (_, th) = renderer.text_renderer.measure_text(
                &display_text, 12.0, "",
                crate::text::FontStyle::Regular, 0.3,
            );
            let tx = rect.x + (rect.w - display_tw) / 2.0;
            let ty = rect.y + (rect.h - th) / 2.0;

            renderer.draw_text(&display_text, tx, ty, &text_style);
        }
    }
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framework::Component;

    #[test]
    fn test_badge_creation() {
        let b = Badge::new("bd1", "New");
        assert_eq!(b.id(), "bd1");
        assert_eq!(b.text, "New");
    }

    #[test]
    fn test_badge_variant() {
        let b = Badge::new("bd1", "OK").with_variant(BadgeVariant::Success);
        assert!(matches!(b.variant, BadgeVariant::Success));
    }

    #[test]
    fn test_badge_shape() {
        let b = Badge::new("bd1", "OK").with_shape(BadgeShape::Pill);
        assert_eq!(b.shape, BadgeShape::Pill);
    }

    #[test]
    fn test_badge_dot() {
        let b = Badge::dot("dot1");
        assert_eq!(b.shape, BadgeShape::Dot);
        assert!(b.text.is_empty());
    }

    #[test]
    fn test_badge_size_hint_text() {
        let b = Badge::new("bd1", "OK");
        let hint = b.size_hint();
        assert!(hint.width > 0.0);
        assert_eq!(hint.height, 24.0);
    }

    #[test]
    fn test_badge_size_hint_dot() {
        let b = Badge::dot("dot1");
        let hint = b.size_hint();
        assert_eq!(hint.width, 8.0);
        assert_eq!(hint.height, 8.0);
    }

    #[test]
    fn test_badge_corner_radius() {
        let b_rounded = Badge::new("bd1", "OK").with_shape(BadgeShape::Rounded);
        assert_eq!(b_rounded.corner_radius_for_shape(), 6.0);

        let b_pill = Badge::new("bd1", "OK").with_shape(BadgeShape::Pill);
        assert_eq!(b_pill.corner_radius_for_shape(), 9999.0);

        let b_square = Badge::new("bd1", "OK").with_shape(BadgeShape::Square);
        assert_eq!(b_square.corner_radius_for_shape(), 0.0);
    }
}
