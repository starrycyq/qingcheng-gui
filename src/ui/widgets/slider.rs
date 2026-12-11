use crate::framework::{
    Animation, ComponentBase, Event, Interactive, MouseButton, Padding, Rect, Rgba, Size, Style,
};
use crate::impl_component_base;
use crate::renderer::Renderer;
use crate::text::TextStyle as RenderTextStyle;

pub struct Slider {
    pub base: ComponentBase,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    hovered: bool,
    pressed: bool,
    focused: bool,
    dragging: bool,
    hover_anim: Animation,
    value_anim: Animation,
    on_change: Option<Box<dyn Fn(f32) + 'static>>,
}

impl Slider {
    pub fn new(id: &str) -> Self {
        use crate::framework::qingcheng;
        let mut base = ComponentBase::new(id);
        base.size = Size::new(0.0, 32.0); // 高度固定 32，宽度拉伸
        base.style = Style::default()
            .background(Rgba::TRANSPARENT)
            .foreground(qingcheng::neutral::C600)
            .corner_radius(qingcheng::RADIUS_SM)
            .padding(Padding::all(0.0));

        Self {
            base,
            value: 0.5,
            min: 0.0,
            max: 1.0,
            step: 0.01,
            hovered: false,
            pressed: false,
            focused: false,
            dragging: false,
            hover_anim: Animation::new(0.0),
            value_anim: Animation::new(0.5),
            on_change: None,
        }
    }

    pub fn range(mut self, min: f32, max: f32) -> Self {
        // 容错：min > max 时交换，避免 value.clamp 直接 panic
        let (lo, hi) = if min <= max { (min, max) } else { (max, min) };
        self.min = lo;
        self.max = hi;
        self.value = self.value.clamp(lo, hi);
        self.value_anim = Animation::new(self.value);
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(self.min, self.max);
        self.value_anim = Animation::new(self.value);
        self
    }

    #[allow(dead_code)]
    pub fn with_rect(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.base.rect = Rect::new(x, y, w, h);
        self.base.relative_rect = Rect::new(x, y, w, h);
        if w > 0.0 || h > 0.0 {
            self.base.size = crate::framework::Size::new(w, h);
        }
        self
    }

    /// 链式设置尺寸（flex 下 0 表示 auto 拉伸）
    pub fn with_size(mut self, w: f32, h: f32) -> Self {
        self.base.size = crate::framework::Size::new(w, h);
        self
    }

    pub fn on_change<F: Fn(f32) + 'static>(mut self, f: F) -> Self {
        self.on_change = Some(Box::new(f));
        self
    }

    #[allow(dead_code)]
    pub fn get_value(&self) -> f32 {
        self.value
    }

    #[allow(dead_code)]
    pub fn set_value(&mut self, value: f32) {
        let new_value = value.clamp(self.min, self.max);
        if (new_value - self.value).abs() > 0.0001 {
            self.value = new_value;
            self.value_anim.set_target(new_value);
        }
    }

    /// 轨道左右内缩（与绘制保持一致）
    fn track_padding(&self) -> f32 {
        let p = self.base.style.padding.left.max(0.0);
        if p > 0.0 { p } else { 12.0 }
    }

    fn value_from_pos(&self, x: f32) -> f32 {
        let rect = self.base.rect;
        let track_padding = self.track_padding().clamp(0.0, rect.w * 0.5);
        let track_x = rect.x + track_padding;
        let track_w = (rect.w - track_padding * 2.0).max(1.0);
        if (self.max - self.min).abs() < f32::EPSILON {
            return self.min;
        }
        let t = ((x - track_x) / track_w).clamp(0.0, 1.0);
        let raw = self.min + t * (self.max - self.min);
        // 步长以 min 为基准量化，再夹回区间（否则 max=1、step=0.3 会得到 1.2）
        let quantized = if self.step > 0.0 {
            self.min + ((raw - self.min) / self.step).round() * self.step
        } else {
            raw
        };
        quantized.clamp(self.min, self.max)
    }

    fn format_value(&self) -> String {
        if self.step >= 1.0 {
            format!("{:.0}", self.value)
        } else if self.step >= 0.1 {
            format!("{:.1}", self.value)
        } else {
            format!("{:.2}", self.value)
        }
    }
}

impl_component_base!(Slider {
    fn has_active_animations(&self) -> bool {
        self.base.opacity.is_active()
            || self.base.scale.is_active()
            || self.hover_anim.is_active()
            || self.value_anim.is_active()
    }

    fn size_hint(&self) -> Size {
        if self.base.size.width > 0.0 || self.base.size.height > 0.0 {
            return self.base.size.clone();
        }
        if self.base.rect.w > 0.0 || self.base.rect.h > 0.0 {
            return Size::new(self.base.rect.w, self.base.rect.h);
        }
        Size::new(200.0, 32.0)
    }

    fn is_focusable(&self) -> bool {
        true
    }

    fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        if !focused {
            self.pressed = false;
            self.dragging = false;
        }
    }

    fn update(&mut self, dt: f32, events: &[Event]) -> Vec<crate::framework::Action> {
        self.base.update_animations(dt);
        self.hover_anim.update(dt);
        self.value_anim.update(dt);

        let mut actions = Vec::new();
        let rect = self.base.rect;

        for event in events {
            match event {
                Event::MouseMove { x, y } => {
                    let was_hovered = self.hovered;
                    self.hovered = rect.contains(*x, *y);
                    if self.hovered != was_hovered {
                        self.hover_anim.set_target(if self.hovered { 1.0 } else { 0.0 });
                    }
                    if self.dragging {
                        let new_value = self.value_from_pos(*x);
                        if (new_value - self.value).abs() > 0.0001 {
                            self.value = new_value;
                            self.value_anim.set_target(new_value);
                            actions.push(crate::framework::Action::ValueChanged {
                                component_id: self.base.id.clone(),
                                value: self.value,
                            });
                            if let Some(ref cb) = self.on_change {
                                cb(self.value);
                            }
                        }
                    }
                }
                Event::MouseDown { x, y, button: MouseButton::Left } => {
                    if rect.contains(*x, *y) {
                        self.pressed = true;
                        self.dragging = true;
                        let new_value = self.value_from_pos(*x);
                        self.value = new_value;
                        self.value_anim.set_target(new_value);
                        actions.push(crate::framework::Action::ValueChanged {
                            component_id: self.base.id.clone(),
                            value: self.value,
                        });
                        if let Some(ref cb) = self.on_change {
                            cb(self.value);
                        }
                    }
                }
                Event::MouseUp { x: _, y: _, button: MouseButton::Left } => {
                    self.pressed = false;
                    self.dragging = false;
                }
                Event::PointerRelease => {
                    // 鼠标在控件外/窗口外松开时收不到 MouseUp，必须兜底停止拖拽，
                    // 否则 dragging 永久为 true，之后鼠标移动会持续改值。
                    self.pressed = false;
                    self.dragging = false;
                }
                _ => {}
            }
        }

        actions
    }

    fn render(&self, renderer: &mut Renderer) {
        use crate::framework::qingcheng;
        if !self.base.visible {
            return;
        }

        let rect = self.base.effective_rect();
        let alpha = self.base.effective_opacity();
        let hover_t = self.hover_anim.value();
        let anim_value = self.value_anim.value();

        // 轨道参数（与取值映射共用同一个内缩值）
        let track_padding = self.track_padding();
        let track_h = 6.0;
        let track_y = rect.y + (rect.h - track_h) / 2.0;
        let track_x = rect.x + track_padding;
        let track_w = (rect.w - track_padding * 2.0).max(0.0);

        // 轨道背景
        let track_bg = qingcheng::neutral::C200.with_alpha(alpha);
        renderer.draw_rounded_rect(track_x, track_y, track_w, track_h, track_h / 2.0, track_bg.to_array());

        // 已填充部分 - 火焰主题色
        let range = self.max - self.min;
        let t = if range.abs() < f32::EPSILON {
            0.0
        } else {
            ((anim_value - self.min) / range).clamp(0.0, 1.0)
        };
        let fill_w = (track_w * t).clamp(0.0, track_w);
        let fill_color = qingcheng::flame::C500.with_alpha(alpha);
        renderer.draw_rounded_rect(track_x, track_y, fill_w, track_h, track_h / 2.0, fill_color.to_array());

        // 滑块（Thumb）
        let thumb_size = 18.0 + hover_t * 4.0;
        let thumb_x = track_x + fill_w - thumb_size / 2.0;
        let thumb_y = rect.y + (rect.h - thumb_size) / 2.0;

        // 滑块阴影
        let thumb_shadow = qingcheng::neutral::C950.with_alpha(0.15 * alpha);
        renderer.draw_rounded_rect(
            thumb_x + 1.0, thumb_y + 2.0,
            thumb_size, thumb_size,
            thumb_size / 2.0,
            thumb_shadow.to_array(),
        );

        // 滑块背景
        let thumb_bg = if self.pressed {
            qingcheng::flame::C600.with_alpha(alpha)
        } else if hover_t > 0.01 {
            Rgba::WHITE.with_alpha(alpha)
        } else {
            qingcheng::neutral::C50.with_alpha(alpha)
        };
        renderer.draw_rounded_rect(
            thumb_x, thumb_y,
            thumb_size, thumb_size,
            thumb_size / 2.0,
            thumb_bg.to_array(),
        );

        // 滑块边框
        let thumb_border = if self.pressed {
            qingcheng::flame::C600.with_alpha(alpha)
        } else {
            qingcheng::neutral::C300.with_alpha(alpha)
        };
        renderer.draw_rounded_rect_border(
            thumb_x, thumb_y, thumb_size, thumb_size,
            thumb_size / 2.0, 1.5,
            thumb_border.to_array(),
        );

        // 滑块中心点（装饰）
        let dot_size = 6.0;
        let dot_x = thumb_x + (thumb_size - dot_size) / 2.0;
        let dot_y = thumb_y + (thumb_size - dot_size) / 2.0;
        let dot_color = if self.pressed {
            qingcheng::flame::C600.with_alpha(alpha)
        } else {
            qingcheng::flame::C500.with_alpha(alpha)
        };
        renderer.draw_rounded_rect(
            dot_x, dot_y, dot_size, dot_size,
            dot_size / 2.0,
            dot_color.to_array(),
        );

        // 数值显示（跟随手柄位置）
        let value_text = self.format_value();
        let text_style = RenderTextStyle {
            size: 12.0,
            color: qingcheng::neutral::C500.with_alpha(alpha).to_array(),
            font_style: crate::text::FontStyle::Regular,
            shadow: None,
            outline: None,
            letter_spacing: 0.0,
            line_height: 1.0,
            underline: false,
            underline_color: [0.0, 0.0, 0.0, 0.0],
            glow: None,
            gradient: None,
        };
        let (tw, th) = renderer.text_renderer.measure_text(
            &value_text, 12.0, "",
            crate::text::FontStyle::Regular, 0.0,
        );
        // 数值跟随手柄位置，显示在手柄上方
        let thumb_center_x = track_x + fill_w;
        let text_x = (thumb_center_x - tw / 2.0).max(rect.x).min(rect.x + rect.w - tw);
        let text_y = rect.y - th - 4.0;
        if text_y >= 0.0 {
            renderer.draw_text(&value_text, text_x, text_y, &text_style);
        }
    }
});

impl Interactive for Slider {
    fn is_hovered(&self) -> bool {
        self.hovered
    }

    fn is_pressed(&self) -> bool {
        self.pressed
    }

    fn is_focused(&self) -> bool {
        self.focused
    }

    fn on_hover(&mut self, hovered: bool) {
        self.hovered = hovered;
        self.hover_anim.set_target(if hovered { 1.0 } else { 0.0 });
    }

    fn on_press(&mut self, pressed: bool) {
        self.pressed = pressed;
    }

    fn on_focus(&mut self, focused: bool) {
        self.focused = focused;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framework::{Component, Event, MouseButton};
    use std::cell::Cell;
    use std::rc::Rc;

    fn make_slider(id: &str) -> Slider {
        Slider::new(id)
    }

    #[test]
    fn test_slider_creation() {
        let s = make_slider("sl1");
        assert_eq!(s.id(), "sl1");
        assert_eq!(s.value, 0.5);
        assert_eq!(s.min, 0.0);
        assert_eq!(s.max, 1.0);
        assert_eq!(s.step, 0.01);
    }

    #[test]
    fn test_slider_range_builder() {
        let s = Slider::new("sl1").range(0.0, 100.0);
        assert_eq!(s.min, 0.0);
        assert_eq!(s.max, 100.0);
    }

    #[test]
    fn test_slider_value_builder() {
        let s = Slider::new("sl1").range(0.0, 100.0).value(50.0);
        assert_eq!(s.value, 50.0);
    }

    #[test]
    fn test_slider_value_clamping() {
        let s = Slider::new("sl1").range(0.0, 100.0).value(200.0);
        assert_eq!(s.value, 100.0);

        let s = Slider::new("sl1").range(0.0, 100.0).value(-10.0);
        assert_eq!(s.value, 0.0);
    }

    #[test]
    fn test_slider_set_value() {
        let mut s = make_slider("sl1");
        s.set_value(0.75);
        assert_eq!(s.value, 0.75);

        s.set_value(2.0);
        assert_eq!(s.value, 1.0);

        s.set_value(-1.0);
        assert_eq!(s.value, 0.0);
    }

    #[test]
    fn test_slider_format_value() {
        let mut s = make_slider("sl1");

        s.step = 1.0;
        s.value = 42.0;
        assert_eq!(s.format_value(), "42");

        s.step = 0.1;
        s.value = 42.3;
        assert_eq!(s.format_value(), "42.3");

        s.step = 0.01;
        s.value = 42.35;
        assert_eq!(s.format_value(), "42.35");
    }

    #[test]
    fn test_slider_value_from_pos() {
        let mut s = Slider::new("sl1").range(0.0, 100.0);
        s.base.rect = Rect::new(100.0, 0.0, 300.0, 32.0);
        s.step = 1.0;

        let v_start = s.value_from_pos(100.0);
        let v_end = s.value_from_pos(400.0);
        let v_mid = s.value_from_pos(250.0);

        assert!(v_start <= 1.0, "v_start={} should be <= 1.0", v_start);
        assert!(v_end >= 95.0, "v_end={} should be >= 95.0", v_end);
        assert!(
            v_mid > 35.0 && v_mid < 65.0,
            "v_mid={} should be ~50",
            v_mid
        );
    }

    #[test]
    fn test_slider_drag() {
        let mut s = make_slider("sl1");
        s.base.rect = Rect::new(0.0, 0.0, 300.0, 32.0);

        // Mouse down on track
        let events = vec![Event::MouseDown {
            x: 150.0,
            y: 16.0,
            button: MouseButton::Left,
        }];
        s.update(0.0, &events);
        assert!(s.dragging);

        // Mouse move while dragging
        let events = vec![Event::MouseMove { x: 200.0, y: 16.0 }];
        let actions = s.update(0.0, &events);
        assert!(actions.len() > 0); // Should fire ValueChanged

        // Mouse up
        let events = vec![Event::MouseUp {
            x: 200.0,
            y: 16.0,
            button: MouseButton::Left,
        }];
        s.update(0.0, &events);
        assert!(!s.dragging);
    }

    #[test]
    fn test_slider_on_change_callback() {
        let mut s = make_slider("sl1");
        s.base.rect = Rect::new(0.0, 0.0, 300.0, 32.0);

        let last_val = Rc::new(Cell::new(0.0f32));
        let v = Rc::clone(&last_val);
        s.on_change = Some(Box::new(move |val| {
            v.set(val);
        }));

        let events = vec![Event::MouseDown {
            x: 200.0,
            y: 16.0,
            button: MouseButton::Left,
        }];
        s.update(0.0, &events);
        assert!(last_val.get() > 0.0);
    }
}
