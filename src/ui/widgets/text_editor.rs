use crate::framework::{ComponentBase, Event, Key, Padding, Rect, Rgba, Style};
use crate::impl_component_base;
use crate::renderer::Renderer;

/// 多行文本编辑器：行缓冲 + 光标 + 选区 + 键盘/鼠标编辑。
/// 光标以 (行, 列) 字节偏移表示；选区 anchor + cursor 两点。
pub struct TextEditor {
    pub base: ComponentBase,
    lines: Vec<String>,
    /// 光标字节位置（全局：行 * 累计前缀 + 列）
    cursor: usize,
    /// 选区锚点（无选区时 None）
    selection: Option<usize>,
    /// 滚动偏移（像素）
    scroll_y: f32,
    /// 鼠标拖拽选区中
    selecting: bool,
    focused: bool,
    cursor_visible: bool,
    cursor_blink_timer: f32,
    /// 选区高亮色
    selection_bg: Rgba,
    /// 等宽估算字符宽度（CJK 按 2 计）
    char_width_cache: Vec<f32>,
}

impl TextEditor {
    pub fn new(id: &str, text: &str) -> Self {
        use crate::framework::qingcheng;
        let mut base = ComponentBase::new(id).with_size(400.0, 200.0);
        base.style = Style::default()
            .background(qingcheng::light::BG_PRIMARY)
            .padding(Padding::all(8.0));

        let lines: Vec<String> = if text.is_empty() {
            vec![String::new()]
        } else {
            text.split('\n').map(|s| s.to_string()).collect()
        };

        // 光标初始在全文末尾
        let mut init_cursor = 0usize;
        for l in &lines {
            init_cursor += l.len() + 1;
        }
        init_cursor = init_cursor.saturating_sub(1);

        Self {
            cursor: init_cursor,
            selection: None,
            scroll_y: 0.0,
            selecting: false,
            focused: false,
            cursor_visible: true,
            cursor_blink_timer: 0.0,
            selection_bg: qingcheng::light::BG_TERTIARY,
            char_width_cache: Vec::new(),
            base,
            lines,
        }
    }

    /// 链式设置尺寸（0 为 auto）
    pub fn with_size(mut self, w: f32, h: f32) -> Self {
        self.base.size = crate::framework::Size::new(w, h);
        self
    }

    /// 全文（\n 连接）
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    /// 设置全文
    pub fn set_text(&mut self, text: &str) {
        self.lines = if text.is_empty() {
            vec![String::new()]
        } else {
            text.split('\n').map(|s| s.to_string()).collect()
        };
        // 光标重置到全文末尾（字符口径）
        let mut init_cursor = 0usize;
        for l in &self.lines {
            init_cursor += l.chars().count() + 1;
        }
        self.cursor = init_cursor.saturating_sub(1);
        self.clamp_cursor();
        self.selection = None;
        self.invalidate_cache();
    }

    /// 总字符长度（含换行）
    fn total_len(&self) -> usize {
        self.lines.iter().map(|l| l.chars().count()).sum::<usize>()
            + self.lines.len().saturating_sub(1) // \n 分隔
    }

    /// 全局字符偏移 → (行, 行内字符列)
    fn split_offset(&self, offset: usize) -> (usize, usize) {
        let mut remaining = offset;
        for (i, line) in self.lines.iter().enumerate() {
            let line_chars = line.chars().count();
            if remaining <= line_chars {
                return (i, remaining);
            }
            remaining -= line_chars + 1; // +1 换行
        }
        (
            self.lines.len().saturating_sub(1),
            self.lines.last().map(|l| l.chars().count()).unwrap_or(0),
        )
    }

    /// 光标钳制到合法范围
    fn clamp_cursor(&mut self) {
        let max = self.total_len();
        if self.cursor > max {
            self.cursor = max;
        }
    }

    /// 缓存失效：文本/宽度变化时重算字符宽度
    fn invalidate_cache(&mut self) {
        self.char_width_cache.clear();
    }

    /// 计算每字符显示宽度（CJK=2，其余=1，估算口径与 Label 一致）
    fn char_widths(&self, text: &str, font_size: f32) -> Vec<f32> {
        text.chars()
            .map(|c| if (c as u32) > 127 { font_size } else { font_size * 0.6 })
            .collect()
    }

    // ==================== 编辑操作 ====================

    /// 在光标处插入字符
    fn insert_char(&mut self, ch: char) {
        if ch == '\n' {
            self.insert_newline();
            return;
        }
        let (line, col) = self.split_offset(self.cursor);
        if line >= self.lines.len() {
            return;
        }
        {
            let l = &mut self.lines[line];
            let mut chars: Vec<char> = l.chars().collect();
            chars.insert(col, ch);
            *l = chars.into_iter().collect();
        }
        self.cursor += 1;
        self.clamp_cursor();
        self.selection = None;
        self.invalidate_cache();
    }

    /// 插入换行：光标处一分为二
    fn insert_newline(&mut self) {
        let (line, col) = self.split_offset(self.cursor);
        if line >= self.lines.len() {
            return;
        }
        let line_text = &self.lines[line];
        // col 是字符索引，直接按字符切分
        let char_col = col;
        let left: String = line_text.chars().take(char_col).collect();
        let right: String = line_text.chars().skip(char_col).collect();
        self.lines[line] = left;
        self.lines.insert(line + 1, right);
        // 光标 = 新行行首 + 原列（字符数）
        self.cursor = Self::prefix_len(&self.lines, line) + char_col;
        self.clamp_cursor();
        self.selection = None;
        self.invalidate_cache();
    }

    /// 删除光标前一个字符（退格）
    fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        let (line, col) = self.split_offset(self.cursor);
        if col > 0 {
            let l = &mut self.lines[line];
            let mut chars: Vec<char> = l.chars().collect();
            chars.remove(col - 1);
            *l = chars.into_iter().collect();
            self.cursor -= 1;
        } else if line > 0 {
            // 跨行合并
            let target = self.lines[line - 1].chars().count();
            let cur: String = self.lines[line].clone();
            self.lines[line - 1].push_str(&cur);
            self.lines.remove(line);
            self.cursor = Self::prefix_len(&self.lines, line - 1) + target;
            self.clamp_cursor();
        }
        self.selection = None;
        self.invalidate_cache();
    }

    /// 删除光标后一个字符（Delete 键）
    fn delete_forward(&mut self) {
        let total = self.total_len();
        if self.cursor >= total {
            return;
        }
        let (line, col) = self.split_offset(self.cursor);
        let line_chars = self.lines[line].chars().count();
        if col < line_chars {
            let l = &mut self.lines[line];
            let mut chars: Vec<char> = l.chars().collect();
            chars.remove(col);
            *l = chars.into_iter().collect();
        } else if line + 1 < self.lines.len() {
            // 跨行合并（删换行）
            let cur = self.lines[line + 1].clone();
            self.lines[line].push_str(&cur);
            self.lines.remove(line + 1);
        }
        self.clamp_cursor();
        self.selection = None;
        self.invalidate_cache();
    }

    /// 行前缀字符累计（行首的全局字符偏移）
    fn prefix_len(lines: &[String], up_to_line: usize) -> usize {
        lines[..up_to_line].iter().map(|l| l.chars().count() + 1).sum::<usize>()
    }

    // ==================== 光标移动 ====================

    fn move_cursor(&mut self, dx: i32, dy: i32) {
        let (line, col) = self.split_offset(self.cursor);
        let line = (line as i64 + dy as i64).clamp(0, self.lines.len() as i64 - 1) as usize;
        let line_len = self.lines[line].chars().count() as i64;
        let col = ((col as i64 + dx as i64).clamp(0, line_len)) as usize;
        self.cursor = Self::prefix_len(&self.lines, line) + col;
        self.clamp_cursor();
    }

    fn move_home(&mut self) {
        let (line, _) = self.split_offset(self.cursor);
        self.cursor = Self::prefix_len(&self.lines, line);
        self.clamp_cursor();
    }

    fn move_end(&mut self) {
        let (line, _) = self.split_offset(self.cursor);
        let line_len = self.lines[line].len();
        self.cursor = Self::prefix_len(&self.lines, line) + line_len;
        self.clamp_cursor();
    }

    fn move_page(&mut self, dy: i32) {
        // 每页约 10 行
        self.move_cursor(0, dy * 10);
    }

    /// 删除选区
    fn delete_selection(&mut self) {
        if let Some(anchor) = self.selection.take() {
            let (lo, hi) = if anchor <= self.cursor {
                (anchor, self.cursor)
            } else {
                (self.cursor, anchor)
            };
            if lo == hi {
                return;
            }
            self.delete_range(lo, hi);
        }
    }

    /// 删除区间 [lo, hi)
    fn delete_range(&mut self, lo: usize, hi: usize) {
        let total = self.total_len();
        let hi = hi.min(total);
        if lo >= hi {
            return;
        }
        let (lo_line, lo_col) = self.split_offset(lo);
        let (hi_line, hi_col) = self.split_offset(hi);
        if lo_line == hi_line {
            let l = &mut self.lines[lo_line];
            let chars: Vec<char> = l.chars().collect();
            let new: String = chars[..lo_col].iter().chain(chars[hi_col.min(chars.len())..].iter()).collect();
            *l = new;
            self.cursor = lo;
        } else {
            // 跨行：保留 lo 行 lo_col 之前 + hi 行 hi_col 之后的尾巴
            let tail: String = self.lines[hi_line].chars().skip(hi_col).collect();
            {
                let l = &mut self.lines[lo_line];
                let chars: Vec<char> = l.chars().collect();
                *l = chars[..lo_col].iter().collect();
            }
            // 删掉 lo_line 之后的所有行（尾巴已并入 lo_line）
            self.lines.truncate(lo_line + 1);
            self.lines[lo_line].push_str(&tail);
            self.cursor = lo;
        }
        self.clamp_cursor();
        self.invalidate_cache();
    }

    /// 全选
    fn select_all(&mut self) {
        self.selection = Some(0);
        self.cursor = self.total_len();
        self.clamp_cursor();
    }

    /// 鼠标坐标 → (行, 行内字符列) 估算
    fn position_to_cursor(&self, x: f32, y: f32) -> (usize, usize) {
        let padding = self.base.style.padding;
        let font_size = self.base.style.text_style.size;
        let line_h = font_size * 1.5;
        let usable_x = x - self.base.rect.x - padding.left;
        let usable_y = y - self.base.rect.y - padding.top + self.scroll_y;
        let line = ((usable_y / line_h) as usize).min(self.lines.len().saturating_sub(1));
        let line_text = &self.lines[line];
        let widths = self.char_widths(line_text, font_size);
        let mut col = 0usize;
        let mut acc = 0.0f32;
        for (i, w) in widths.iter().enumerate() {
            if usable_x < acc + w * 0.5 {
                break;
            }
            acc += w;
            col = i + 1;
        }
        col = col.min(line_text.chars().count());
        (line, col)
    }
}

impl_component_base!(TextEditor {
    fn size_hint(&self) -> crate::framework::Size {
        if self.base.size.width > 0.0 || self.base.size.height > 0.0 {
            return self.base.size.clone();
        }
        crate::framework::Size::new(400.0, 200.0)
    }

    fn update(&mut self, dt: f32, events: &[Event]) -> Vec<crate::framework::Action> {
        // 光标闪烁（聚焦时 0.5s 周期）
        if self.focused {
            self.cursor_blink_timer += dt;
            if self.cursor_blink_timer >= 0.5 {
                self.cursor_blink_timer = 0.0;
                self.cursor_visible = !self.cursor_visible;
            }
        } else {
            self.cursor_visible = false;
        }

        let mut actions = Vec::new();

        for event in events {
            match event {
                Event::MouseDown { x, y, .. } => {
                    self.focused = true;
                    self.cursor_blink_timer = 0.0;
                    self.cursor_visible = true;
                    // 点击定位光标（按行/列估算）
                    let (line, col) = self.position_to_cursor(*x, *y);
                    self.cursor = Self::prefix_len(&self.lines, line) + col;
                    self.clamp_cursor();
                    self.selection = Some(self.cursor);
                    self.selecting = true;
                    actions.push(crate::framework::Action::RequestFocus {
                        component_id: self.id().to_string(),
                    });
                }
                Event::MouseMove { x, y } if self.selecting => {
                    let (line, col) = self.position_to_cursor(*x, *y);
                    self.cursor = Self::prefix_len(&self.lines, line) + col;
                    self.clamp_cursor();
                }
                Event::MouseUp { .. } => {
                    self.selecting = false;
                }
                Event::CharInput { ch } => {
                    if self.focused {
                        self.delete_selection();
                        self.insert_char(*ch);
                        self.cursor_blink_timer = 0.0;
                        self.cursor_visible = true;
                    }
                }
                Event::FileDrop { path } => {
                    // 文件拖入：把路径插入光标处（文件路径引用场景）
                    if self.focused {
                        for ch in path.chars() {
                            self.insert_char(ch);
                        }
                    }
                }
                Event::ImeCommit { text } => {
                    if self.focused {
                        self.delete_selection();
                        for ch in text.chars() {
                            self.insert_char(ch);
                        }
                        self.cursor_blink_timer = 0.0;
                        self.cursor_visible = true;
                    }
                }
                Event::KeyDown { key, modifiers } => {
                    if self.focused {
                        match key {
                            Key::Left => {
                                if modifiers.shift {
                                    // 扩展选区
                                    if let Some(a) = self.selection {
                                        self.cursor = (self.cursor as i64 - 1).max(a as i64) as usize;
                                        self.clamp_cursor();
                                    } else {
                                        self.move_cursor(-1, 0);
                                    }
                            } else {
                                self.selection = None;
                                self.move_cursor(-1, 0);
                            }
                        }
                        Key::Right => {
                            if modifiers.shift {
                            if let Some(_a) = self.selection {
                                    self.cursor = (self.cursor as i64 + 1).min(self.total_len() as i64) as usize;
                                    self.clamp_cursor();
                                } else {
                                    self.move_cursor(1, 0);
                                }
                            } else {
                                self.selection = None;
                                self.move_cursor(1, 0);
                            }
                        }
                        Key::Up => {
                            self.selection = None;
                            self.move_cursor(0, -1);
                        }
                        Key::Down => {
                            self.selection = None;
                            self.move_cursor(0, 1);
                        }
                        Key::Home => {
                            self.selection = None;
                            self.move_home();
                        }
                        Key::End => {
                            self.selection = None;
                            self.move_end();
                        }
                        Key::PageUp => {
                            self.selection = None;
                            self.move_page(-1);
                        }
                        Key::PageDown => {
                            self.selection = None;
                            self.move_page(1);
                        }
                        Key::Backspace => {
                            if self.selection.is_some() {
                                self.delete_selection();
                            } else {
                                self.backspace();
                            }
                        }
                        Key::Delete => {
                            if self.selection.is_some() {
                                self.delete_selection();
                            } else {
                                self.delete_forward();
                            }
                        }
                        Key::Enter => {
                            if self.selection.is_some() {
                                self.delete_selection();
                            }
                            self.insert_newline();
                        }
                        Key::A if modifiers.ctrl => {
                            self.select_all();
                        }
                        Key::C if modifiers.ctrl => {
                            // 复制选区（无选区则复制当前行）
                            let text = match self.selection {
                                Some(a) => {
                                    let lo = a.min(self.cursor);
                                    let hi = a.max(self.cursor);
                                    if lo == hi {
                                        let (line, _) = self.split_offset(self.cursor);
                                        self.lines[line].clone()
                                    } else {
                                        let full: Vec<char> = self.text().chars().collect();
                                        full[lo..hi].iter().collect()
                                    }
                                }
                                None => {
                                    let (line, _) = self.split_offset(self.cursor);
                                    self.lines[line].clone()
                                }
                            };
                            crate::clipboard::set_text(&text);
                        }
                        Key::V if modifiers.ctrl => {
                            // 粘贴：插入剪贴板文本
                            if let Some(pasted) = crate::clipboard::get_text() {
                                self.delete_selection();
                                for ch in pasted.chars() {
                                    self.insert_char(ch);
                                }
                            }
                        }
                        Key::Tab => {}
                        _ => {}
                        } // close match key
                    } // close if self.focused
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
        let padding = self.base.style.padding;
        let font_size = self.base.style.text_style.size;
        let alpha = self.base.effective_opacity();
        let line_h = font_size * 1.5;

        renderer.draw_rounded_rect(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            6.0,
            [
                qingcheng::light::BG_PRIMARY.r,
                qingcheng::light::BG_PRIMARY.g,
                qingcheng::light::BG_PRIMARY.b,
                qingcheng::light::BG_PRIMARY.a * alpha,
            ],
        );

        // 裁剪到编辑区内
        let content = Rect::new(
            rect.x + padding.left,
            rect.y + padding.top,
            rect.w - padding.left - padding.right,
            rect.h - padding.top - padding.bottom,
        );
        renderer.push_clip(content.x, content.y, content.w, content.h);

        // 选中区间字节集合（用于高亮）
        let sel_range: Option<(usize, usize)> = self.selection.map(|a| {
            let lo = a.min(self.cursor);
            let hi = a.max(self.cursor);
            (lo, hi)
        });

        // 逐行绘制
        let mut y = content.y;
        for (li, line) in self.lines.iter().enumerate() {
            let line_y = y - self.scroll_y;
            if line_y + line_h < content.y || line_y > content.y + content.h {
                y += line_h;
                continue; // 视口外跳过
            }

            // 计算本行选区字节范围
            let line_start = Self::prefix_len(&self.lines, li);
            let line_end = line_start + line.len();
            let sel_in_line: Option<(usize, usize)> = match sel_range {
                Some((lo, hi)) => {
                    let s = lo.max(line_start).min(line_end.saturating_sub(1).max(line_start));
                    let e = hi.min(line_end).max(line_start);
                    if s <= e {
                        Some((s - line_start, e - line_start))
                    } else {
                        None
                    }
                }
                None => None,
            };

            // 选区高亮背景
            if let Some((cs, ce)) = sel_in_line {
                let widths = self.char_widths(line, font_size);
                let mut acc = 0.0f32;
                for (idx, w) in widths.iter().enumerate() {
                    if idx >= cs {
                        let x0 = content.x + acc;
                        let x1 = content.x + acc + w;
                        renderer.draw_rect(
                            x0,
                            line_y,
                            (x1 - x0).max(1.0),
                            line_h,
                            [
                                self.selection_bg.r,
                                self.selection_bg.g,
                                self.selection_bg.b,
                                0.6 * alpha,
                            ],
                        );
                        if idx >= ce {
                            break;
                        }
                    }
                    acc += w;
                }
            }

            // 行文字（光标前的部分正常色，光标后淡色——简化：整行同色）
            renderer.draw_text(
                line,
                content.x,
                line_y + (line_h - font_size * 1.2) / 2.0,
                &crate::text::TextStyle {
                    size: font_size,
                    color: [
                        qingcheng::light::TEXT_PRIMARY.r,
                        qingcheng::light::TEXT_PRIMARY.g,
                        qingcheng::light::TEXT_PRIMARY.b,
                        alpha,
                    ],
                    font_style: crate::text::FontStyle::Regular,
                    letter_spacing: 0.0,
                    line_height: 1.5,
                    shadow: None,
                    outline: None,
                    glow: None,
                    gradient: None,
                    underline: false,
                    underline_color: [0.0, 0.0, 0.0, 0.0],
                },
            );

            // 光标竖线
            if self.focused && self.cursor_visible {
                let (cur_line, cur_col) = self.split_offset(self.cursor);
                if cur_line == li {
                    let widths = self.char_widths(line, font_size);
                    let mut acc = 0.0f32;
                    for (idx, w) in widths.iter().enumerate() {
                        if idx == cur_col {
                            renderer.draw_rect(
                                content.x + acc,
                                line_y,
                                2.0,
                                line_h,
                                [0.2, 0.2, 0.2, alpha],
                            );
                            break;
                        }
                        acc += w;
                    }
                }
            }

            y += line_h;
        }

        renderer.pop_clip();
    }
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framework::Component;

    #[test]
    fn test_editor_new() {
        let e = TextEditor::new("ed1", "hello");
        assert_eq!(e.lines.len(), 1);
        assert_eq!(e.lines[0], "hello");
    }

    #[test]
    fn test_editor_multiline() {
        let e = TextEditor::new("ed1", "line1\nline2");
        assert_eq!(e.lines.len(), 2);
        assert_eq!(e.lines[0], "line1");
        assert_eq!(e.lines[1], "line2");
    }

    #[test]
    fn test_editor_insert_char() {
        let mut e = TextEditor::new("ed1", "abc");
        e.cursor = 0; // 光标在开头，插入到前面
        e.insert_char('x');
        assert_eq!(e.text(), "xabc");
    }

    #[test]
    fn test_editor_insert_newline() {
        let mut e = TextEditor::new("ed1", "ab");
        e.cursor = 1;
        e.insert_newline();
        assert_eq!(e.text(), "a\nb");
    }

    #[test]
    fn test_editor_backspace() {
        let mut e = TextEditor::new("ed1", "abc");
        e.cursor = 3;
        e.backspace();
        assert_eq!(e.text(), "ab");
    }

    #[test]
    fn test_editor_delete_forward() {
        let mut e = TextEditor::new("ed1", "abc");
        e.cursor = 1;
        e.delete_forward();
        assert_eq!(e.text(), "ac");
    }

    #[test]
    fn test_editor_arrow_move() {
        let mut e = TextEditor::new("ed1", "ab\ncd");
        e.cursor = 0;
        e.move_cursor(1, 0);
        assert_eq!(e.cursor, 1);
        e.move_cursor(0, 1);
        assert_eq!(e.cursor, 4); // 第二行开头（1 + 1(\n) + 0）
    }

    #[test]
    fn test_editor_home_end() {
        let mut e = TextEditor::new("ed1", "hello");
        e.cursor = 5;
        e.move_end();
        assert_eq!(e.cursor, 5);
        e.move_home();
        assert_eq!(e.cursor, 0);
    }

    #[test]
    fn test_editor_select_all() {
        let mut e = TextEditor::new("ed1", "abc");
        e.select_all();
        assert_eq!(e.selection, Some(0));
        assert_eq!(e.cursor, 3);
    }

    #[test]
    fn test_editor_file_drop() {
        // 拖入文件：路径插入光标处
        let mut e = TextEditor::new("ed1", "hello");
        e.focused = true;
        e.cursor = 0;
        let events = vec![Event::FileDrop { path: "C:\\test\\file.txt".to_string() }];
        e.update(0.0, &events);
        // 路径插入到光标处（开头），原文本跟在后面
        assert!(e.text().starts_with("C:\\test\\file.txt"));
        assert!(e.text().ends_with("hello"));
    }

    #[test]
    fn test_editor_delete_selection() {
        let mut e = TextEditor::new("ed1", "abcdef");
        e.cursor = 5;
        e.selection = Some(1);
        e.delete_selection();
        assert_eq!(e.text(), "af"); // 删除 [1,5) 即 "bcde"
    }

    #[test]
    fn test_editor_delete_selection_multiline() {
        let mut e = TextEditor::new("ed1", "line1\nline2");
        e.cursor = 9; // 第二行 "line2" 的 'e' 前
        e.selection = Some(0);
        e.delete_selection();
        assert_eq!(e.text(), "e2"); // 删 "line1\nlin"
    }
}
