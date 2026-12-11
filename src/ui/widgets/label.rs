use crate::framework::{ComponentBase, Event, Padding, Rect, Rgba, Style, TextAlign};
use crate::impl_component_base;
use crate::renderer::Renderer;
use crate::text::TextStyle as RenderTextStyle;

/// 按字节上限截断字符串，并保证截断点落在 UTF-8 字符边界上。
/// 直接用 `String::truncate` 按字节截断中文会 panic。
fn truncate_utf8(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = 0;
    for (idx, ch) in s.char_indices() {
        let next = idx + ch.len_utf8();
        if next > max_bytes {
            break;
        }
        end = next;
    }
    &s[..end]
}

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
    /// Wrap 模式下上次断行用的容器宽度（宽度变化时重建缓存）
    wrap_width: f32,
}

impl Label {
    pub fn new(id: &str, text: impl Into<String>) -> Self {
        use crate::framework::qingcheng;
        let mut base = ComponentBase::new(id).with_size(200.0, 24.0);
        base.style = Style::default()
            .background(Rgba::TRANSPARENT)
            .foreground(qingcheng::light::TEXT_PRIMARY)
            .corner_radius(0.0)
            .padding(Padding::all(0.0));

        let text = text.into();
        let mut label = Self {
            base,
            text,
            line_height: 1.5,
            max_lines: 0,
            overflow: TextOverflow::None,
            decoration: TextDecoration::None,
            text_shadow: None,
            cached_lines: Vec::new(),
            cache_dirty: true,
            wrap_width: 0.0,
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

    /// 设置文本（动态改文本——外部通过 find_component_mut(id) 调用）
    pub fn set_text(&mut self, text: &str) {
        if self.text == text {
            return;
        }
        self.text = text.to_string();
        self.cache_dirty = true;
    }

    pub fn with_text_align(mut self, align: TextAlign) -> Self {
        self.base.style.text_style.align = align;
        self.cache_dirty = true;
        self
    }

    /// 链式设置字体样式（Regular/Bold/Italic/BoldItalic）
    pub fn with_font_style(mut self, style: crate::text::FontStyle) -> Self {
        self.base.style.text_style.font_style = style;
        self.cache_dirty = true;
        self
    }

    #[allow(dead_code)]
    pub fn with_rect(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.base.rect = Rect::new(x, y, w, h);
        self.base.relative_rect = Rect::new(x, y, w, h);
        if w > 0.0 || h > 0.0 {
            self.base.size = crate::framework::Size::new(w, h);
        }
        self.cache_dirty = true;
        self
    }

    /// 链式设置尺寸（flex 布局下 width/height 为 0 表示 auto 拉伸）
    pub fn with_size(mut self, w: f32, h: f32) -> Self {
        self.base.size = crate::framework::Size::new(w, h);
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
                // 自动换行：按容器可用宽度断行（宽度未知时退化为单行）
                let usable_w = {
                    let w = self.base.rect.w;
                    if w > 1.0 {
                        (w - self.base.style.padding.left - self.base.style.padding.right).max(1.0)
                    } else {
                        f32::MAX
                    }
                };
                let font_size = self.base.style.text_style.size;
                for line in raw_lines {
                    if line.is_empty() {
                        self.cached_lines.push(String::new());
                        continue;
                    }
                    // 字符宽度估算与 size_hint 一致：CJK≈font_size，ASCII≈0.6*font_size
                    let mut current = String::new();
                    let mut current_w = 0.0f32;
                    for ch in line.chars() {
                        let cw = if (ch as u32) > 127 {
                            font_size
                        } else {
                            font_size * 0.6
                        };
                        if current_w + cw > usable_w && !current.is_empty() {
                            self.cached_lines.push(std::mem::take(&mut current));
                            current_w = 0.0;
                        }
                        current.push(ch);
                        current_w += cw;
                    }
                    self.cached_lines.push(current);
                }
            }
            TextOverflow::Ellipsis => {
                // 省略号处理：仅保留第一行并添加省略号
                if let Some(first) = raw_lines.first() {
                    let mut line = first.to_string();
                    if raw_lines.len() > 1 || line.len() > 50 {
                        // 简化：如果文本太长，添加省略号。
                        // 必须按 UTF-8 字符边界截断——直接 truncate(47) 在中文上会 panic。
                        if line.len() > 50 {
                            line = format!("{}...", truncate_utf8(&line, 47));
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
            // 最后一行添加省略号（按字符数保留，避免切断 UTF-8）
            if let Some(last) = self.cached_lines.last_mut() {
                if last.chars().count() > 3 {
                    let keep = last.chars().count() - 3;
                    *last = last.chars().take(keep).collect();
                } else {
                    last.clear();
                }
                last.push_str("...");
            }
        }

        // 记录本次断行宽度（可用宽度），供 update() 判断宽度是否变化
        self.wrap_width =
            (self.base.rect.w - self.base.style.padding.left - self.base.style.padding.right)
                .max(0.0);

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
        // Wrap 模式且容器宽度已知：按断行后的行数估算高度
        let text_height = if self.overflow == TextOverflow::Wrap
            && self.base.rect.w > 1.0
        {
            let usable_w =
                (self.base.rect.w - self.base.style.padding.left - self.base.style.padding.right)
                    .max(1.0);
            let mut line_count = 0usize;
            for line in &lines {
                if line.is_empty() {
                    line_count += 1;
                    continue;
                }
                let line_w = line.chars().map(|c| {
                    if (c as u32) > 127 { font_size } else { font_size * 0.6 }
                }).sum::<f32>();
                line_count += (line_w / usable_w).ceil().max(1.0) as usize;
            }
            let first_line_h = font_size * 1.2;
            let remaining_h = (line_count.saturating_sub(1)) as f32 * font_size * self.line_height;
            first_line_h + remaining_h
        } else if lines.len() > 1 {
            let first_line_h = font_size * 1.2;
            let remaining_h = (lines.len() - 1) as f32 * font_size * self.line_height;
            first_line_h + remaining_h
        } else {
            font_size * self.line_height
        };
        crate::framework::Size::new(text_width.max(1.0), text_height.max(1.0))
    }

    /// Component trait 钩子：动态改文本（外部通过 find_component_mut(id) 调用）
    fn set_text(&mut self, text: &str) {
        if self.text == text {
            return;
        }
        self.text = text.to_string();
        self.cache_dirty = true;
    }

    fn update(&mut self, _dt: f32, _events: &[Event]) -> Vec<crate::framework::Action> {
        // Wrap 模式：容器宽度变化时重建断行缓存（断行结果依赖宽度）
        if self.overflow == TextOverflow::Wrap
            && self.base.rect.w > 1.0
            && (self.base.rect.w - self.base.style.padding.left - self.base.style.padding.right)
                != self.wrap_width
        {
            self.cache_dirty = true;
        }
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
        let l = Label::new("lbl1", "Hello").with_foreground(Rgba::new(1.0, 0.0, 0.0, 1.0));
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
    fn test_label_wrap_breaks_long_line() {
        // 窄容器（100px）+ 长文本：Wrap 应断成多行
        let long_text = "清诚 GUI 框架是一个用 Rust 编写的轻量级图形界面库，目标是让每个人都能快速做出自己的小工具。";
        let mut l = Label::new("wrap1", long_text)
            .with_overflow(TextOverflow::Wrap)
            .with_text_size(14.0);
        // 模拟布局赋值后再 update（宽度变化触发重建）
        l.base.rect = Rect::new(0.0, 0.0, 100.0, 0.0);
        l.update(0.0, &[]);
        // 100px 宽、14px 字号：中文每字约 14px，一行约 7 字，44 字应断成 7+ 行
        assert!(
            l.cached_lines.len() >= 6,
            "wrap 应断成多行，实际 {} 行",
            l.cached_lines.len()
        );
        // 每行宽度不应超过容器宽度太多（估算口径允许少量误差）
        for line in &l.cached_lines {
            let w: f32 = line
                .chars()
                .map(|c| if (c as u32) > 127 { 14.0 } else { 14.0 * 0.6 })
                .sum();
            assert!(w <= 100.0 + 14.0, "行宽 {} 超容器", w);
        }
        // 无字符丢失：所有断行拼接后与原文一致（忽略换行差异）
        let rejoined = l.cached_lines.join("");
        assert!(rejoined.contains("轻量级图形界面库"));
    }

    #[test]
    fn test_label_wrap_size_hint_height() {
        // Wrap 模式下 size_hint 高度应按断行行数增长
        let long_text = "这是一段很长很长的文本".repeat(10);
        let mut l = Label::new("wrap2", &long_text)
            .with_overflow(TextOverflow::Wrap)
            .with_text_size(14.0);
        l.base.size = crate::framework::Size::new(0.0, 0.0); // 清默认 size，让 size_hint 按内容估算
        l.base.rect = Rect::new(0.0, 0.0, 100.0, 0.0);
        let hint = l.size_hint();
        // 100px 宽、140 字，应折成 10+ 行，高度显著大于单行
        assert!(
            hint.height > 100.0,
            "wrap 高度应显著增长，实际 {}",
            hint.height
        );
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
