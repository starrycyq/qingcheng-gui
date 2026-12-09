use crate::framework::{ComponentBase, Event, Padding, Rect, Rgba, Style, TextAlign};
use crate::impl_component_base;
use crate::renderer::Renderer;
use crate::text::TextStyle as RenderTextStyle;

/// 文本截断方式
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum TextOverflow {
    /// 直接截断
    Clip,
    /// 显示省略号
    Ellipsis,
    /// 自动换行
    Wrap,
    /// 不处理
    None,
}

/// 文本装饰
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum TextDecoration {
    None,
    Underline,
    LineThrough,
    Overline,
}

pub struct Label {
    pub base: ComponentBase,
    text: String,
    /// 多行文本行高倍数
    line_height: f32,
    /// 最大行数（0 表示不限制）
    max_lines: usize,
    /// 文本截断方式
    overflow: TextOverflow,
    /// 文本装饰
    decoration: TextDecoration,
    /// 是否启用文字阴影
    text_shadow: Option<[f32; 4]>,
    /// 缓存的文本行（避免每帧重新分割）
    cached_lines: Vec<String>,
    /// 缓存是否过期
    cache_dirty: bool,
}

impl Label {
    pub fn new(id: &str, text: &str) -> Self {
        use crate::framework::qingcheng;
        let mut base = ComponentBase::new(id).with_size(200.0, 24.0);
        base.style = Style::default()
            .background(Rgba::TRANSPARENT)
            .foreground(qingcheng::light::TEXT_PRIMARY)
            .corner_radius(0.0)
            .padding(Padding::all(0.0));

        let mut label = Self {
            base,
            text: text.to_string(),
            line_height: 1.5,
            max_lines: 0,
            overflow: TextOverflow::None,
            decoration: TextDecoration::None,
            text_shadow: None,
            cached_lines: Vec::new(),
            cache_dirty: true,
        };
        label.rebuild_cache();
        label
    }

    #[allow(dead_code)]
    pub fn with_style(mut self, style: Style) -> Self {
        self.base.style = style;
        self
    }

    pub fn with_foreground(mut self, color: Rgba) -> Self {
        self.base.style.foreground = color;
        self
    }

    pub fn with_text_size(mut self, size: f32) -> Self {
        self.base.style.text_style.size = size;
        self.cache_dirty = true;
        self
    }

    pub fn with_text_align(mut self, align: TextAlign) -> Self {
        self.base.style.text_style.align = align;
        self.cache_dirty = true;
        self
    }

    #[allow(dead_code)]
    pub fn with_rect(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.base.rect = Rect::new(x, y, w, h);
        self.base.relative_rect = Rect::new(x, y, w, h);
        self.cache_dirty = true;
        self
    }

    #[allow(dead_code)]
    pub fn with_line_height(mut self, line_height: f32) -> Self {
        self.line_height = line_height.max(1.0);
        self.cache_dirty = true;
        self
    }

    #[allow(dead_code)]
    pub fn with_max_lines(mut self, max_lines: usize) -> Self {
        self.max_lines = max_lines;
        self.cache_dirty = true;
        self
    }

    #[allow(dead_code)]
    pub fn with_overflow(mut self, overflow: TextOverflow) -> Self {
        self.overflow = overflow;
        self.cache_dirty = true;
        self
    }

    #[allow(dead_code)]
    pub fn with_decoration(mut self, decoration: TextDecoration) -> Self {
        self.decoration = decoration;
        self
    }

    #[allow(dead_code)]
    pub fn with_text_shadow(mut self, color: [f32; 4]) -> Self {
        self.text_shadow = Some(color);
        self
    }

    #[allow(dead_code)]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// 重新构建文本缓存
    fn rebuild_cache(&mut self) {
        if !self.cache_dirty {
            return;
        }

        self.cached_lines.clear();

        if self.text.is_empty() {
            self.cache_dirty = false;
            return;
        }

        // 按换行符分割
        let raw_lines: Vec<&str> = self.text.split('\n').collect();

        match self.overflow {
            TextOverflow::Wrap => {
                // 自动换行：简化实现，按字符宽度估算
                for line in raw_lines {
                    if line.is_empty() {
                        self.cached_lines.push(String::new());
                        continue;
                    }
                    // 简单处理：如果单行太长，拆分成多行
                    // 实际应该根据字体和容器宽度计算
                    self.cached_lines.push(line.to_string());
                }
            }
            TextOverflow::Ellipsis => {
                // 省略号处理：仅保留第一行并添加省略号
                if let Some(first) = raw_lines.first() {
                    let mut line = first.to_string();
                    if raw_lines.len() > 1 || line.len() > 50 {
                        // 简化：如果文本太长，添加省略号
                        if line.len() > 50 {
                            line.truncate(47);
                            line.push_str("...");
                        }
                    }
                    self.cached_lines.push(line);
                }
            }
            _ => {
                // Clip 或 None：直接保留所有行
                for line in raw_lines {
                    self.cached_lines.push(line.to_string());
                }
            }
        }

        // 限制最大行数
        if self.max_lines > 0 && self.cached_lines.len() > self.max_lines {
            self.cached_lines.truncate(self.max_lines);
            // 最后一行添加省略号
            if let Some(last) = self.cached_lines.last_mut() {
                if last.len() > 3 {
                    last.truncate(last.len() - 3);
                }
                last.push_str("...");
            }
        }

        self.cache_dirty = false;
    }
}

impl_component_base!(Label {
    fn size_hint(&self) -> crate::framework::Size {
        if self.base.size.width > 0.0 || self.base.size.height > 0.0 {
            return self.base.size.clone();
        }
        // size 为 (0,0) 时：根据文本内容估算尺寸
        let font_size = self.base.style.text_style.size;
        let char_count = self.text.chars().count();
        if char_count == 0 {
            return crate::framework::Size::new(font_size.max(1.0), font_size * self.line_height);
        }
        // 多行文本：按换行符分割，取最长行宽度
        let lines: Vec<&str> = self.text.split('\n').collect();
        let text_width = lines.iter().map(|line| {
            line.chars().map(|c| {
                if (c as u32) > 127 { font_size } else { font_size * 0.6 }
            }).sum::<f32>()
        }).fold(0.0f32, f32::max);
        // 多行高度：首行 1.2em + 后续行 line_height * em
        let text_height = if lines.len() > 1 {
            let first_line_h = font_size * 1.2;
            let remaining_h = (lines.len() - 1) as f32 * font_size * self.line_height;
            first_line_h + remaining_h
        } else {
            font_size * self.line_height
        };
        crate::framework::Size::new(text_width.max(1.0), text_height.max(1.0))
    }

    fn update(&mut self, _dt: f32, _events: &[Event]) -> Vec<crate::framework::Action> {
        if self.cache_dirty {
            self.rebuild_cache();
        }
        Vec::new()
    }

    fn render(&self, renderer: &mut Renderer) {
        if !self.base.visible {
            return;
        }

        let rect = self.base.effective_rect();
        let style = &self.base.style;
        let alpha = self.base.effective_opacity();

        // 背景
        if style.background.a > 0.0 {
            renderer.draw_rounded_rect(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                style.corner_radius,
                [
                    style.background.r,
                    style.background.g,
                    style.background.b,
                    style.background.a * alpha,
                ],
            );
        }

        if self.text.is_empty() || self.cached_lines.is_empty() {
            return;
        }

        let line_height_px = style.text_style.size * self.line_height;

        // 文本样式
        let text_style = RenderTextStyle {
            size: style.text_style.size,
            color: [
                style.foreground.r,
                style.foreground.g,
                style.foreground.b,
                style.foreground.a * alpha,
            ],
            font_style: style.text_style.font_style,
            shadow: self.text_shadow.map(|c| crate::text::Shadow {
                offset_x: 1.0,
                offset_y: 1.0,
                blur: 2.0,
                color: c,
            }),
            outline: None,
            letter_spacing: style.text_style.letter_spacing,
            line_height: self.line_height,
            underline: self.decoration == TextDecoration::Underline,
            underline_color: if self.decoration == TextDecoration::Underline {
                [
                    style.foreground.r,
                    style.foreground.g,
                    style.foreground.b,
                    style.foreground.a * alpha,
                ]
            } else {
                [0.0, 0.0, 0.0, 0.0]
            },
            glow: None,
            gradient: None,
        };

        // 计算总高度
        let total_height = if self.cached_lines.len() > 1 {
            let first_line_h = style.text_style.size * 1.2;
            let remaining_lines_h = (self.cached_lines.len().saturating_sub(1)) as f32 * line_height_px;
            first_line_h + remaining_lines_h
        } else {
            let (_, th) = renderer.text_renderer.measure_text(
                &self.cached_lines[0],
                style.text_style.size,
                &style.text_style.font_family,
                style.text_style.font_style,
                style.text_style.letter_spacing,
            );
            th
        };

        // 渲染每一行
        for (i, line) in self.cached_lines.iter().enumerate() {
            if line.is_empty() {
                continue;
            }

            let (tw, th) = renderer.text_renderer.measure_text(
                line,
                style.text_style.size,
                &style.text_style.font_family,
                style.text_style.font_style,
                style.text_style.letter_spacing,
            );

            // 水平对齐
            let tx = match style.text_style.align {
                TextAlign::Left => rect.x + style.padding.left,
                TextAlign::Center => rect.x + (rect.w - tw) / 2.0,
                TextAlign::Right => rect.x + rect.w - tw - style.padding.right,
            };

            // 垂直位置
            let ty = if self.cached_lines.len() > 1 {
                // 当文字高度超出容器时，从顶部开始渲染而非居中，避免向上溢出与上方元素重叠
                let start_y = (rect.y + (rect.h - total_height) / 2.0).max(rect.y);
                start_y + i as f32 * line_height_px + (line_height_px - th) / 2.0
            } else {
                rect.y + (rect.h - th) / 2.0
            };

            renderer.draw_text(line, tx, ty, &text_style);
        }
    }
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framework::Component;

    fn make_label(id: &str, text: &str) -> Label {
        Label::new(id, text)
    }

    #[test]
    fn test_label_creation() {
        let l = make_label("lbl1", "Hello");
        assert_eq!(l.id(), "lbl1");
        assert_eq!(l.text(), "Hello");
    }

    #[test]
    fn test_label_with_foreground() {
        let l = Label::new("lbl1", "Hello")
            .with_foreground(Rgba::new(1.0, 0.0, 0.0, 1.0));
        assert_eq!(l.base.style.foreground.r, 1.0);
    }

    #[test]
    fn test_label_with_text_size() {
        let l = Label::new("lbl1", "Hello").with_text_size(20.0);
        assert_eq!(l.base.style.text_style.size, 20.0);
    }

    #[test]
    fn test_label_with_text_align() {
        let l = Label::new("lbl1", "Hello").with_text_align(TextAlign::Center);
        assert_eq!(l.base.style.text_style.align, TextAlign::Center);
    }

    #[test]
    fn test_label_size_hint() {
        let l = make_label("lbl1", "Hello");
        let hint = l.size_hint();
        // Default size
        assert_eq!(hint.width, 200.0);
        assert_eq!(hint.height, 24.0);
    }

    #[test]
    fn test_label_cache_rebuild() {
        let l = make_label("lbl1", "Line1\nLine2");
        assert_eq!(l.cached_lines.len(), 2);
        assert_eq!(l.cached_lines[0], "Line1");
        assert_eq!(l.cached_lines[1], "Line2");
    }

    #[test]
    fn test_label_overflow_ellipsis() {
        let mut l = make_label("lbl1", &"a".repeat(60));
        l.overflow = TextOverflow::Ellipsis;
        l.cache_dirty = true;
        l.rebuild_cache();
        assert_eq!(l.cached_lines.len(), 1);
        assert!(l.cached_lines[0].ends_with("..."));
    }

    #[test]
    fn test_label_max_lines() {
        let mut l = make_label("lbl1", "L1\nL2\nL3\nL4");
        l.max_lines = 2;
        l.cache_dirty = true;
        l.rebuild_cache();
        assert_eq!(l.cached_lines.len(), 2);
        // Last line should have ellipsis
        assert!(l.cached_lines[1].ends_with("..."));
    }

    #[test]
    fn test_label_empty_text() {
        let l = make_label("lbl1", "");
        assert!(l.cached_lines.is_empty());
    }
}
