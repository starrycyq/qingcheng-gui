use crate::framework::{
    Animation, ComponentBase, Event, Interactive, MouseButton, Padding, Rect, Rgba, Size, Style,
};
use crate::impl_component_base;
use crate::renderer::Renderer;
use crate::text::TextStyle as RenderTextStyle;

pub struct Checkbox {
    pub base: ComponentBase,
    label: String,
    checked: bool,
    hovered: bool,
    pressed: bool,
    focused: bool,
    check_anim: Animation,
    hover_anim: Animation,
    on_toggle: Option<Box<dyn Fn(bool) + 'static>>,
}

impl Checkbox {
    pub fn new(id: &str, label: &str) -> Self {
        use crate::framework::qingcheng;
        let mut base = ComponentBase::new(id);
        // 不预设固定尺寸，让 size_hint 根据文字动态计算
        base.size = Size::new(0.0, 0.0);
        base.style = Style::default()
            .background(Rgba::TRANSPARENT)
            .foreground(qingcheng::neutral::C600)
            .corner_radius(qingcheng::RADIUS_SM)
            .padding(Padding::all(0.0));

        Self {
            base,
            label: label.to_string(),
            checked: false,
            hovered: false,
            pressed: false,
            focused: false,
            check_anim: Animation::new(0.0),
            hover_anim: Animation::new(0.0),
            on_toggle: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self.check_anim = Animation::new(if checked { 1.0 } else { 0.0 });
        self
    }

    #[allow(dead_code)]
    pub fn with_rect(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.base.rect = Rect::new(x, y, w, h);
        self.base.relative_rect = Rect::new(x, y, w, h);
        if w > 0.0 || h > 0.0 {
            self.base.size = Size::new(w, h);
        }
        self
    }

    /// 链式设置尺寸（与 Button 一致；回调按值消费 self，须在回调前调用）
    pub fn with_size(mut self, w: f32, h: f32) -> Self {
        self.base.size = Size::new(w, h);
        self
    }

    pub fn on_toggle<F: Fn(bool) + 'static>(mut self, f: F) -> Self {
        self.on_toggle = Some(Box::new(f));
        self
    }

    #[allow(dead_code)]
    pub fn is_checked(&self) -> bool {
        self.checked
    }

    #[allow(dead_code)]
    pub fn set_checked(&mut self, checked: bool) {
        if self.checked != checked {
            self.checked = checked;
            self.check_anim.set_target(if checked { 1.0 } else { 0.0 });
        }
    }
}

impl_component_base!(Checkbox {
    fn has_active_animations(&self) -> bool {
        self.base.opacity.is_active()
            || self.base.scale.is_active()
            || self.check_anim.is_active()
            || self.hover_anim.is_active()
    }

    fn size_hint(&self) -> Size {
        // 如果明确设置了 size 且有效，优先使用
        if self.base.size.width > 0.0 || self.base.size.height > 0.0 {
            return self.base.size.clone();
        }
        // 否则使用 rect 的尺寸
        if self.base.rect.w > 0.0 || self.base.rect.h > 0.0 {
            return Size::new(self.base.rect.w, self.base.rect.h);
        }
        // 根据文字计算默认尺寸（中文字符按 14px 宽度，英文按 8px）
        let text_width: f32 = self.label.chars().map(|c| {
            if (c as u32) > 127 { 14.0 } else { 8.0 }
        }).sum();
        Size::new(20.0 + 10.0 + text_width + 8.0, 32.0)
    }

    fn is_focusable(&self) -> bool {
        true
    }

    fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        if !focused {
            self.pressed = false;
        }
    }

    fn update(&mut self, dt: f32, events: &[Event]) -> Vec<crate::framework::Action> {
        self.base.update_animations(dt);
        self.check_anim.update(dt);
        self.hover_anim.update(dt);

        let mut actions = Vec::new();
        let rect = self.base.rect;

        for event in events {
            match event {
                Event::MouseMove { x, y } => {
                    let was_hovered = self.hovered;
                    self.hovered = rect.contains(*x, *y);
                    if self.hovered != was_hovered {
                        self.hover_anim
                            .set_target(if self.hovered { 1.0 } else { 0.0 });
                    }
                }
                Event::MouseDown {
                    x,
                    y,
                    button: MouseButton::Left,
                } => {
                    if rect.contains(*x, *y) {
                        self.pressed = true;
                    }
                }
                Event::MouseUp {
                    x,
                    y,
                    button: MouseButton::Left,
                } => {
                    let was_pressed = self.pressed;
                    self.pressed = false;
                    if was_pressed && rect.contains(*x, *y) {
                        self.checked = !self.checked;
                        self.check_anim
                            .set_target(if self.checked { 1.0 } else { 0.0 });
                        actions.push(crate::framework::Action::Toggled {
                            component_id: self.base.id.clone(),
                            state: self.checked,
                        });
                        if let Some(ref cb) = self.on_toggle {
                            cb(self.checked);
                        }
                    }
                }
                Event::PointerRelease => {
                    // 释放兜底：鼠标在组件外松开时 MouseUp 不会送达
                    self.pressed = false;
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
        let style = &self.base.style;
        let alpha = self.base.effective_opacity();
        let hover_t = self.hover_anim.value();
        let check_t = self.check_anim.value();

        // 勾选框尺寸固定 20x20
        let box_size = 20.0f32;
        let box_x = rect.x;
        let box_y = rect.y + (rect.h - box_size) / 2.0;

        // 勾选框背景
        let box_bg = if self.checked {
            qingcheng::flame::C500.with_alpha(alpha)
        } else if hover_t > 0.01 {
            qingcheng::neutral::C50.with_alpha(alpha)
        } else {
            qingcheng::neutral::C0.with_alpha(alpha)
        };

        renderer.draw_rounded_rect(box_x, box_y, box_size, box_size, qingcheng::RADIUS_SM, box_bg.to_array());

        // 勾选框边框
        let border_color = if self.checked {
            qingcheng::flame::C500.with_alpha(alpha)
        } else if hover_t > 0.01 {
            qingcheng::neutral::C400.with_alpha(alpha)
        } else {
            qingcheng::neutral::C300.with_alpha(alpha)
        };
        renderer.draw_rounded_rect_border(
            box_x, box_y, box_size, box_size, qingcheng::RADIUS_SM, 1.5,
            border_color.to_array(),
        );

        // 勾选标记 - 白色对勾
        if check_t > 0.01 {
            let check_color = Rgba::new(1.0, 1.0, 1.0, alpha * check_t);

            let padding = box_size * 0.22;
            let cx = box_x + box_size / 2.0;
            let cy = box_y + box_size / 2.0;
            let s = (box_size / 2.0 - padding) * check_t;

            // 绘制对勾（两条线段）
            renderer.add_tri_custom(
                cx - s * 0.5,
                cy + s * 0.05,
                cx - s * 0.9,
                cy - s * 0.35,
                cx - s * 0.1,
                cy + s * 0.45,
                check_color.to_array(),
            );
            renderer.add_tri_custom(
                cx - s * 0.5,
                cy + s * 0.05,
                cx - s * 0.1,
                cy + s * 0.45,
                cx + s * 0.8,
                cy - s * 0.45,
                check_color.to_array(),
            );
        }

        // 标签文字
        if !self.label.is_empty() {
            let text_style = RenderTextStyle {
                size: 14.0,
                color: [
                    style.foreground.r,
                    style.foreground.g,
                    style.foreground.b,
                    style.foreground.a * alpha,
                ],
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
            let (_, th) = renderer.text_renderer.measure_text(
                &self.label, 14.0, "",
                crate::text::FontStyle::Regular, 0.0,
            );
            let label_x = box_x + box_size + 10.0;
            let label_y = rect.y + (rect.h - th) / 2.0;
            renderer.draw_text(&self.label, label_x, label_y, &text_style);
        }
    }
});

impl Interactive for Checkbox {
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
    use crate::framework::{Action, Component, Event, MouseButton};
    use std::cell::Cell;
    use std::rc::Rc;

    fn make_checkbox(id: &str, label: &str) -> Checkbox {
        Checkbox::new(id, label)
    }

    #[test]
    fn test_checkbox_creation() {
        let cb = make_checkbox("cb1", "Agree");
        assert_eq!(cb.id(), "cb1");
        assert!(!cb.checked);
        assert!(!cb.hovered);
        assert!(!cb.pressed);
    }

    #[test]
    fn test_checkbox_checked_builder() {
        let cb = Checkbox::new("cb1", "Agree").checked(true);
        assert!(cb.checked);
        assert_eq!(cb.check_anim.value(), 1.0);
    }

    #[test]
    fn test_checkbox_set_checked() {
        let mut cb = make_checkbox("cb1", "Agree");
        cb.set_checked(true);
        assert!(cb.checked);

        cb.set_checked(false);
        assert!(!cb.checked);

        cb.set_checked(false);
        assert!(!cb.checked);
    }

    #[test]
    fn test_checkbox_toggle_on_click() {
        let mut cb = make_checkbox("cb1", "Agree");
        cb.base.rect = Rect::new(0.0, 0.0, 200.0, 32.0);

        let events = vec![Event::MouseDown {
            x: 10.0,
            y: 16.0,
            button: MouseButton::Left,
        }];
        cb.update(0.0, &events);
        assert!(cb.pressed);
        assert!(!cb.checked);

        let events = vec![Event::MouseUp {
            x: 10.0,
            y: 16.0,
            button: MouseButton::Left,
        }];
        let actions = cb.update(0.0, &events);
        assert!(cb.checked);
        assert_eq!(actions.len(), 1);
        assert!(matches!(actions[0], Action::Toggled { state: true, .. }));
    }

    #[test]
    fn test_checkbox_toggle_callback() {
        let mut cb = make_checkbox("cb1", "Agree");
        cb.base.rect = Rect::new(0.0, 0.0, 200.0, 32.0);

        let last_state = Rc::new(Cell::new(false));
        let s = Rc::clone(&last_state);
        cb.on_toggle = Some(Box::new(move |v| {
            s.set(v);
        }));

        let events = vec![
            Event::MouseDown {
                x: 10.0,
                y: 16.0,
                button: MouseButton::Left,
            },
            Event::MouseUp {
                x: 10.0,
                y: 16.0,
                button: MouseButton::Left,
            },
        ];
        cb.update(0.0, &events);
        assert!(last_state.get());
    }

    #[test]
    fn test_checkbox_hover() {
        let mut cb = make_checkbox("cb1", "Agree");
        cb.base.rect = Rect::new(0.0, 0.0, 200.0, 32.0);

        let events = vec![Event::MouseMove { x: 10.0, y: 16.0 }];
        cb.update(0.0, &events);
        assert!(cb.hovered);

        let events = vec![Event::MouseMove { x: 300.0, y: 300.0 }];
        cb.update(0.0, &events);
        assert!(!cb.hovered);
    }
}
