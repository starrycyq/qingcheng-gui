use crate::framework::{
    Action, Animation, ComponentBase, Easing, Event, Interactive, Key, MouseButton, Rect, Rgba,
    Shadow, Style,
};
use crate::impl_component_base;
use crate::renderer::Renderer;
use crate::text::TextStyle as RenderTextStyle;

/// 涟漪效果
#[derive(Clone, Debug)]
struct Ripple {
    x: f32,
    y: f32,
    radius: f32,
    max_radius: f32,
    opacity: f32,
    initial_opacity: f32,
    animation: Animation,
}

impl Ripple {
    fn new(x: f32, y: f32, max_radius: f32) -> Self {
        let mut anim = Animation::new(0.0);
        anim.duration = 0.35;
        anim.easing = Easing::EaseOutCubic;
        anim.set_target(1.0);

        Self {
            x,
            y,
            radius: 0.0,
            max_radius,
            opacity: 0.2,
            initial_opacity: 0.2,
            animation: anim,
        }
    }

    fn update(&mut self, dt: f32) {
        self.animation.update(dt);
        let t = self.animation.value();
        self.radius = self.max_radius * t;
        self.opacity = self.initial_opacity * (1.0 - t);
    }

    fn is_done(&self) -> bool {
        self.animation.is_done()
    }
}

pub struct Button {
    pub base: ComponentBase,
    text: String,
    hovered: bool,
    pressed: bool,
    focused: bool,
    disabled: bool,
    hover_anim: Animation,
    press_anim: Animation,
    focus_anim: Animation,
    ripples: Vec<Ripple>,
    on_click: Option<Box<dyn Fn() + 'static>>,
    /// 是否启用涟漪效果
    enable_ripple: bool,
    /// 图标（可选）
    icon: Option<String>,
}

impl Button {
    pub fn new(id: &str, text: &str) -> Self {
        let mut base = ComponentBase::new(id).with_size(120.0, 40.0);
        base.style = crate::framework::style::presets::qingcheng_flame();

        let mut hover_anim = Animation::new(0.0);
        hover_anim.duration = 0.2;
        hover_anim.easing = Easing::EaseOutQuad;

        let mut press_anim = Animation::new(0.0);
        press_anim.duration = 0.15;
        press_anim.easing = Easing::EaseOutQuad;

        let mut focus_anim = Animation::new(0.0);
        focus_anim.duration = 0.2;
        focus_anim.easing = Easing::EaseOutQuad;

        Self {
            base,
            text: text.to_string(),
            hovered: false,
            pressed: false,
            focused: false,
            disabled: false,
            hover_anim,
            press_anim,
            focus_anim,
            ripples: Vec::new(),
            on_click: None,
            enable_ripple: true,
            icon: None,
        }
    }

    #[allow(dead_code)]
    pub fn with_style(mut self, style: Style) -> Self {
        self.base.style = style;
        self
    }

    #[allow(dead_code)]
    pub fn with_rect(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.base.rect = Rect::new(x, y, w, h);
        self.base.relative_rect = Rect::new(x, y, w, h);
        // 必须同步 size：flex 布局读 size_hint（优先 base.size），只写 rect
        // 会让 with_rect 的宽高在默认布局里被静默忽略。
        if w > 0.0 || h > 0.0 {
            self.base.size = crate::framework::Size::new(w, h);
        }
        self
    }

    /// 链式设置尺寸（flex 布局下 width/height 为 0 表示 auto 拉伸）
    pub fn with_size(mut self, w: f32, h: f32) -> Self {
        self.base.size = crate::framework::Size::new(w, h);
        self
    }

    pub fn on_click<F: Fn() + 'static>(mut self, f: F) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }

    #[allow(dead_code)]
    pub fn with_disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[allow(dead_code)]
    pub fn with_ripple(mut self, enable: bool) -> Self {
        self.enable_ripple = enable;
        self
    }

    #[allow(dead_code)]
    pub fn with_icon(mut self, icon: &str) -> Self {
        self.icon = Some(icon.to_string());
        self
    }

    #[allow(dead_code)]
    pub fn text(&self) -> &str {
        &self.text
    }

    #[allow(dead_code)]
    pub fn set_text(&mut self, text: String) {
        self.text = text;
    }

    #[allow(dead_code)]
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
    }

    fn add_ripple(&mut self, x: f32, y: f32) {
        if !self.enable_ripple || self.disabled {
            return;
        }
        let rect = self.base.rect;
        let max_radius = (rect.w.max(rect.h)) * 0.4;
        self.ripples.push(Ripple::new(x, y, max_radius));
    }

    fn update_ripples(&mut self, dt: f32) {
        for ripple in &mut self.ripples {
            ripple.update(dt);
        }
        self.ripples.retain(|r| !r.is_done());
    }

    fn current_background(&self, style: &Style) -> Rgba {
        let hover_t = self.hover_anim.value();
        let press_t = self.press_anim.value();

        if self.disabled {
            return style.background.with_alpha(style.background.a * 0.5);
        }

        if press_t > 0.01 {
            let active_bg = style.active_background.unwrap_or(style.background);
            Rgba::new(
                style.background.r + (active_bg.r - style.background.r) * press_t,
                style.background.g + (active_bg.g - style.background.g) * press_t,
                style.background.b + (active_bg.b - style.background.b) * press_t,
                style.background.a + (active_bg.a - style.background.a) * press_t,
            )
        } else if hover_t > 0.01 {
            let hover_bg = style.hover_background.unwrap_or(style.background);
            Rgba::new(
                style.background.r + (hover_bg.r - style.background.r) * hover_t,
                style.background.g + (hover_bg.g - style.background.g) * hover_t,
                style.background.b + (hover_bg.b - style.background.b) * hover_t,
                style.background.a + (hover_bg.a - style.background.a) * hover_t,
            )
        } else {
            style.background
        }
    }
}

impl_component_base!(Button {
    fn has_active_animations(&self) -> bool {
        self.base.opacity.is_active()
            || self.base.scale.is_active()
            || self.hover_anim.is_active()
            || self.press_anim.is_active()
            || self.focus_anim.is_active()
            || !self.ripples.is_empty()
    }

    fn size_hint(&self) -> crate::framework::Size {
        if self.base.size.width > 0.0 || self.base.size.height > 0.0 {
            return self.base.size.clone();
        }
        if self.base.rect.w > 0.0 || self.base.rect.h > 0.0 {
            return crate::framework::Size::new(self.base.rect.w, self.base.rect.h);
        }
        crate::framework::Size::new(120.0, 40.0)
    }

    fn is_focusable(&self) -> bool {
        !self.disabled
    }

    fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        self.focus_anim.set_target(if focused { 1.0 } else { 0.0 });
        if !focused {
            self.pressed = false;
            self.press_anim.set_target(0.0);
        }
    }

    fn update(&mut self, dt: f32, events: &[Event]) -> Vec<Action> {
        // 动画必须无条件推进：若在按下动画进行中被禁用，提前 return 会把状态
        // 永久冻结在按下/高亮态。
        self.base.update_animations(dt);
        self.hover_anim.update(dt);
        self.press_anim.update(dt);
        self.focus_anim.update(dt);
        self.update_ripples(dt);

        if self.disabled {
            // 仍需响应释放兜底，避免禁用前遗留按下态
            for event in events {
                if matches!(event, Event::PointerRelease) {
                    self.pressed = false;
                    self.press_anim.set_target(0.0);
                }
            }
            return Vec::new();
        }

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
                        self.press_anim.set_target(1.0);
                        self.add_ripple(*x, *y);
                    }
                }
                Event::MouseUp {
                    x,
                    y,
                    button: MouseButton::Left,
                } => {
                    let was_pressed = self.pressed;
                    self.pressed = false;
                    self.press_anim.set_target(0.0);
                    if was_pressed && rect.contains(*x, *y) {
                        if let Some(ref cb) = self.on_click {
                            cb();
                        }
                        actions.push(Action::Clicked {
                            component_id: self.base.id.clone(),
                        });
                    }
                }
                Event::KeyDown { key, .. } => {
                    // 键盘激活：聚焦时 Enter/Space 触发点击（Tab 导航后可操作）
                    if self.focused && matches!(key, Key::Enter | Key::Space) {
                        self.press_anim.set_target(1.0);
                        if let Some(ref cb) = self.on_click {
                            cb();
                        }
                        actions.push(Action::Clicked {
                            component_id: self.base.id.clone(),
                        });
                        self.press_anim.set_target(0.0);
                    }
                }
                Event::PointerRelease => {
                    // 鼠标在组件外/窗口外松开时收不到 MouseUp，靠广播兜底复位
                    self.pressed = false;
                    self.press_anim.set_target(0.0);
                }
                _ => {}
            }
        }

        actions
    }

    fn render(&self, renderer: &mut Renderer) {
        if !self.base.visible {
            return;
        }

        let rect = self.base.effective_rect();
        let style = &self.base.style;
        let alpha = if self.disabled {
            self.base.effective_opacity() * 0.6
        } else {
            self.base.effective_opacity()
        };

        let hover_t = self.hover_anim.value();
        let press_t = self.press_anim.value();
        let focus_t = self.focus_anim.value();

        let press_scale = 1.0 - press_t * 0.04;
        let hover_scale = 1.0 + hover_t * 0.02;
        let scale = press_scale * hover_scale;

        let sw = rect.w * scale;
        let sh = rect.h * scale;
        let sx = rect.x + (rect.w - sw) / 2.0;
        let sy = rect.y + (rect.h - sh) / 2.0;

        // 阴影
        let shadow = if press_t > 0.01 {
            Shadow::none()
        } else if hover_t > 0.01 && style.hover_shadow.is_some() {
            style.hover_shadow.unwrap_or(style.shadow)
        } else {
            style.shadow
        };

        if shadow.blur > 0.0 && !self.disabled {
            let shadow_alpha = shadow.color.a * alpha * (0.6 + hover_t * 0.4);
            let base_x = sx + shadow.offset_x;
            let base_y = sy + shadow.offset_y;

            let blur_layers = [
                (4.0, 0.08),
                (3.0, 0.12),
                (2.0, 0.18),
                (1.0, 0.25),
            ];

            for (offset, alpha_mult) in blur_layers.iter() {
                let layer_alpha = shadow_alpha * alpha_mult;
                if layer_alpha > 0.01 {
                    renderer.draw_rounded_rect(
                        base_x + offset * 0.5,
                        base_y + offset,
                        sw,
                        sh,
                        style.corner_radius,
                        [shadow.color.r, shadow.color.g, shadow.color.b, layer_alpha],
                    );
                }
            }
        }

        // 主背景
        let bg = self.current_background(style);
        // 透明背景（ghost 按钮）用主题感知页面背景
        let bg = if bg.a < 0.01 {
            crate::framework::qingcheng::bg_primary(self.base.theme)
        } else {
            bg
        };
        renderer.draw_rounded_rect(
            sx,
            sy,
            sw,
            sh,
            style.corner_radius,
            [bg.r, bg.g, bg.b, bg.a * alpha],
        );

        // 涟漪效果（裁剪到按钮范围内，避免扩散到相邻控件）
        if self.ripples.iter().any(|r| r.opacity > 0.01) {
            renderer.push_clip(rect.x, rect.y, rect.w, rect.h);
            for ripple in &self.ripples {
                if ripple.opacity > 0.01 {
                    renderer.draw_circle(
                        ripple.x,
                        ripple.y,
                        ripple.radius,
                        [1.0, 1.0, 1.0, ripple.opacity * alpha],
                    );
                }
            }
            renderer.pop_clip();
        }

        // 顶部高光
        let highlight_alpha = if press_t > 0.01 {
            0.02
        } else if hover_t > 0.01 {
            0.12
        } else {
            0.06
        };

        renderer.draw_rounded_rect(
            sx + 1.0,
            sy + 1.0,
            sw - 2.0,
            (sh * 0.35).min(12.0),
            style.corner_radius * 0.9,
            [1.0, 1.0, 1.0, highlight_alpha * alpha],
        );

        // 边框
        if style.border.width > 0.0 {
            let border_color = if hover_t > 0.01 && style.hover_border.is_some() && !self.disabled
            {
                style.hover_border.unwrap_or(style.border).color
            } else {
                style.border.color
            };
            renderer.draw_rounded_rect_border(
                sx,
                sy,
                sw,
                sh,
                style.corner_radius,
                style.border.width,
                [
                    border_color.r,
                    border_color.g,
                    border_color.b,
                    border_color.a * alpha,
                ],
            );
        }

        // 焦点环
        if focus_t > 0.01 && !self.disabled {
            let focus_padding = 2.0;
            let focus_alpha = focus_t * 0.5;
            let ring_color = style.focus_ring
                .unwrap_or(crate::framework::qingcheng::flame::C500);
            renderer.draw_rounded_rect_border(
                sx - focus_padding,
                sy - focus_padding,
                sw + focus_padding * 2.0,
                sh + focus_padding * 2.0,
                style.corner_radius + focus_padding,
                2.0,
                [ring_color.r, ring_color.g, ring_color.b, focus_alpha * alpha],
            );
        }

        // 文字渲染
        let text_style = RenderTextStyle {
            size: style.text_style.size,
            color: [
                style.foreground.r,
                style.foreground.g,
                style.foreground.b,
                style.foreground.a * alpha,
            ],
            font_style: style.text_style.font_style,
            shadow: None,
            outline: None,
            letter_spacing: style.text_style.letter_spacing,
            line_height: 1.0,
            underline: false,
            underline_color: [0.0, 0.0, 0.0, 0.0],
            glow: None,
            gradient: None,
        };

        let (tw, th) = renderer.text_renderer.measure_text(
            &self.text,
            style.text_style.size,
            &style.text_style.font_family,
            style.text_style.font_style,
            style.text_style.letter_spacing,
        );

        let tx = sx + (sw - tw) / 2.0;
        let ty = sy + (sh - th) / 2.0;
        renderer.draw_text(&self.text, tx, ty, &text_style);
    }
});

impl Interactive for Button {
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
        if !self.disabled {
            self.hovered = hovered;
            self.hover_anim.set_target(if hovered { 1.0 } else { 0.0 });
        }
    }

    fn on_press(&mut self, pressed: bool) {
        if !self.disabled {
            self.pressed = pressed;
            self.press_anim.set_target(if pressed { 1.0 } else { 0.0 });
        }
    }

    fn on_focus(&mut self, focused: bool) {
        self.focused = focused;
        self.focus_anim.set_target(if focused { 1.0 } else { 0.0 });
    }

    fn on_click(&mut self) -> Vec<Action> {
        if !self.disabled {
            vec![Action::Clicked {
                component_id: self.base.id.clone(),
            }]
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framework::{Component, Event, Key, Modifiers, MouseButton};
    use std::cell::Cell;
    use std::rc::Rc;

    fn make_button(id: &str) -> Button {
        Button::new(id, "Test")
    }

    #[test]
    fn test_button_creation() {
        let btn = make_button("btn1");
        assert_eq!(btn.id(), "btn1");
        assert!(!btn.hovered);
        assert!(!btn.pressed);
        assert!(!btn.focused);
        assert!(!btn.disabled);
        assert!(btn.on_click.is_none());
    }

    #[test]
    fn test_button_hover() {
        let mut btn = make_button("btn1");
        btn.base.rect = Rect::new(0.0, 0.0, 120.0, 40.0);

        let events = vec![Event::MouseMove { x: 50.0, y: 20.0 }];
        btn.update(0.0, &events);
        assert!(btn.hovered);

        let events = vec![Event::MouseMove { x: 200.0, y: 20.0 }];
        btn.update(0.0, &events);
        assert!(!btn.hovered);
    }

    #[test]
    fn test_button_click_on_mouseup() {
        let mut btn = make_button("btn1");
        btn.base.rect = Rect::new(0.0, 0.0, 120.0, 40.0);

        let events = vec![Event::MouseDown {
            x: 60.0,
            y: 20.0,
            button: MouseButton::Left,
        }];
        let actions = btn.update(0.0, &events);
        assert!(btn.pressed);
        assert!(actions.is_empty());

        let events = vec![Event::MouseUp {
            x: 60.0,
            y: 20.0,
            button: MouseButton::Left,
        }];
        let actions = btn.update(0.0, &events);
        assert!(!btn.pressed);
        assert_eq!(actions.len(), 1);
        assert!(matches!(actions[0], Action::Clicked { .. }));
    }

    #[test]
    fn test_button_click_outside_no_fire() {
        let mut btn = make_button("btn1");
        btn.base.rect = Rect::new(0.0, 0.0, 120.0, 40.0);

        let events = vec![Event::MouseDown {
            x: 60.0,
            y: 20.0,
            button: MouseButton::Left,
        }];
        btn.update(0.0, &events);

        let events = vec![Event::MouseUp {
            x: 200.0,
            y: 200.0,
            button: MouseButton::Left,
        }];
        let actions = btn.update(0.0, &events);
        assert!(!btn.pressed);
        assert!(actions.is_empty());
    }

    #[test]
    fn test_button_on_click_callback() {
        let mut btn = make_button("btn1");
        btn.base.rect = Rect::new(0.0, 0.0, 120.0, 40.0);

        let called = Rc::new(Cell::new(false));
        let called_clone = Rc::clone(&called);
        btn.on_click = Some(Box::new(move || {
            called_clone.set(true);
        }));

        let events = vec![
            Event::MouseDown {
                x: 60.0,
                y: 20.0,
                button: MouseButton::Left,
            },
            Event::MouseUp {
                x: 60.0,
                y: 20.0,
                button: MouseButton::Left,
            },
        ];
        btn.update(0.0, &events);
        assert!(called.get());
    }

    #[test]
    fn test_button_keyboard_activation() {
        // Tab 聚焦后 Enter/Space 触发点击
        let mut btn = make_button("btn1");
        btn.base.rect = Rect::new(0.0, 0.0, 120.0, 40.0);
        btn.focused = true;

        let called = Rc::new(Cell::new(false));
        let called_clone = Rc::clone(&called);
        btn.on_click = Some(Box::new(move || {
            called_clone.set(true);
        }));

        let events = vec![Event::KeyDown {
            key: Key::Enter,
            modifiers: Modifiers::default(),
        }];
        let actions = btn.update(0.0, &events);
        assert!(called.get());
        assert_eq!(actions.len(), 1);
        assert!(matches!(actions[0], Action::Clicked { .. }));

        // Space 同样触发
        let called2 = Rc::new(Cell::new(false));
        let called2_clone = Rc::clone(&called2);
        btn.on_click = Some(Box::new(move || {
            called2_clone.set(true);
        }));
        let events = vec![Event::KeyDown {
            key: Key::Space,
            modifiers: Modifiers::default(),
        }];
        let actions = btn.update(0.0, &events);
        assert!(called2.get());
        assert_eq!(actions.len(), 1);
    }

    #[test]
    fn test_button_disabled_blocks_click() {
        let mut btn = make_button("btn1");
        btn.base.rect = Rect::new(0.0, 0.0, 120.0, 40.0);
        btn.disabled = true;

        let events = vec![
            Event::MouseDown {
                x: 60.0,
                y: 20.0,
                button: MouseButton::Left,
            },
            Event::MouseUp {
                x: 60.0,
                y: 20.0,
                button: MouseButton::Left,
            },
        ];
        let actions = btn.update(0.0, &events);
        assert!(actions.is_empty());
    }

    #[test]
    fn test_button_size_hint() {
        let btn = make_button("btn1");
        let hint = btn.size_hint();
        assert_eq!(hint.width, 120.0);
        assert_eq!(hint.height, 40.0);
    }

    #[test]
    fn test_button_interactive_on_click() {
        let mut btn = make_button("btn1");
        btn.disabled = false;
        let actions = Interactive::on_click(&mut btn);
        assert_eq!(actions.len(), 1);

        btn.disabled = true;
        let actions = Interactive::on_click(&mut btn);
        assert!(actions.is_empty());
    }
}
