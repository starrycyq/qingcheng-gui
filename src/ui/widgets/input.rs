use crate::framework::{Animation, ComponentBase, Event, Interactive, Key, Rgba, Size};
use crate::impl_component_base;
use crate::renderer::Renderer;
use crate::text::TextStyle as RenderTextStyle;

pub struct Input {
    pub base: ComponentBase,
    placeholder: String,
    value: String,
    /// IME 预编辑文本（输入法候选状态）
    preedit: String,
    hovered: bool,
    focused: bool,
    cursor_pos: usize,
    #[allow(dead_code)]
    selection_start: Option<usize>,
    placeholder_anim: Animation,
    focus_anim: Animation,
    hover_anim: Animation,
    /// 光标闪烁计时器（秒）
    cursor_blink_timer: f32,
    /// 光标当前是否可见（闪烁toggle）
    cursor_visible: bool,
    on_change: Option<Box<dyn Fn(&str) + 'static>>,
    on_submit: Option<Box<dyn Fn(&str) + 'static>>,
}

impl Input {
    pub fn new(id: &str, placeholder: &str) -> Self {
        let mut base = ComponentBase::new(id).with_size(200.0, 36.0);
        base.style = crate::framework::style::presets::qingcheng_input();

        Self {
            base,
            placeholder: placeholder.to_string(),
            value: String::new(),
            preedit: String::new(),
            hovered: false,
            focused: false,
            cursor_pos: 0,
            selection_start: None,
            placeholder_anim: Animation::new(1.0),
            focus_anim: Animation::new(0.0),
            hover_anim: Animation::new(0.0),
            cursor_blink_timer: 0.0,
            cursor_visible: true,
            on_change: None,
            on_submit: None,
        }
    }

    #[allow(dead_code)]
    pub fn with_rect(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.base.rect = crate::framework::Rect::new(x, y, w, h);
        self.base.relative_rect = crate::framework::Rect::new(x, y, w, h);
        self
    }

    /// 链式设置尺寸（与 Button 一致；回调按值消费 self，须在回调前调用）
    pub fn with_size(mut self, w: f32, h: f32) -> Self {
        self.base.size = crate::framework::Size::new(w, h);
        self
    }

    pub fn with_value(mut self, value: &str) -> Self {
        self.value = value.to_string();
        self.cursor_pos = value.chars().count();
        self
    }

    pub fn on_change<F>(mut self, callback: F) -> Self
    where
        F: Fn(&str) + 'static,
    {
        self.on_change = Some(Box::new(callback));
        self
    }

    pub fn on_submit<F>(mut self, callback: F) -> Self
    where
        F: Fn(&str) + 'static,
    {
        self.on_submit = Some(Box::new(callback));
        self
    }

    #[allow(dead_code)]
    pub fn value(&self) -> &str {
        &self.value
    }

    #[allow(dead_code)]
    pub fn set_value(&mut self, value: &str) {
        self.value = value.to_string();
        self.cursor_pos = value.chars().count();
    }

    /// 将字符索引转换为字节索引
    fn char_to_byte_index(&self, char_idx: usize) -> usize {
        self.value
            .char_indices()
            .nth(char_idx)
            .map(|(byte_idx, _)| byte_idx)
            .unwrap_or(self.value.len())
    }

    fn insert_char(&mut self, ch: char) {
        let byte_idx = self.char_to_byte_index(self.cursor_pos);
        self.value.insert(byte_idx, ch);
        self.cursor_pos += 1;

        if let Some(ref callback) = self.on_change {
            callback(&self.value);
        }
    }

    fn delete_char(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
            let byte_idx = self.char_to_byte_index(self.cursor_pos);
            self.value.remove(byte_idx);

            if let Some(ref callback) = self.on_change {
                callback(&self.value);
            }
        }
    }

    fn submit(&self) {
        if let Some(ref callback) = self.on_submit {
            callback(&self.value);
        }
    }
}

impl_component_base!(Input {
    fn has_active_animations(&self) -> bool {
        self.base.opacity.is_active()
            || self.base.scale.is_active()
            || self.placeholder_anim.is_active()
            || self.focus_anim.is_active()
            || self.hover_anim.is_active()
            || self.focused // 光标闪烁时需要持续渲染
    }

    fn size_hint(&self) -> Size {
        // 如果明确设置了 size 且有效，优先使用
        if self.base.size.width > 0.0 || self.base.size.height > 0.0 {
            return Size::new(self.base.size.width, self.base.size.height);
        }
        // 否则使用 rect 的尺寸
        if self.base.rect.w > 0.0 || self.base.rect.h > 0.0 {
            return Size::new(self.base.rect.w, self.base.rect.h);
        }
        // 默认输入框尺寸
        Size::new(200.0, 40.0)
    }

    /// Component trait 钩子：动态改输入值（外部通过 find_component_mut(id) 调用）
    fn set_value(&mut self, value: &str) {
        self.value = value.to_string();
        self.cursor_pos = value.chars().count();
    }

    fn update(&mut self, dt: f32, events: &[Event]) -> Vec<crate::framework::Action> {
        let mut actions = Vec::new();

        // 更新 base 动画（opacity / scale），否则 effective_opacity 可能不正确
        self.base.update_animations(dt);
        self.placeholder_anim.update(dt);
        self.focus_anim.update(dt);
        self.hover_anim.update(dt);

        // 光标闪烁计时器（仅聚焦时运行）
        if self.focused {
            self.cursor_blink_timer += dt;
            if self.cursor_blink_timer >= 0.53 {
                self.cursor_blink_timer = 0.0;
                self.cursor_visible = !self.cursor_visible;
            }
        }

        let target_placeholder = if self.value.is_empty() && !self.focused {
            1.0
        } else {
            0.0
        };
        self.placeholder_anim.set_target(target_placeholder);

        let target_focus = if self.focused { 1.0 } else { 0.0 };
        self.focus_anim.set_target(target_focus);

        for event in events {
            match event {
                Event::MouseMove { x, y } => {
                    let was_hovered = self.hovered;
                    self.hovered = self.hit_test((*x, *y));
                    if was_hovered != self.hovered {
                        self.on_hover(self.hovered);
                        self.hover_anim.set_target(if self.hovered { 1.0 } else { 0.0 });
                    }
                }
                Event::MouseDown { x, y, .. } => {
                    let hit = self.hit_test((*x, *y));
                    if hit {
                        self.on_focus(true);
                        // 重置光标为可见状态
                        self.cursor_blink_timer = 0.0;
                        self.cursor_visible = true;
                        actions.push(crate::framework::Action::RequestFocus {
                            component_id: self.id().to_string(),
                        });
                    } else {
                        self.on_focus(false);
                    }
                }
                Event::CharInput { ch } => {
                    if self.focused {
                        self.insert_char(*ch);
                        // 输入时重置光标为可见状态
                        self.cursor_blink_timer = 0.0;
                        self.cursor_visible = true;
                    }
                }
                Event::KeyDown { key, .. } => {
                    if self.focused {
                        match key {
                            Key::Backspace => {
                                self.delete_char();
                                self.cursor_blink_timer = 0.0;
                                self.cursor_visible = true;
                            }
                            Key::Enter => self.submit(),
                            _ => {}
                        }
                    }
                }
                Event::ImePreedit { text } => {
                    if self.focused {
                        self.preedit = text.clone();
                        self.cursor_blink_timer = 0.0;
                        self.cursor_visible = true;
                    }
                }
                Event::ImeCommit { text } => {
                    if self.focused {
                        self.preedit.clear();
                        for ch in text.chars() {
                            self.insert_char(ch);
                        }
                        self.cursor_blink_timer = 0.0;
                        self.cursor_visible = true;
                    }
                }
                Event::ImeDisabled => {
                    self.preedit.clear();
                }
                _ => {}
            }
        }

        actions
    }

    fn render(&self, renderer: &mut Renderer) {
        let rect = self.base.rect;
        let style = &self.base.style;
        let opacity = self.base.effective_opacity();
        let hover_t = self.hover_anim.value();
        let focus_t = self.focus_anim.value();

        // 背景 - hover 时有轻微变化，focus 时使用 focus_background
        let bg = if focus_t > 0.01 {
            let focus_bg = style.focus_background.unwrap_or(style.background.lighten(0.03));
            Rgba::new(
                style.background.r + (focus_bg.r - style.background.r) * focus_t,
                style.background.g + (focus_bg.g - style.background.g) * focus_t,
                style.background.b + (focus_bg.b - style.background.b) * focus_t,
                style.background.a * opacity,
            )
        } else if hover_t > 0.01 {
            let hover_bg = style.hover_background.unwrap_or(style.background.darken(0.01));
            Rgba::new(
                style.background.r + (hover_bg.r - style.background.r) * hover_t,
                style.background.g + (hover_bg.g - style.background.g) * hover_t,
                style.background.b + (hover_bg.b - style.background.b) * hover_t,
                style.background.a * opacity,
            )
        } else {
            // 主题感知：浅色默认白底，暗色主题用深色卡片背景
            if style.background.a < 0.01 {
                crate::framework::qingcheng::bg_primary(self.base.theme).with_alpha(opacity)
            } else if style.background.r > 0.95 && style.background.g > 0.95 && style.background.b > 0.95 {
                crate::framework::qingcheng::bg_secondary(self.base.theme).with_alpha(opacity)
            } else {
                style.background.with_alpha(opacity)
            }
        };
        renderer.draw_rounded_rect(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            style.corner_radius,
            bg.to_array(),
        );

        // 边框 - 聚焦时使用 focus_border，带动画过渡
        let base_border = style.border.color;
        let hover_border = style.hover_border
            .map(|b| b.color)
            .unwrap_or_else(|| base_border.lighten(0.15));
        let focus_border = style.focus_border
            .map(|b| b.color)
            .unwrap_or(crate::framework::qingcheng::flame::C500);
        let focus_border_width = style.focus_border
            .map(|b| b.width)
            .unwrap_or(style.border.width);

        let border_color = if focus_t > 0.01 {
            Rgba::new(
                hover_border.r + (focus_border.r - hover_border.r) * focus_t,
                hover_border.g + (focus_border.g - hover_border.g) * focus_t,
                hover_border.b + (focus_border.b - hover_border.b) * focus_t,
                (hover_border.a + (focus_border.a - hover_border.a) * focus_t) * opacity,
            )
        } else if hover_t > 0.01 {
            Rgba::new(
                base_border.r + (hover_border.r - base_border.r) * hover_t,
                base_border.g + (hover_border.g - base_border.g) * hover_t,
                base_border.b + (hover_border.b - base_border.b) * hover_t,
                base_border.a * opacity,
            )
        } else {
            base_border.with_alpha(opacity)
        };

        // 聚焦时边框加粗
        let border_width = if focus_t > 0.01 {
            style.border.width + (focus_border_width - style.border.width) * focus_t
        } else {
            style.border.width
        };
        renderer.draw_rounded_rect_border(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            style.corner_radius,
            border_width,
            border_color.to_array(),
        );

        let padding = &style.padding;
        let content_x = rect.x + padding.left;
        let content_y = rect.y + padding.top;
        let content_h = rect.h - padding.top - padding.bottom;

        // 测量文本高度用于垂直居中（临时借用，不持有引用）
        let (_, th) = renderer.text_renderer().measure_text(
            "A", 14.0, "",
            crate::text::FontStyle::Regular, 0.0,
        );
        let ty = content_y + (content_h - th) / 2.0;

        // Placeholder - 使用更柔和的灰色，带动画淡出
        let placeholder_t = self.placeholder_anim.value();
        if placeholder_t > 0.01 && self.value.is_empty() && self.preedit.is_empty() {
            let placeholder_style = RenderTextStyle {
                size: 14.0,
                color: crate::framework::qingcheng::neutral::C300
                    .with_alpha(opacity * placeholder_t)
                    .to_array(),
                font_style: crate::text::FontStyle::Regular,
                shadow: None,
                outline: None,
                letter_spacing: 0.0,
                line_height: 1.2,
                underline: false,
                underline_color: [0.0, 0.0, 0.0, 0.0],
                glow: None,
                gradient: None,
            };
            // 使用 draw_text（延迟渲染）而非 render_text（立即渲染），
            // 否则文字会在 end_frame 的矩形批量绘制之前渲染，被背景矩形覆盖
            renderer.draw_text(&self.placeholder, content_x, ty, &placeholder_style);
        }

        // 输入文字
        let display_text = if self.preedit.is_empty() {
            self.value.clone()
        } else {
            // 将 preedit 插入到光标位置显示
            let byte_idx = self.char_to_byte_index(self.cursor_pos);
            format!("{}{}{}", &self.value[..byte_idx], self.preedit, &self.value[byte_idx..])
        };
        if !display_text.is_empty() {
            let text_style = RenderTextStyle {
                size: 14.0,
                color: style.foreground.with_alpha(opacity).to_array(),
                font_style: crate::text::FontStyle::Regular,
                shadow: None,
                outline: None,
                letter_spacing: 0.0,
                line_height: 1.2,
                underline: false,
                underline_color: [0.0, 0.0, 0.0, 0.0],
                glow: None,
                gradient: None,
            };
            renderer.draw_text(&display_text, content_x, ty, &text_style);
        }

        // 光标 - 闪烁效果（使用 timer 驱动的 cursor_visible 标志）
        if self.focused && self.cursor_visible {
            let cursor_x = if self.value.is_empty() && self.preedit.is_empty() {
                content_x
            } else {
                // 光标位置：value 中光标前的文本 + preedit 文本的宽度
                let byte_idx = self.char_to_byte_index(self.cursor_pos.min(self.value.chars().count()));
                let (tw_value, _) = renderer.text_renderer().measure_text(
                    &self.value[..byte_idx],
                    14.0,
                    "",
                    crate::text::FontStyle::Regular,
                    0.0,
                );
                let (tw_preedit, _) = if self.preedit.is_empty() {
                    (0.0, 0.0)
                } else {
                    renderer.text_renderer().measure_text(
                        &self.preedit,
                        14.0,
                        "",
                        crate::text::FontStyle::Regular,
                        0.0,
                    )
                };
                content_x + tw_value + tw_preedit
            };
            let cursor_color = crate::framework::qingcheng::flame::C500
                .with_alpha(opacity)
                .to_array();
            renderer.draw_rect(cursor_x, ty + 2.0, 2.0, th - 4.0, cursor_color);
        }
    }
});

impl Interactive for Input {
    fn is_hovered(&self) -> bool {
        self.hovered
    }

    fn is_pressed(&self) -> bool {
        false
    }

    fn is_focused(&self) -> bool {
        self.focused
    }

    fn on_hover(&mut self, hovered: bool) {
        self.hovered = hovered;
    }

    fn on_focus(&mut self, focused: bool) {
        self.focused = focused;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framework::Component;
    use std::cell::RefCell;
    use std::cell::Cell;
    use std::rc::Rc;

    fn make_input(id: &str) -> Input {
        Input::new(id, "placeholder")
    }

    #[test]
    fn test_input_creation() {
        let input = make_input("in1");
        assert_eq!(input.id(), "in1");
        assert!(input.value.is_empty());
        assert_eq!(input.placeholder, "placeholder");
        assert_eq!(input.cursor_pos, 0);
    }

    #[test]
    fn test_input_with_value() {
        let input = Input::new("in1", "").with_value("hello");
        assert_eq!(input.value, "hello");
        assert_eq!(input.cursor_pos, 5);
    }

    #[test]
    fn test_input_with_value_chinese() {
        let input = Input::new("in1", "").with_value("你好世界");
        assert_eq!(input.cursor_pos, 4);
    }

    #[test]
    fn test_input_insert_char() {
        let mut input = make_input("in1");
        input.insert_char('a');
        assert_eq!(input.value, "a");
        assert_eq!(input.cursor_pos, 1);

        input.insert_char('b');
        assert_eq!(input.value, "ab");
        assert_eq!(input.cursor_pos, 2);
    }

    #[test]
    fn test_input_insert_chinese() {
        let mut input = make_input("in1");
        input.insert_char('你');
        assert_eq!(input.value, "你");
        assert_eq!(input.cursor_pos, 1);

        input.insert_char('好');
        assert_eq!(input.value, "你好");
        assert_eq!(input.cursor_pos, 2);
    }

    #[test]
    fn test_input_delete_char() {
        let mut input = Input::new("in1", "").with_value("abc");
        assert_eq!(input.cursor_pos, 3);

        input.delete_char();
        assert_eq!(input.value, "ab");
        assert_eq!(input.cursor_pos, 2);

        input.delete_char();
        assert_eq!(input.value, "a");
        assert_eq!(input.cursor_pos, 1);

        input.delete_char();
        assert!(input.value.is_empty());
        assert_eq!(input.cursor_pos, 0);

        input.delete_char();
        assert!(input.value.is_empty());
    }

    #[test]
    fn test_input_delete_chinese() {
        let mut input = Input::new("in1", "").with_value("你好");
        assert_eq!(input.cursor_pos, 2);

        input.delete_char();
        assert_eq!(input.value, "你");
        assert_eq!(input.cursor_pos, 1);

        input.delete_char();
        assert!(input.value.is_empty());
    }

    #[test]
    fn test_input_char_to_byte_index() {
        let input = Input::new("in1", "").with_value("abc你好");
        assert_eq!(input.char_to_byte_index(0), 0);
        assert_eq!(input.char_to_byte_index(3), 3);
        assert_eq!(input.char_to_byte_index(4), 6);
        assert_eq!(input.char_to_byte_index(5), 9);
        assert_eq!(input.char_to_byte_index(100), 9);
    }

    #[test]
    fn test_input_on_change_callback() {
        let mut input = make_input("in1");
        let last_value = Rc::new(RefCell::new(String::new()));
        let last = Rc::clone(&last_value);
        input.on_change = Some(Box::new(move |v: &str| { *last.borrow_mut() = v.to_string(); }));

        input.insert_char('x');
        assert_eq!(last_value.borrow().as_str(), "x");

        input.delete_char();
        assert_eq!(last_value.borrow().as_str(), "");
    }

    #[test]
    fn test_input_on_submit_callback() {
        let mut input = make_input("in1");
        let submitted = Rc::new(Cell::new(false));
        let sub = Rc::clone(&submitted);
        input.on_submit = Some(Box::new(move |_| { sub.set(true); }));

        input.submit();
        assert!(submitted.get());
    }

    #[test]
    fn test_input_size_hint() {
        let input = make_input("in1");
        let hint = input.size_hint();
        assert_eq!(hint.width, 200.0);
        assert_eq!(hint.height, 36.0);
    }
}
