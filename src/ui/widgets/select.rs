use crate::framework::{
    Animation, ComponentBase, Easing, Event, Interactive, MouseButton, Rect, Rgba, Size,
};
use crate::impl_component_base;
use crate::renderer::Renderer;
use crate::text::TextStyle as RenderTextStyle;

/// 选项数据
#[derive(Clone, Debug)]
pub struct SelectOption {
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

impl SelectOption {
    pub fn new(value: &str, label: &str) -> Self {
        Self {
            value: value.to_string(),
            label: label.to_string(),
            disabled: false,
        }
    }

    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }
}

pub struct Select {
    pub base: ComponentBase,
    options: Vec<SelectOption>,
    selected_index: Option<usize>,
    placeholder: String,
    hovered: bool,
    focused: bool,
    expanded: bool,
    hover_anim: Animation,
    focus_anim: Animation,
    expand_anim: Animation,
    scroll_offset: f32,
    hovered_option: Option<usize>,
    item_height: f32,
    max_dropdown_height: f32,
    on_change: Option<Box<dyn Fn(&str) + 'static>>,
}

impl Select {
    pub fn new(id: &str, placeholder: &str) -> Self {
        let mut base = ComponentBase::new(id).with_size(200.0, 36.0);
        base.style = crate::framework::style::presets::qingcheng_input();

        let mut expand_anim = Animation::new(0.0);
        expand_anim.duration = 0.25;
        expand_anim.easing = Easing::EaseOutBack;

        Self {
            base,
            options: Vec::new(),
            selected_index: None,
            placeholder: placeholder.to_string(),
            hovered: false,
            focused: false,
            expanded: false,
            hover_anim: Animation::new(0.0),
            focus_anim: Animation::new(0.0),
            expand_anim,
            scroll_offset: 0.0,
            hovered_option: None,
            item_height: 34.0,
            max_dropdown_height: 200.0,
            on_change: None,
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

    pub fn with_options(mut self, options: Vec<SelectOption>) -> Self {
        self.options = options;
        self
    }

    pub fn with_selected(mut self, index: usize) -> Self {
        if index < self.options.len() {
            self.selected_index = Some(index);
        }
        self
    }

    pub fn on_change<F>(mut self, callback: F) -> Self
    where
        F: Fn(&str) + 'static,
    {
        self.on_change = Some(Box::new(callback));
        self
    }

    #[allow(dead_code)]
    pub fn selected_value(&self) -> Option<&str> {
        self.selected_index.map(|i| self.options[i].value.as_str())
    }

    pub fn selected_label(&self) -> Option<&str> {
        self.selected_index.map(|i| self.options[i].label.as_str())
    }

    fn toggle_expand(&mut self) {
        self.expanded = !self.expanded;
        self.expand_anim
            .set_target(if self.expanded { 1.0 } else { 0.0 });
    }

    fn select_option(&mut self, index: usize) {
        if index < self.options.len() && !self.options[index].disabled {
            let old_index = self.selected_index;
            self.selected_index = Some(index);

            if old_index != self.selected_index {
                if let Some(ref callback) = self.on_change {
                    callback(&self.options[index].value);
                }
            }

            self.expanded = false;
            self.expand_anim.set_target(0.0);
        }
    }

    fn dropdown_rect(&self) -> Rect {
        let base_rect = self.base.rect;
        let expand_progress = self.expand_anim.value();

        let content_height =
            (self.options.len() as f32 * self.item_height).min(self.max_dropdown_height);
        let current_height = content_height * expand_progress;

        // 边界检测：如果下方空间不足，改为向上展开
        let viewport_h = self.base.viewport_height;
        let space_below = viewport_h - (base_rect.y + base_rect.h + 4.0);
        let open_upward =
            viewport_h > 0.0 && space_below < current_height && base_rect.y > current_height + 4.0;

        if open_upward {
            Rect::new(
                base_rect.x,
                base_rect.y - current_height - 4.0,
                base_rect.w,
                current_height,
            )
        } else {
            Rect::new(
                base_rect.x,
                base_rect.y + base_rect.h + 4.0,
                base_rect.w,
                current_height,
            )
        }
    }

    fn option_at_pos(&self, pos: (f32, f32)) -> Option<usize> {
        let dropdown = self.dropdown_rect();

        if !dropdown.contains(pos.0, pos.1) {
            return None;
        }

        let relative_y = pos.1 - dropdown.y + self.scroll_offset;
        // 负数 relative_y 直接返回 None，避免 as usize 把负数截断为 0
        if relative_y < 0.0 {
            return None;
        }
        let index = (relative_y / self.item_height) as usize;

        if index < self.options.len() {
            Some(index)
        } else {
            None
        }
    }
}

impl_component_base!(Select {
    fn has_active_animations(&self) -> bool {
        self.base.opacity.is_active()
            || self.base.scale.is_active()
            || self.hover_anim.is_active()
            || self.focus_anim.is_active()
            || self.expand_anim.is_active()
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
        // 默认选择框尺寸
        Size::new(200.0, 36.0)
    }

    fn update(&mut self, dt: f32, events: &[Event]) -> Vec<crate::framework::Action> {
        self.base.update_animations(dt);
        self.hover_anim.update(dt);
        self.focus_anim.update(dt);
        self.expand_anim.update(dt);

        let actions = Vec::new();

        for event in events {
            match event {
                Event::MouseMove { x, y } => {
                    let pos = (*x, *y);
                    let was_hovered = self.hovered;
                    self.hovered = self.base.hit_test(pos);

                    if self.hovered != was_hovered {
                        self.hover_anim
                            .set_target(if self.hovered { 1.0 } else { 0.0 });
                    }

                    if self.expanded {
                        self.hovered_option = self.option_at_pos(pos);
                    }
                }
                Event::MouseDown {
                    button: MouseButton::Left,
                    x,
                    y,
                } => {
                    let pos = (*x, *y);

                    if self.base.hit_test(pos) {
                        self.focused = true;
                        self.focus_anim.set_target(1.0);
                        self.toggle_expand();
                    } else if self.expanded {
                        let dropdown = self.dropdown_rect();
                        if dropdown.contains(pos.0, pos.1) {
                            if let Some(index) = self.option_at_pos(pos) {
                                self.select_option(index);
                            }
                        } else {
                            self.expanded = false;
                            self.expand_anim.set_target(0.0);
                            self.focused = false;
                            self.focus_anim.set_target(0.0);
                        }
                    } else {
                        self.focused = false;
                        self.focus_anim.set_target(0.0);
                    }
                }
                Event::KeyDown { key, .. } => {
                    if self.focused {
                        match key {
                            crate::framework::Key::Space | crate::framework::Key::Enter => {
                                self.toggle_expand();
                            }
                            crate::framework::Key::Escape => {
                                if self.expanded {
                                    self.expanded = false;
                                    self.expand_anim.set_target(0.0);
                                }
                            }
                            crate::framework::Key::Up => {
                                if self.expanded {
                                    if let Some(current) = self.selected_index {
                                        if current > 0 {
                                            self.select_option(current - 1);
                                        }
                                    } else if !self.options.is_empty() {
                                        self.select_option(self.options.len() - 1);
                                    }
                                }
                            }
                            crate::framework::Key::Down => {
                                if self.expanded {
                                    if let Some(current) = self.selected_index {
                                        if current < self.options.len() - 1 {
                                            self.select_option(current + 1);
                                        }
                                    } else if !self.options.is_empty() {
                                        self.select_option(0);
                                    }
                                } else {
                                    self.toggle_expand();
                                }
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }

        actions
    }

    fn render(&self, renderer: &mut Renderer) {
        let rect = self.base.effective_rect();
        let style = &self.base.style;
        let opacity = self.base.effective_opacity();

        let hover_t = self.hover_anim.value();
        let focus_t = self.focus_anim.value();
        let expand_t = self.expand_anim.value();

        // 背景 - hover 和 focus 状态
        let bg_color = if focus_t > 0.01 {
            let focus_bg = style.background.lighten(0.03);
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
            bg_color.to_array(),
        );

        // 边框 - 聚焦时使用主题色，带动画过渡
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

        // 选中的文字或占位符
        let display_text = self.selected_label().unwrap_or(&self.placeholder);

        let text_color = if self.selected_index.is_some() {
            style.foreground
        } else {
            crate::framework::qingcheng::neutral::C300
        };

        let padding = style.padding.left;
        {
            let (_tw, th) = renderer.text_renderer().measure_text(
                display_text, 14.0, "",
                crate::text::FontStyle::Regular, 0.0,
            );
            let text_style = RenderTextStyle {
                size: 14.0,
                color: text_color.with_alpha(opacity).to_array(),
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
            // 垂直居中
            let text_y = rect.y + (rect.h - th) / 2.0;
            // 使用 draw_text（延迟渲染），否则文字会被后续矩形覆盖
            renderer.draw_text(display_text, rect.x + padding, text_y, &text_style);
        }

        // 下拉箭头 - 带旋转动画的精致三角形
        let arrow_x = rect.x + rect.w - 20.0;
        let arrow_y = rect.y + rect.h / 2.0;
        let arrow_color = if focus_t > 0.01 {
            crate::framework::qingcheng::flame::C500
        } else {
            crate::framework::qingcheng::neutral::C400
        }.with_alpha(opacity).to_array();

        let arrow_size = 5.0;
        // 根据展开状态计算旋转角度，带动画
        let rotation = expand_t * std::f32::consts::PI;
        let cos_r = rotation.cos();
        let sin_r = rotation.sin();

        // 向下的箭头基础坐标
        let base_p1 = (0.0, arrow_size);
        let base_p2 = (-arrow_size * 0.866, -arrow_size * 0.5);
        let base_p3 = (arrow_size * 0.866, -arrow_size * 0.5);

        // 旋转后的坐标
        let rotate = |(x, y): (f32, f32)| -> (f32, f32) {
            (x * cos_r - y * sin_r, x * sin_r + y * cos_r)
        };

        let p1 = rotate(base_p1);
        let p2 = rotate(base_p2);
        let p3 = rotate(base_p3);

        renderer.add_tri_custom(
            arrow_x + p1.0, arrow_y + p1.1,
            arrow_x + p2.0, arrow_y + p2.1,
            arrow_x + p3.0, arrow_y + p3.1,
            arrow_color,
        );

        // 下拉列表
            let expand_progress = self.expand_anim.value();
            if expand_progress > 0.01 {
                let dropdown = self.dropdown_rect();

                // 裁剪下拉列表到窗口边界，防止选项画到窗口外
                renderer.push_clip(
                    dropdown.x,
                    dropdown.y,
                    dropdown.w,
                    dropdown.h,
                );

                // 阴影 - 必须在白色背景之前绘制，否则橙色阴影矩形会覆盖在白色之上，
                // 在下拉框中间形成一块黄色/橙色色块
                let shadow = crate::framework::qingcheng::shadow_float();
                let shadow_color = shadow
                    .color
                    .with_alpha(shadow.color.a * opacity * expand_progress)
                    .to_array();
                renderer.draw_shadow(
                    dropdown.x,
                    dropdown.y,
                    dropdown.w,
                    dropdown.h,
                    style.corner_radius,
                    shadow_color,
                    shadow.blur,
                    shadow.offset_y,
                );

                // 下拉背景（白色，盖住阴影中心，只留边缘晕染）
                renderer.draw_rounded_rect(
                    dropdown.x,
                    dropdown.y,
                    dropdown.w,
                    dropdown.h,
                    style.corner_radius,
                    Rgba::WHITE.with_alpha(opacity * expand_progress).to_array(),
                );

                // 下拉边框
                renderer.draw_rounded_rect_border(
                    dropdown.x,
                    dropdown.y,
                    dropdown.w,
                    dropdown.h,
                    style.corner_radius,
                    1.0,
                    crate::framework::qingcheng::neutral::C200
                        .with_alpha(opacity * expand_progress)
                        .to_array(),
                );

            // 选项
            let visible_count = (dropdown.h / self.item_height) as usize;
            let start_index = (self.scroll_offset / self.item_height) as usize;
            let end_index = (start_index + visible_count + 1).min(self.options.len());

            for i in start_index..end_index {
                let option = &self.options[i];
                let option_y = dropdown.y + (i as f32 * self.item_height) - self.scroll_offset;

                if option_y + self.item_height < dropdown.y || option_y > dropdown.y + dropdown.h {
                    continue;
                }

                let is_hovered = self.hovered_option == Some(i);
                let is_selected = self.selected_index == Some(i);

                // 选项背景 - 圆角效果，选中项用更明显的色阶并减少留白让覆盖更完整
                let item_radius = 4.0f32;
                if is_selected {
                    renderer.draw_rounded_rect(
                        dropdown.x + 2.0,
                        option_y + 1.0,
                        dropdown.w - 4.0,
                        self.item_height - 2.0,
                        item_radius,
                        crate::framework::qingcheng::flame::C100
                            .with_alpha(opacity * expand_progress)
                            .to_array(),
                    );
                } else if is_hovered && !option.disabled {
                    renderer.draw_rounded_rect(
                        dropdown.x + 2.0,
                        option_y + 1.0,
                        dropdown.w - 4.0,
                        self.item_height - 2.0,
                        item_radius,
                        crate::framework::qingcheng::neutral::C100
                            .with_alpha(opacity * expand_progress)
                            .to_array(),
                    );
                }

                // 选项文字 - 垂直居中
                let option_color = if option.disabled {
                    crate::framework::qingcheng::neutral::C300
                } else if is_selected {
                    crate::framework::qingcheng::flame::C500
                } else {
                    crate::framework::qingcheng::neutral::C700
                };

                let option_text_y = {
                    let tr = renderer.text_renderer();
                    let (_otw, oth) = tr.measure_text(
                        &option.label, 14.0, "",
                        crate::text::FontStyle::Regular, 0.0,
                    );
                    option_y + (self.item_height - oth) / 2.0
                };
                let option_style = RenderTextStyle {
                    size: 14.0,
                    color: option_color
                        .with_alpha(opacity * expand_progress)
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
                // 使用 draw_text（延迟渲染），否则文字会被后续矩形覆盖
                renderer.draw_text(
                    &option.label,
                    dropdown.x + 12.0,
                    option_text_y,
                    &option_style,
                );
            }
                renderer.pop_clip();
            }
    }

    fn hit_test(&self, pos: (f32, f32)) -> bool {
        self.base.hit_test(pos) || (self.expanded && self.dropdown_rect().contains(pos.0, pos.1))
    }
});

impl Interactive for Select {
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
        self.hover_anim.set_target(if hovered { 1.0 } else { 0.0 });
    }

    fn on_focus(&mut self, focused: bool) {
        self.focused = focused;
        self.focus_anim.set_target(if focused { 1.0 } else { 0.0 });
        if !focused {
            self.expanded = false;
            self.expand_anim.set_target(0.0);
        }
    }
}
