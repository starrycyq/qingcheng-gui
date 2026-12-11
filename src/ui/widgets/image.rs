//! 图片组件 - 支持加载和显示 PNG/JPG/BMP 等常见格式
//!
//! # Example
//!
//! ```rust,ignore
//! let img = Image::from_file("icon.png")
//!     .with_rect(10.0, 10.0, 64.0, 64.0);
//! root.add_child(Box::new(img));
//! ```

use crate::framework::{Action, ComponentBase, Event, Rect, Size};
use crate::renderer::Renderer;
use glow::NativeTexture;
use image::GenericImageView;

/// 图片缩放模式
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ImageFit {
    /// 拉伸填满（默认）
    Fill,
    /// 保持比例，完全包含在区域内
    Contain,
    /// 保持比例，覆盖整个区域（可能裁剪）
    Cover,
    /// 原始大小，不缩放
    None,
    /// 缩放到指定尺寸
    ScaleDown,
}

pub struct Image {
    pub base: ComponentBase,
    /// 原始像素数据 (RGBA, 逐行存储)
    pixels: Vec<u8>,
    /// 图片原始宽度
    image_width: u32,
    /// 图片原始高度
    image_height: u32,
    /// 缓存纹理（首次渲染时上传）
    texture: Option<NativeTexture>,
    /// 纹理是否已上传
    #[allow(dead_code)]
    texture_uploaded: bool,
    /// 缩放模式
    fit: ImageFit,
    /// 图片路径（用于错误提示）
    #[allow(dead_code)]
    source: String,
}

impl Image {
    /// 从文件加载图片
    #[allow(dead_code)]
    pub fn from_file(path: &str) -> Self {
        match image::open(path) {
            Ok(img) => {
                let (w, h) = img.dimensions();
                let rgba = img.to_rgba8();
                Self {
                    base: ComponentBase::new(path).with_size(w as f32, h as f32),
                    pixels: rgba.into_raw(),
                    image_width: w,
                    image_height: h,
                    texture: None,
                    texture_uploaded: false,
                    fit: ImageFit::Fill,
                    source: path.to_string(),
                }
            }
            Err(e) => {
                eprintln!("[Image] 无法加载图片 '{}': {}", path, e);
                Self::placeholder(path, 64, 64)
            }
        }
    }

    /// 从字节数据加载图片
    #[allow(dead_code)]
    pub fn from_bytes(data: &[u8], name: &str) -> Self {
        match image::load_from_memory(data) {
            Ok(img) => {
                let (w, h) = img.dimensions();
                let rgba = img.to_rgba8();
                Self {
                    base: ComponentBase::new(name).with_size(w as f32, h as f32),
                    pixels: rgba.into_raw(),
                    image_width: w,
                    image_height: h,
                    texture: None,
                    texture_uploaded: false,
                    fit: ImageFit::Fill,
                    source: name.to_string(),
                }
            }
            Err(e) => {
                eprintln!("[Image] 无法解码图片 '{}': {}", name, e);
                Self::placeholder(name, 64, 64)
            }
        }
    }

    /// 创建占位图（加载失败时使用）
    fn placeholder(name: &str, w: u32, h: u32) -> Self {
        let pixels = vec![128u8, 128, 128, 255]; // 灰色占位
        Self {
            base: ComponentBase::new(name).with_size(w as f32, h as f32),
            pixels,
            image_width: 1,
            image_height: 1,
            texture: None,
            texture_uploaded: false,
            fit: ImageFit::Fill,
            source: name.to_string(),
        }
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

    #[allow(dead_code)]
    pub fn with_fit(mut self, fit: ImageFit) -> Self {
        self.fit = fit;
        self
    }

    /// 计算实际绘制区域（根据 fit 模式）
    fn draw_rect(&self, container: Rect) -> (f32, f32, f32, f32) {
        let iw = self.image_width as f32;
        let ih = self.image_height as f32;
        let cw = container.w;
        let ch = container.h;

        match self.fit {
            ImageFit::Fill => (container.x, container.y, cw, ch),
            ImageFit::Contain => {
                let scale = (cw / iw).min(ch / ih);
                let dw = iw * scale;
                let dh = ih * scale;
                (
                    container.x + (cw - dw) / 2.0,
                    container.y + (ch - dh) / 2.0,
                    dw,
                    dh,
                )
            }
            ImageFit::Cover => {
                let scale = (cw / iw).max(ch / ih);
                let dw = iw * scale;
                let dh = ih * scale;
                (
                    container.x + (cw - dw) / 2.0,
                    container.y + (ch - dh) / 2.0,
                    dw,
                    dh,
                )
            }
            ImageFit::None => (container.x, container.y, iw.min(cw), ih.min(ch)),
            ImageFit::ScaleDown => {
                if iw <= cw && ih <= ch {
                    (
                        container.x + (cw - iw) / 2.0,
                        container.y + (ch - ih) / 2.0,
                        iw,
                        ih,
                    )
                } else {
                    let scale = (cw / iw).min(ch / ih);
                    let dw = iw * scale;
                    let dh = ih * scale;
                    (
                        container.x + (cw - dw) / 2.0,
                        container.y + (ch - dh) / 2.0,
                        dw,
                        dh,
                    )
                }
            }
        }
    }
}

use crate::framework::Component;

impl Component for Image {
    fn id(&self) -> &str {
        &self.base.id
    }

    fn rect(&self) -> Rect {
        self.base.rect
    }

    fn set_rect(&mut self, rect: Rect) {
        // 只写绝对坐标；relative_rect 由父容器管理。
        // 之前把绝对坐标写进 relative_rect，Absolute 布局下会被二次叠加父偏移而漂移。
        self.base.rect = rect;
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

    fn style(&self) -> &crate::framework::Style {
        &self.base.style
    }
    fn set_style(&mut self, style: crate::framework::Style) {
        self.base.style = style;
    }
    fn layout(&self) -> &crate::framework::Layout {
        &self.base.layout
    }
    fn set_layout(&mut self, layout: crate::framework::Layout) {
        self.base.layout = layout;
    }

    fn size_hint(&self) -> Size {
        // 显式尺寸优先；否则用图片原始像素尺寸。
        if self.base.size.width > 0.0 || self.base.size.height > 0.0 {
            return Size::new(self.base.size.width, self.base.size.height);
        }
        Size::new(
            self.image_width.max(1) as f32,
            self.image_height.max(1) as f32,
        )
    }

    fn update(&mut self, _dt: f32, _events: &[Event]) -> Vec<Action> {
        Vec::new()
    }

    fn render(&self, renderer: &mut Renderer) {
        if !self.base.visible {
            return;
        }

        let rect = self.base.effective_rect();
        let style = &self.base.style;
        let alpha = self.base.effective_opacity();
        let (dx, dy, dw, dh) = self.draw_rect(rect);

        // 裁剪区域
        renderer.push_clip(rect.x, rect.y, rect.w, rect.h);

        if dw > 0.0 && dh > 0.0 && self.pixels.len() >= 4 {
            // 正常图片渲染
            renderer.draw_image(
                dx,
                dy,
                dw,
                dh,
                self.image_width,
                self.image_height,
                &self.pixels,
                self.texture,
            );
        } else {
            // 加载失败/占位图
            renderer.draw_rounded_rect(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                style.corner_radius,
                [0.94, 0.94, 0.96, alpha],
            );
            // 占位图标（简单的图片图标）
            let cx = rect.x + rect.w / 2.0;
            let cy = rect.y + rect.h / 2.0;
            let icon_color = [0.7, 0.7, 0.75, alpha];
            // 绘制一个简单的图片占位符（矩形框 + 山形）
            let s = (rect.w.min(rect.h) * 0.2).min(20.0);
            renderer.draw_rounded_rect_border(
                cx - s,
                cy - s * 0.7,
                s * 2.0,
                s * 1.4,
                2.0,
                1.5,
                icon_color,
            );
            // 山形
            renderer.draw_line(
                cx - s * 0.5,
                cy + s * 0.3,
                cx,
                cy - s * 0.2,
                1.5,
                icon_color,
            );
            renderer.draw_line(
                cx,
                cy - s * 0.2,
                cx + s * 0.6,
                cy + s * 0.4,
                1.5,
                icon_color,
            );
        }

        renderer.pop_clip();

        // 边框
        if style.border.width > 0.0 {
            renderer.draw_rounded_rect_border(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                style.corner_radius,
                style.border.width,
                [
                    style.border.color.r,
                    style.border.color.g,
                    style.border.color.b,
                    style.border.color.a * alpha,
                ],
            );
        }
    }
}

use crate::framework::Interactive;
impl Interactive for Image {
    fn is_hovered(&self) -> bool {
        false
    }
    fn is_pressed(&self) -> bool {
        false
    }
    fn is_focused(&self) -> bool {
        false
    }
}
