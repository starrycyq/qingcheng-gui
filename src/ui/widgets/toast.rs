use crate::framework::{
    Animation, Component, ComponentBase, Easing, Event, Padding, Rect, Size, Style,
};
use crate::impl_component_base;
use crate::renderer::Renderer;
use crate::text::TextStyle as RenderTextStyle;
use std::time::{Duration, Instant};

/// Toast 类型
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub enum ToastType {
    Info,
    Success,
    Warning,
    Error,
}

pub struct Toast {
    pub base: ComponentBase,
    message: String,
    toast_type: ToastType,
    created_at: Instant,
    duration: Duration,
    slide_anim: Animation,
    opacity_anim: Animation,
}

impl Toast {
    pub fn new(id: &str, message: &str, toast_type: ToastType) -> Self {
        let mut base = ComponentBase::new(id).with_size(320.0, 48.0);
        base.style = Self::style_for_type(toast_type);

        let mut slide_anim = Animation::new(1.0);
        slide_anim.set_target(0.0);
        slide_anim.duration = 0.35;
        slide_anim.easing = Easing::EaseOutBack;

        let mut opacity_anim = Animation::new(0.0);
        opacity_anim.set_target(1.0);
        opacity_anim.duration = 0.25;

        Self {
            base,
            message: message.to_string(),
            toast_type,
            created_at: Instant::now(),
            duration: Duration::from_secs(3),
            slide_anim,
            opacity_anim,
        }
    }

    #[allow(dead_code)]
    pub fn with_duration(mut self, seconds: u64) -> Self {
        self.duration = Duration::from_secs(seconds);
        self
    }

    fn style_for_type(toast_type: ToastType) -> Style {
        use crate::framework::qingcheng;
        use crate::framework::{Border, Shadow};

        let (bg, border_color) = match toast_type {
            ToastType::Info => (
                qingcheng::semantic::INFO.with_alpha(0.1),
                qingcheng::semantic::INFO,
            ),
            ToastType::Success => (
                qingcheng::semantic::SUCCESS.with_alpha(0.1),
                qingcheng::semantic::SUCCESS,
            ),
            ToastType::Warning => (
                qingcheng::semantic::WARNING.with_alpha(0.1),
                qingcheng::semantic::WARNING,
            ),
            ToastType::Error => (
                qingcheng::semantic::ERROR.with_alpha(0.1),
                qingcheng::semantic::ERROR,
            ),
        };

        Style::default()
            .background(bg)
            .foreground(qingcheng::neutral::C800)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::symmetric(qingcheng::SPACING_MD as f32, 12.0))
            .border(Border::new(1.0, border_color.with_alpha(0.3)))
            .shadow(Shadow::new(
                0.0,
                4.0,
                16.0,
                qingcheng::neutral::C900.with_alpha(0.15),
            ))
    }

    fn icon_for_type(&self) -> &'static str {
        match self.toast_type {
            ToastType::Info => "●",
            ToastType::Success => "✓",
            ToastType::Warning => "▲",
            ToastType::Error => "✕",
        }
    }

    pub fn is_expired(&self) -> bool {
        self.created_at.elapsed() > self.duration
    }

    pub fn dismiss(&mut self) {
        self.opacity_anim.set_target(0.0);
        self.slide_anim.set_target(1.0);
    }

    pub fn is_dismissed(&self) -> bool {
        // 只有"目标就是 0（已调用 dismiss）且已经淡到 0"才算消失。
        // 入场时 current 也是 0，若只看 current，任何 dt=0 的 update 都会把
        // 刚弹出的 toast 立刻移除。
        self.opacity_anim.to < 0.01 && self.opacity_anim.current < 0.01
    }

    pub fn has_active_animations(&self) -> bool {
        self.slide_anim.is_active() || self.opacity_anim.is_active()
    }
}

impl_component_base!(Toast {
    fn size_hint(&self) -> Size {
        Size::new(self.base.size.width, self.base.size.height)
    }

    fn update(&mut self, dt: f32, _events: &[Event]) -> Vec<crate::framework::Action> {
        self.slide_anim.update(dt);
        self.opacity_anim.update(dt);

        if self.is_expired() && self.opacity_anim.to > 0.01 {
            self.dismiss();
        }

        Vec::new()
    }

    fn render(&self, renderer: &mut Renderer) {
        let rect = self.base.rect;
        let style = &self.base.style;

        // 应用滑入动画偏移
        let slide_offset = self.slide_anim.current * 50.0;
        let opacity = self.opacity_anim.current;

        if opacity < 0.01 {
            return;
        }

        // 背景（带透明度）
        let bg = style
            .background
            .with_alpha(style.background.a * opacity)
            .to_array();
        renderer.draw_rounded_rect(
            rect.x,
            rect.y + slide_offset,
            rect.w,
            rect.h,
            style.corner_radius,
            bg,
        );

        // 边框
        if style.border.width > 0.0 {
            let border_color = style
                .border
                .color
                .with_alpha(style.border.color.a * opacity)
                .to_array();
            renderer.draw_rounded_rect_border(
                rect.x,
                rect.y + slide_offset,
                rect.w,
                rect.h,
                style.corner_radius,
                style.border.width,
                border_color,
            );
        }

        // 图标和文字 - 精确垂直居中
        let icon = self.icon_for_type();
        let icon_color = style
            .border
            .color
            .with_alpha(style.border.color.a * opacity)
            .to_array();
        let icon_style = RenderTextStyle {
            size: 14.0,
            color: icon_color,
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

        // 先测量再绘制，避免同时持有 text_renderer 和 renderer 的借用
        let (icon_tw, icon_th) = {
            let tr = renderer.text_renderer();
            tr.measure_text(icon, 14.0, "", crate::text::FontStyle::Regular, 0.0)
        };
        let icon_x = rect.x + style.padding.left;
        let icon_y = rect.y + slide_offset + (rect.h - icon_th) / 2.0;
        renderer.draw_text(icon, icon_x, icon_y, &icon_style);

        // 消息文字
        let text_color = style
            .foreground
            .with_alpha(style.foreground.a * opacity)
            .to_array();
        let text_style = RenderTextStyle {
            size: 14.0,
            color: text_color,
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

        let (_msg_tw, msg_th) = {
            let tr = renderer.text_renderer();
            tr.measure_text(&self.message, 14.0, "", crate::text::FontStyle::Regular, 0.0)
        };
        let text_x = icon_x + icon_tw + 10.0;
        let text_y = rect.y + slide_offset + (rect.h - msg_th) / 2.0;
        renderer.draw_text(&self.message, text_x, text_y, &text_style);
    }
});

pub struct ToastManager {
    toasts: Vec<Toast>,
    next_id: u64,
}

impl ToastManager {
    pub fn new() -> Self {
        Self {
            toasts: Vec::new(),
            next_id: 0,
        }
    }

    pub fn show(&mut self, message: &str, toast_type: ToastType) {
        let id = format!("toast_{}", self.next_id);
        self.next_id += 1;

        let toast = Toast::new(&id, message, toast_type);
        self.toasts.push(toast);
    }

    #[allow(dead_code)]
    pub fn show_success(&mut self, message: &str) {
        self.show(message, ToastType::Success);
    }

    #[allow(dead_code)]
    pub fn show_error(&mut self, message: &str) {
        self.show(message, ToastType::Error);
    }

    #[allow(dead_code)]
    pub fn show_warning(&mut self, message: &str) {
        self.show(message, ToastType::Warning);
    }

    pub fn show_info(&mut self, message: &str) {
        self.show(message, ToastType::Info);
    }

    pub fn update(&mut self, dt: f32, events: &[Event]) {
        // 更新所有 toast
        for toast in &mut self.toasts {
            toast.update(dt, events);
        }

        // 移除已消失的 toast
        self.toasts.retain(|t| !t.is_dismissed());
    }

    pub fn render(&mut self, renderer: &mut Renderer) {
        for toast in &mut self.toasts {
            toast.render(renderer);
        }
    }

    pub fn layout(&mut self, start_x: f32, start_y: f32, gap: f32) {
        let mut current_y = start_y;

        for toast in &mut self.toasts {
            // toast 不在组件树里，rect 可能为 0：用 size 兜底
            let w = toast.base.rect.w.max(toast.base.size.width);
            let h = toast.base.rect.h.max(toast.base.size.height);
            toast.set_rect(Rect::new(start_x, current_y, w, h));
            current_y += h + gap;
        }
    }

    /// 是否有可见的 Toast（用于判断是否需要持续刷新）
    #[allow(dead_code)]
    pub fn has_visible(&self) -> bool {
        !self.toasts.is_empty()
    }

    /// 是否有活跃动画的 Toast
    pub fn has_active_animations(&self) -> bool {
        self.toasts.iter().any(|t| t.has_active_animations())
    }

    #[allow(dead_code)]
    pub fn clear(&mut self) {
        self.toasts.clear();
    }
}
