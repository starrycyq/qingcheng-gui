use crate::framework::{
    Action, Animation, Component, ComponentBase, Easing, Event, Layout, MouseButton, Rect, Rgba,
    Size, Style,
};
use crate::renderer::Renderer;
use crate::text::TextStyle as RenderTextStyle;

/// 对话框类型
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub enum DialogType {
    Info,
    Success,
    Warning,
    Error,
    Confirm,
    Custom,
}

/// 对话框按钮
#[derive(Clone, Debug)]
pub struct DialogButton {
    pub label: String,
    pub primary: bool,
    pub action: String,
}

impl DialogButton {
    pub fn new(label: &str, action: &str) -> Self {
        Self {
            label: label.to_string(),
            primary: false,
            action: action.to_string(),
        }
    }

    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }
}

pub struct Dialog {
    pub base: ComponentBase,
    title: String,
    message: String,
    dialog_type: DialogType,
    buttons: Vec<DialogButton>,
    visible: bool,
    modal: bool,
    close_on_click_outside: bool,
    show_close_button: bool,
    overlay_opacity: Animation,
    content_scale: Animation,
    content_opacity: Animation,
    hovered_button: Option<usize>,
    pressed_button: Option<usize>,
    /// 键盘焦点所在按钮（Tab / Shift+Tab 切换，Enter 触发）
    focused_button: Option<usize>,
    window_size: (f32, f32),
    on_action: Option<Box<dyn Fn(&str) + 'static>>,
    on_close: Option<Box<dyn Fn() + 'static>>,
}

impl Dialog {
    pub fn new(id: &str, title: &str, message: &str) -> Self {
        let mut base = ComponentBase::new(id).with_size(400.0, 200.0);
        base.style = crate::framework::style::presets::qingcheng_card();

        let mut overlay_opacity = Animation::new(0.0);
        overlay_opacity.duration = 0.25;

        let mut content_scale = Animation::new(0.8);
        content_scale.duration = 0.3;
        content_scale.easing = Easing::EaseOutBack;

        let mut content_opacity = Animation::new(0.0);
        content_opacity.duration = 0.25;

        Self {
            base,
            title: title.to_string(),
            message: message.to_string(),
            dialog_type: DialogType::Info,
            buttons: vec![DialogButton::new("确定", "ok").primary()],
            visible: false,
            modal: true,
            close_on_click_outside: true,
            show_close_button: true,
            overlay_opacity,
            content_scale,
            content_opacity,
            hovered_button: None,
            pressed_button: None,
            focused_button: None,
            window_size: (900.0, 700.0),
            on_action: None,
            on_close: None,
        }
    }

    #[allow(dead_code)]
    pub fn with_type(mut self, dialog_type: DialogType) -> Self {
        self.dialog_type = dialog_type;

        // 根据类型设置默认按钮
        match dialog_type {
            DialogType::Confirm => {
                self.buttons = vec![
                    DialogButton::new("取消", "cancel"),
                    DialogButton::new("确定", "confirm").primary(),
                ];
            }
            DialogType::Warning | DialogType::Error => {
                self.buttons = vec![
                    DialogButton::new("取消", "cancel"),
                    DialogButton::new("确定", "confirm").primary(),
                ];
            }
            _ => {}
        }

        self
    }

    #[allow(dead_code)]
    pub fn with_buttons(mut self, buttons: Vec<DialogButton>) -> Self {
        self.buttons = buttons;
        self
    }

    #[allow(dead_code)]
    pub fn with_modal(mut self, modal: bool) -> Self {
        self.modal = modal;
        self
    }

    #[allow(dead_code)]
    pub fn with_close_on_click_outside(mut self, close: bool) -> Self {
        self.close_on_click_outside = close;
        self
    }

    #[allow(dead_code)]
    pub fn with_show_close_button(mut self, show: bool) -> Self {
        self.show_close_button = show;
        self
    }

    /// 设置窗口尺寸（用于居中计算），应传入实际窗口大小
    pub fn with_window_size(mut self, width: f32, height: f32) -> Self {
        self.window_size = (width.max(1.0), height.max(1.0));
        self
    }

    #[allow(dead_code)]
    pub fn on_action<F>(mut self, callback: F) -> Self
    where
        F: Fn(&str) + 'static,
    {
        self.on_action = Some(Box::new(callback));
        self
    }

    #[allow(dead_code)]
    pub fn on_close<F>(mut self, callback: F) -> Self
    where
        F: Fn() + 'static,
    {
        self.on_close = Some(Box::new(callback));
        self
    }

    #[allow(dead_code)]
    pub fn show(&mut self) {
        self.visible = true;
        self.focused_button = None;
        self.overlay_opacity.set_target(1.0);
        self.content_scale.set_target(1.0);
        self.content_opacity.set_target(1.0);
    }

    pub fn hide(&mut self) {
        self.visible = false;
        self.focused_button = None;
        self.pressed_button = None;
        self.hovered_button = None;
        self.overlay_opacity.set_target(0.0);
        self.content_scale.set_target(0.8);
        self.content_opacity.set_target(0.0);

        if let Some(ref callback) = self.on_close {
            callback();
        }
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }

    /// 是否模态：模态对话框会吞掉背后组件的事件与键盘输入
    pub fn is_modal(&self) -> bool {
        self.modal
    }

    /// 点是否落在对话框主体内（窗口尺寸由 DialogManager 在 render 阶段同步）
    pub fn contains_point(&self, x: f32, y: f32) -> bool {
        if !self.is_visible() {
            return false;
        }
        let (w, h) = self.window_size;
        self.centered_rect(w, h).contains(x, y)
    }

    fn icon_color(&self) -> Rgba {
        match self.dialog_type {
            DialogType::Info => crate::framework::qingcheng::semantic::INFO,
            DialogType::Success => crate::framework::qingcheng::semantic::SUCCESS,
            DialogType::Warning => crate::framework::qingcheng::semantic::WARNING,
            DialogType::Error => crate::framework::qingcheng::semantic::ERROR,
            DialogType::Confirm => crate::framework::qingcheng::flame::C500,
            DialogType::Custom => crate::framework::qingcheng::neutral::C600,
        }
    }

    fn button_rect(&self, index: usize, window_width: f32, window_height: f32) -> Rect {
        let dialog_rect = self.centered_rect(window_width, window_height);
        let button_width = 80.0;
        let button_height = 36.0;
        let button_spacing = 12.0;
        let total_buttons_width = self.buttons.len() as f32 * button_width
            + (self.buttons.len().saturating_sub(1)) as f32 * button_spacing;

        let start_x = dialog_rect.x + dialog_rect.w - total_buttons_width - 24.0;
        let y = dialog_rect.y + dialog_rect.h - button_height - 24.0;

        Rect::new(
            start_x + index as f32 * (button_width + button_spacing),
            y,
            button_width,
            button_height,
        )
    }

    /// 触发第 index 个按钮：回调 + 关闭对话框（任何按钮点击都应关闭对话框）
    fn activate_button(&mut self, index: usize) {
        let Some(button) = self.buttons.get(index).cloned() else {
            return;
        };
        if let Some(ref callback) = self.on_action {
            callback(&button.action);
        }
        // 任何按钮点击/Enter 触发后都关闭对话框（标准对话框 UX）
        self.hide();
    }

    fn close_button_rect(&self, window_width: f32, window_height: f32) -> Rect {
        let dialog_rect = self.centered_rect(window_width, window_height);
        Rect::new(
            dialog_rect.x + dialog_rect.w - 36.0,
            dialog_rect.y + 12.0,
            24.0,
            24.0,
        )
    }

    fn centered_rect(&self, window_width: f32, window_height: f32) -> Rect {
        let scale = self.content_scale.value();
        // Dialog 不在组件树里，没人给它 set_rect：尺寸必须取 base.size。
        // （之前只读 base.rect，而 with_size 只写 size → 宽高恒为 0，
        //  对话框既画不出来也永远命不中。）
        let base_w = if self.base.size.width > 0.0 {
            self.base.size.width
        } else {
            self.base.rect.w
        };
        let base_h = if self.base.size.height > 0.0 {
            self.base.size.height
        } else {
            self.base.rect.h
        };
        let w = base_w * scale;
        let h = base_h * scale;

        Rect::new((window_width - w) / 2.0, (window_height - h) / 2.0, w, h)
    }
}

impl Component for Dialog {
    fn id(&self) -> &str {
        &self.base.id
    }

    fn rect(&self) -> Rect {
        self.base.rect
    }

    fn set_rect(&mut self, rect: Rect) {
        self.base.rect = rect;
        self.base.relative_rect = rect;
    }

    fn relative_rect(&self) -> Rect {
        self.base.relative_rect
    }

    fn set_relative_rect(&mut self, rect: Rect) {
        self.base.relative_rect = rect;
    }

    fn update_absolute_rect(&mut self, parent_x: f32, parent_y: f32) {
        self.base.rect.x = parent_x + self.base.relative_rect.x;
        self.base.rect.y = parent_y + self.base.relative_rect.y;
    }

    fn style(&self) -> &Style {
        &self.base.style
    }

    fn set_style(&mut self, style: Style) {
        self.base.style = style;
    }

    fn layout(&self) -> &Layout {
        &self.base.layout
    }

    fn set_layout(&mut self, layout: Layout) {
        self.base.layout = layout;
    }

    fn is_visible(&self) -> bool {
        self.visible || self.overlay_opacity.value() > 0.01
    }

    fn set_visible(&mut self, visible: bool) {
        self.base.visible = visible;
    }

    fn is_enabled(&self) -> bool {
        self.base.enabled
    }

    fn set_enabled(&mut self, enabled: bool) {
        self.base.enabled = enabled;
    }

    fn has_active_animations(&self) -> bool {
        self.base.opacity.is_active()
            || self.base.scale.is_active()
            || self.overlay_opacity.is_active()
            || self.content_scale.is_active()
            || self.content_opacity.is_active()
    }

    fn size_hint(&self) -> Size {
        self.base.size.clone()
    }

    fn update(&mut self, dt: f32, events: &[Event]) -> Vec<Action> {
        self.base.update_animations(dt);
        self.overlay_opacity.update(dt);
        self.content_scale.update(dt);
        self.content_opacity.update(dt);

        let actions = Vec::new();

        if !self.is_visible() {
            return actions;
        }

        let (window_width, window_height) = self.window_size;

        for event in events {
            match event {
                Event::MouseMove { x, y } => {
                    let pos = (*x, *y);

                    // 检查关闭按钮悬停
                    if self.show_close_button {
                        let close_rect = self.close_button_rect(window_width, window_height);
                        if close_rect.contains(pos.0, pos.1) {
                            self.hovered_button = Some(usize::MAX);
                            return actions;
                        }
                    }

                    // 检查按钮悬停
                    self.hovered_button = None;
                    for i in 0..self.buttons.len() {
                        let btn_rect = self.button_rect(i, window_width, window_height);
                        if btn_rect.contains(pos.0, pos.1) {
                            self.hovered_button = Some(i);
                            break;
                        }
                    }
                }
                Event::MouseDown {
                    button: MouseButton::Left,
                    x,
                    y,
                } => {
                    let pos = (*x, *y);
                    let dialog_rect = self.centered_rect(window_width, window_height);

                    // 检查关闭按钮
                    if self.show_close_button {
                        let close_rect = self.close_button_rect(window_width, window_height);
                        if close_rect.contains(pos.0, pos.1) {
                            self.hide();
                            continue;
                        }
                    }

                    // 检查按钮点击
                    let mut button_clicked = false;
                    for i in 0..self.buttons.len() {
                        let btn_rect = self.button_rect(i, window_width, window_height);
                        if btn_rect.contains(pos.0, pos.1) {
                            self.pressed_button = Some(i);
                            self.focused_button = Some(i);
                            button_clicked = true;
                            self.activate_button(i);
                            break;
                        }
                    }

                    // 点击外部关闭
                    if !button_clicked && !dialog_rect.contains(pos.0, pos.1) {
                        if self.close_on_click_outside {
                            self.hide();
                        }
                    }
                }
                Event::MouseUp {
                    button: MouseButton::Left,
                    ..
                } => {
                    self.pressed_button = None;
                }
                Event::KeyDown { key, modifiers } => {
                    match key {
                        crate::framework::Key::Escape => {
                            self.hide();
                        }
                        // Tab / Shift+Tab 在按钮间循环（键盘用户不用鼠标也能选）
                        crate::framework::Key::Tab => {
                            let n = self.buttons.len();
                            if n > 0 {
                                let next = match self.focused_button {
                                    None => {
                                        if modifiers.shift {
                                            n - 1
                                        } else {
                                            0
                                        }
                                    }
                                    Some(i) => {
                                        if modifiers.shift {
                                            (i + n - 1) % n
                                        } else {
                                            (i + 1) % n
                                        }
                                    }
                                };
                                self.focused_button = Some(next);
                            }
                        }
                        crate::framework::Key::Enter => {
                            // 有键盘焦点就触发它，否则退回“主按钮”（旧行为）
                            if let Some(i) = self.focused_button {
                                self.activate_button(i);
                            } else if let Some(primary) =
                                self.buttons.iter().position(|b| b.primary)
                            {
                                self.activate_button(primary);
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }

        actions
    }

    fn render(&self, renderer: &mut Renderer) {
        if !self.is_visible() {
            return;
        }

        let (window_width, window_height) = renderer.resolution();

        let overlay_alpha = self.overlay_opacity.value() * 0.5;
        let content_alpha = self.content_opacity.value();
        let scale = self.content_scale.value();

        // 遮罩层
        renderer.draw_rect(
            0.0,
            0.0,
            window_width,
            window_height,
            [0.0, 0.0, 0.0, overlay_alpha],
        );

        let dialog_rect = self.centered_rect(window_width, window_height);
        let style = &self.base.style;

        // 阴影
        let shadow = crate::framework::qingcheng::shadow_float();
        let shadow_color = shadow
            .color
            .with_alpha(shadow.color.a * content_alpha)
            .to_array();
        renderer.draw_shadow(
            dialog_rect.x,
            dialog_rect.y,
            dialog_rect.w,
            dialog_rect.h,
            style.corner_radius * scale,
            shadow_color,
            shadow.blur * scale,
            shadow.offset_y * scale,
        );

        // 对话框背景
        let bg_color = style.background.with_alpha(content_alpha).to_array();
        renderer.draw_rounded_rect(
            dialog_rect.x,
            dialog_rect.y,
            dialog_rect.w,
            dialog_rect.h,
            style.corner_radius * scale,
            bg_color,
        );

        // 关闭按钮
        if self.show_close_button {
            let close_rect = self.close_button_rect(window_width, window_height);
            let is_close_hovered = self.hovered_button == Some(usize::MAX);

            // 关闭按钮 hover 背景
            if is_close_hovered {
                renderer.draw_rounded_rect(
                    close_rect.x,
                    close_rect.y,
                    close_rect.w,
                    close_rect.h,
                    4.0,
                    crate::framework::qingcheng::neutral::C100
                        .with_alpha(content_alpha * 0.5)
                        .to_array(),
                );
            }

            let close_color = if is_close_hovered {
                crate::framework::qingcheng::neutral::C600
            } else {
                crate::framework::qingcheng::neutral::C400
            }
            .with_alpha(content_alpha)
            .to_array();

            // 绘制更精致的 X
            let cx = close_rect.x + close_rect.w / 2.0;
            let cy = close_rect.y + close_rect.h / 2.0;
            let size = 5.0;
            let line_width = 1.5;

            renderer.draw_line(
                cx - size,
                cy - size,
                cx + size,
                cy + size,
                line_width,
                close_color,
            );
            renderer.draw_line(
                cx + size,
                cy - size,
                cx - size,
                cy + size,
                line_width,
                close_color,
            );
        }

        // 图标
        let icon_y = dialog_rect.y + 30.0;
        let icon_color = self.icon_color();

        // 绘制简单的图标（圆形背景 + 符号）
        let icon_radius = 24.0 * scale;
        let icon_x = dialog_rect.x + 40.0 * scale;

        let icon_bg_color = icon_color.with_alpha(0.15 * content_alpha).to_array();
        renderer.draw_circle(icon_x, icon_y, icon_radius, icon_bg_color);

        // 标题 - 精确垂直居中
        let title_style = RenderTextStyle {
            size: 18.0 * scale,
            color: style.foreground.with_alpha(content_alpha).to_array(),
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
        let (_title_tw, title_th) = renderer.text_renderer().measure_text(
            &self.title,
            18.0 * scale,
            "",
            crate::text::FontStyle::Regular,
            0.0,
        );
        let title_y = icon_y + icon_radius - title_th / 2.0;
        renderer.draw_text(
            &self.title,
            dialog_rect.x + 80.0 * scale,
            title_y,
            &title_style,
        );

        // 消息内容 - 精确垂直居中
        let message_style = RenderTextStyle {
            size: 14.0 * scale,
            color: crate::framework::qingcheng::neutral::C600
                .with_alpha(content_alpha)
                .to_array(),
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
        let (_msg_tw, _msg_th) = renderer.text_renderer().measure_text(
            &self.message,
            14.0 * scale,
            "",
            crate::text::FontStyle::Regular,
            0.0,
        );
        let msg_y = dialog_rect.y + 80.0 * scale;
        renderer.draw_text(
            &self.message,
            dialog_rect.x + 24.0 * scale,
            msg_y,
            &message_style,
        );

        // 按钮
        for i in 0..self.buttons.len() {
            let btn_rect = self.button_rect(i, window_width, window_height);
            let button = &self.buttons[i];

            let is_hovered = self.hovered_button == Some(i);
            let is_pressed = self.pressed_button == Some(i);

            let btn_bg = if button.primary {
                if is_pressed {
                    crate::framework::qingcheng::flame::C600
                } else if is_hovered {
                    crate::framework::qingcheng::flame::C400
                } else {
                    crate::framework::qingcheng::flame::C500
                }
            } else {
                if is_pressed {
                    crate::framework::qingcheng::neutral::C200
                } else if is_hovered {
                    crate::framework::qingcheng::neutral::C100
                } else {
                    Rgba::WHITE
                }
            };

            let btn_color = if button.primary {
                Rgba::WHITE
            } else {
                crate::framework::qingcheng::neutral::C700
            };

            // 按钮背景
            renderer.draw_rounded_rect(
                btn_rect.x,
                btn_rect.y,
                btn_rect.w,
                btn_rect.h,
                6.0 * scale,
                btn_bg.with_alpha(content_alpha).to_array(),
            );

            // 按钮边框（非主按钮）
            if !button.primary {
                renderer.draw_rounded_rect_border(
                    btn_rect.x,
                    btn_rect.y,
                    btn_rect.w,
                    btn_rect.h,
                    6.0 * scale,
                    1.0,
                    crate::framework::qingcheng::neutral::C300
                        .with_alpha(content_alpha)
                        .to_array(),
                );
            }

            // 键盘焦点环：和鼠标 hover 区分开，Tab 走到哪个按钮一眼能看出
            if self.focused_button == Some(i) {
                renderer.draw_rounded_rect_border(
                    btn_rect.x - 2.0,
                    btn_rect.y - 2.0,
                    btn_rect.w + 4.0,
                    btn_rect.h + 4.0,
                    6.0 * scale + 2.0,
                    2.0,
                    crate::framework::qingcheng::flame::C500
                        .with_alpha(content_alpha)
                        .to_array(),
                );
            }

            // 按钮文字 - 精确居中
            let btn_text_style = RenderTextStyle {
                size: 14.0 * scale,
                color: btn_color.with_alpha(content_alpha).to_array(),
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
            let (btw, bth) = renderer.text_renderer().measure_text(
                &button.label,
                14.0 * scale,
                "",
                crate::text::FontStyle::Regular,
                0.0,
            );
            let btx = btn_rect.x + (btn_rect.w - btw) / 2.0;
            let bty = btn_rect.y + (btn_rect.h - bth) / 2.0;
            renderer.draw_text(&button.label, btx, bty, &btn_text_style);
        }
    }
}

pub struct DialogManager {
    #[allow(dead_code)]
    dialogs: Vec<Dialog>,
    #[allow(dead_code)]
    active_dialog: Option<usize>,
}

impl DialogManager {
    pub fn new() -> Self {
        Self {
            dialogs: Vec::new(),
            active_dialog: None,
        }
    }

    #[allow(dead_code)]
    pub fn show(&mut self, dialog: Dialog) {
        self.dialogs.push(dialog);
        let index = self.dialogs.len() - 1;
        self.dialogs[index].show();
        self.active_dialog = Some(index);
    }

    #[allow(dead_code)]
    pub fn show_info(&mut self, title: &str, message: &str) {
        let dialog = Dialog::new("info", title, message).with_type(DialogType::Info);
        self.show(dialog);
    }

    #[allow(dead_code)]
    pub fn show_success(&mut self, title: &str, message: &str) {
        let dialog = Dialog::new("success", title, message).with_type(DialogType::Success);
        self.show(dialog);
    }

    #[allow(dead_code)]
    pub fn show_warning(&mut self, title: &str, message: &str) {
        let dialog = Dialog::new("warning", title, message).with_type(DialogType::Warning);
        self.show(dialog);
    }

    #[allow(dead_code)]
    pub fn show_error(&mut self, title: &str, message: &str) {
        let dialog = Dialog::new("error", title, message).with_type(DialogType::Error);
        self.show(dialog);
    }

    #[allow(dead_code)]
    pub fn show_confirm<F>(&mut self, title: &str, message: &str, on_confirm: F)
    where
        F: Fn() + 'static,
    {
        let dialog = Dialog::new("confirm", title, message)
            .with_type(DialogType::Confirm)
            .on_action(move |action| {
                if action == "confirm" {
                    on_confirm();
                }
            });
        self.show(dialog);
    }

    pub fn update(&mut self, dt: f32, events: &[Event]) -> Vec<crate::framework::Action> {
        let mut actions = Vec::new();

        // 更新所有对话框
        for dialog in &mut self.dialogs {
            actions.extend(dialog.update(dt, events));
        }

        // 移除已隐藏的对话框
        self.dialogs
            .retain(|d| d.is_visible() || d.overlay_opacity.value() > 0.01);

        actions
    }

    pub fn render(&mut self, renderer: &mut Renderer) {
        let resolution = renderer.resolution();
        for dialog in &mut self.dialogs {
            dialog.window_size = resolution;
            dialog.render(renderer);
        }
    }

    pub fn has_visible_dialog(&self) -> bool {
        self.dialogs.iter().any(|d| d.is_visible())
    }

    /// 是否存在可见的模态对话框：此时背后组件不应收到任何事件
    pub fn is_modal_active(&self) -> bool {
        self.dialogs.iter().any(|d| d.is_visible() && d.is_modal())
    }

    /// 点是否落在任一可见对话框主体内（点击对话框不应穿透到背后组件）
    pub fn hit_test(&self, x: f32, y: f32) -> bool {
        self.dialogs.iter().rev().any(|d| d.contains_point(x, y))
    }

    pub fn has_active_animations(&self) -> bool {
        self.dialogs.iter().any(|d| d.has_active_animations())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(dialog: Dialog) -> DialogManager {
        let mut mgr = DialogManager::new();
        mgr.show(dialog);
        mgr
    }

    #[test]
    fn test_dialog_is_modal_by_default() {
        let d = Dialog::new("d", "标题", "内容");
        assert!(d.is_modal());
        assert!(shown(d).is_modal_active());
    }

    #[test]
    fn test_non_modal_dialog_does_not_block() {
        let mgr = shown(Dialog::new("d", "标题", "内容").with_modal(false));
        assert!(mgr.has_visible_dialog());
        assert!(!mgr.is_modal_active());
    }

    #[test]
    fn test_hit_test_only_inside_dialog_rect() {
        let mgr = shown(Dialog::new("d", "标题", "内容"));
        // window_size 默认 900x700，对话框尺寸取 base.size（400x200），居中后 x=250..650, y=250..450
        assert!(mgr.hit_test(450.0, 350.0), "对话框中心必须命中");
        assert!(!mgr.hit_test(10.0, 10.0), "角落不应命中");
    }

    #[test]
    fn test_dialog_has_non_zero_size() {
        // 回归：centered_rect 曾读 base.rect（恒 0），导致对话框宽高为 0、画不出来
        let mut d = Dialog::new("d", "标题", "内容");
        d.content_scale = Animation::new(1.0);
        let rect = d.centered_rect(900.0, 700.0);
        assert!(
            rect.w > 100.0 && rect.h > 50.0,
            "对话框必须有实际尺寸: {rect:?}"
        );
    }

    #[test]
    fn test_hidden_dialog_not_hit_and_not_modal() {
        let mut d = Dialog::new("d", "标题", "内容");
        d.show();
        let mut mgr = DialogManager::new();
        mgr.show(d);
        // hide 后立即不再模态（overlay 动画期间仍会绘制，但不再吞事件）
        for dialog in &mut mgr.dialogs {
            dialog.hide();
        }
        assert!(!mgr.is_modal_active());
        assert!(!mgr.hit_test(450.0, 350.0));
    }

    #[test]
    fn test_escape_closes_modal() {
        let mut mgr = shown(Dialog::new("d", "标题", "内容"));
        mgr.update(
            0.0,
            &[Event::KeyDown {
                key: crate::framework::Key::Escape,
                modifiers: crate::framework::Modifiers::default(),
            }],
        );
        assert!(!mgr.is_modal_active(), "Esc 应关闭对话框");
    }

    fn key(key: crate::framework::Key, shift: bool) -> Event {
        Event::KeyDown {
            key,
            modifiers: crate::framework::Modifiers {
                shift,
                ctrl: false,
                alt: false,
                meta: false,
            },
        }
    }

    fn confirm_dialog() -> Dialog {
        Dialog::new("d", "标题", "内容").with_type(DialogType::Confirm)
    }

    #[test]
    fn test_tab_cycles_buttons_and_enter_activates_focused() {
        use std::sync::{Arc, Mutex};
        let fired = Arc::new(Mutex::new(Vec::<String>::new()));
        let sink = fired.clone();

        let mut d = confirm_dialog().on_action(move |a| sink.lock().unwrap().push(a.to_string()));
        d.show();
        assert_eq!(d.buttons.len(), 2);

        // 无焦点 → Tab 落到第一个按钮
        d.update(0.0, &[key(crate::framework::Key::Tab, false)]);
        assert_eq!(d.focused_button, Some(0));
        // 再 Tab → 第二个，继续 Tab 回绕到第一个
        d.update(0.0, &[key(crate::framework::Key::Tab, false)]);
        assert_eq!(d.focused_button, Some(1));
        d.update(0.0, &[key(crate::framework::Key::Tab, false)]);
        assert_eq!(d.focused_button, Some(0));

        // Shift+Tab 反向
        d.update(0.0, &[key(crate::framework::Key::Tab, true)]);
        assert_eq!(d.focused_button, Some(1));

        // Enter 触发当前焦点按钮（索引 1 = 确定/confirm）
        d.update(0.0, &[key(crate::framework::Key::Enter, false)]);
        assert_eq!(*fired.lock().unwrap(), vec!["confirm".to_string()]);
    }

    #[test]
    fn test_enter_without_focus_uses_primary_button() {
        use std::sync::{Arc, Mutex};
        let fired = Arc::new(Mutex::new(Vec::<String>::new()));
        let sink = fired.clone();

        let mut d = confirm_dialog().on_action(move |a| sink.lock().unwrap().push(a.to_string()));
        d.show();

        assert_eq!(d.focused_button, None);
        d.update(0.0, &[key(crate::framework::Key::Enter, false)]);
        assert_eq!(*fired.lock().unwrap(), vec!["confirm".to_string()]);
    }

    #[test]
    fn test_shift_tab_from_no_focus_selects_last() {
        let mut d = confirm_dialog();
        d.show();
        d.update(0.0, &[key(crate::framework::Key::Tab, true)]);
        assert_eq!(d.focused_button, Some(1), "Shift+Tab 应从末尾开始");
    }

    #[test]
    fn test_hide_resets_button_focus() {
        let mut d = confirm_dialog();
        d.show();
        d.update(0.0, &[key(crate::framework::Key::Tab, false)]);
        assert_eq!(d.focused_button, Some(0));
        d.hide();
        assert_eq!(d.focused_button, None, "关闭后不应残留按钮焦点");
    }
}
