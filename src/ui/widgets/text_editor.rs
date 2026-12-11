use crate::framework::{ComponentBase, Event, Key, Padding, Rect, Rgba, Style};
use crate::impl_component_base;
use crate::renderer::Renderer;

/// 编辑快照：撤销/重做以「整篇文本 + 光标 + 选区」为单位，简单且不会出现中间态
#[derive(Clone)]
struct EditorSnapshot {
    lines: Vec<String>,
    cursor: usize,
    selection: Option<usize>,
}

/// 编辑类型：连续同类编辑（打字/退格）合并成一个撤销单元
#[derive(Clone, Copy, PartialEq, Eq)]
enum EditKind {
    Insert,
    Delete,
    /// 结构性改动（换行、粘贴、IME 提交、批量删除）：总是独立成一个单元
    Discrete,
}

/// 撤销栈上限
const UNDO_LIMIT: usize = 100;
/// 同类编辑合并窗口（秒）
const MERGE_WINDOW_SECS: f32 = 0.8;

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
    /// 文本变化回调（自动保存等场景）
    on_change: Option<Box<dyn Fn(String) + 'static>>,
    /// 撤销栈（每次可撤销编辑前压入快照）
    undo_stack: Vec<EditorSnapshot>,
    /// 重做栈（撤销时把当前状态压进来）
    redo_stack: Vec<EditorSnapshot>,
    /// 上一次入栈的编辑类型与时间（连续输入合并成一个撤销单元）
    last_edit: Option<(std::time::Instant, EditKind)>,
    /// IME 预编辑文本（尚未提交，不写入正文）
    preedit: String,
    /// 内部批量编辑时抑制嵌套快照
    suppress_undo: bool,
}

impl TextEditor {
    /// 统一换行：Windows 剪贴板/网络文本常见 `\r\n`，也有孤立的 `\r`。
    /// 不归一化的话 `\r` 会被当成普通字符插进行内，界面看不见，
    /// 但字符口径的光标、选区、`text()` 全部跟着错位。
    fn normalize_newlines(s: &str) -> String {
        if !s.contains('\r') {
            return s.to_string();
        }
        s.replace("\r\n", "\n").replace('\r', "\n")
    }

    pub fn new(id: &str, text: &str) -> Self {
        use crate::framework::qingcheng;
        let mut base = ComponentBase::new(id).with_size(400.0, 200.0);
        base.style = Style::default()
            .background(qingcheng::light::BG_PRIMARY)
            .padding(Padding::all(8.0));

        let text = Self::normalize_newlines(text);
        let lines: Vec<String> = if text.is_empty() {
            vec![String::new()]
        } else {
            text.split('\n').map(|s| s.to_string()).collect()
        };

        // 光标初始在全文末尾（字符口径，不能用字节长度）
        let mut init_cursor = 0usize;
        for l in &lines {
            init_cursor += l.chars().count() + 1;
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
            on_change: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_edit: None,
            preedit: String::new(),
            suppress_undo: false,
            base,
            lines,
        }
    }

    /// 链式设置尺寸（0 为 auto）
    pub fn with_size(mut self, w: f32, h: f32) -> Self {
        self.base.size = crate::framework::Size::new(w, h);
        self
    }

    #[allow(dead_code)]
    pub fn with_rect(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.base.rect = crate::framework::Rect::new(x, y, w, h);
        self.base.relative_rect = crate::framework::Rect::new(x, y, w, h);
        if w > 0.0 || h > 0.0 {
            self.base.size = crate::framework::Size::new(w, h);
        }
        self
    }

    /// 文本变化回调（每次内容变化时触发，传入全文）
    pub fn on_change<F: Fn(String) + 'static>(mut self, f: F) -> Self {
        self.on_change = Some(Box::new(f));
        self
    }

    /// 通知文本变化
    fn notify_change(&mut self) {
        if let Some(cb) = &self.on_change {
            let text = self.text();
            cb(text);
        }
    }

    // ==================== 撤销 / 重做 ====================

    fn snapshot(&self) -> EditorSnapshot {
        EditorSnapshot {
            lines: self.lines.clone(),
            cursor: self.cursor,
            selection: self.selection,
        }
    }

    fn restore(&mut self, snap: EditorSnapshot) {
        self.lines = snap.lines;
        self.cursor = snap.cursor;
        self.selection = snap.selection;
        self.preedit.clear();
        self.clamp_cursor();
        self.invalidate_cache();
        self.ensure_caret_visible();
        self.notify_change();
    }

    /// 压入撤销快照。连续同类编辑（打字/退格）在短时间窗口内合并为一个撤销单元。
    fn push_undo(&mut self, kind: EditKind) {
        if self.suppress_undo {
            return;
        }
        let now = std::time::Instant::now();
        let mergeable = match self.last_edit {
            Some((t, k)) => {
                k == kind
                    && kind != EditKind::Discrete
                    && now.duration_since(t).as_secs_f32() <= MERGE_WINDOW_SECS
            }
            None => false,
        };
        if !mergeable {
            self.undo_stack.push(self.snapshot());
            if self.undo_stack.len() > UNDO_LIMIT {
                self.undo_stack.remove(0);
            }
            self.redo_stack.clear();
        }
        self.last_edit = Some((now, kind));
    }

    /// 撤销；返回是否真的发生了撤销
    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        self.redo_stack.push(self.snapshot());
        self.last_edit = None;
        self.restore(prev);
        true
    }

    /// 重做；返回是否真的发生了重做
    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        self.undo_stack.push(self.snapshot());
        self.last_edit = None;
        self.restore(next);
        true
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// 当前 IME 预编辑文本（未提交）
    pub fn preedit(&self) -> &str {
        &self.preedit
    }

    /// 在单个撤销单元内执行批量编辑（粘贴/IME 提交/删选区+插入）
    fn edit_as_one<F: FnOnce(&mut Self)>(&mut self, kind: EditKind, f: F) {
        self.push_undo(kind);
        let prev = self.suppress_undo;
        self.suppress_undo = true;
        f(self);
        self.suppress_undo = prev;
    }

    /// 全文（\n 连接）
    pub fn text(&self) -> String {
        self.lines.join("\n")
    }

    /// 设置全文（程序侧覆盖，不属于用户编辑：清空撤销历史）
    pub fn set_text(&mut self, text: &str) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.last_edit = None;
        self.preedit.clear();
        let text = Self::normalize_newlines(text);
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
            .map(|c| {
                if (c as u32) > 127 {
                    font_size
                } else {
                    font_size * 0.6
                }
            })
            .collect()
    }

    // ==================== 编辑操作 ====================

    /// 在光标处插入字符
    fn insert_char(&mut self, ch: char) {
        // 换行统一走 insert_newline；其余控制字符（\r、\t、NUL 等）直接丢弃，
        // 避免看不见的字符进入行内容。换行符本身由调用方先做 \r\n 归一化。
        if ch == '\n' {
            self.insert_newline();
            return;
        }
        if ch.is_control() {
            return;
        }
        self.push_undo(EditKind::Insert);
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
        self.notify_change();
    }

    /// 插入换行：光标处一分为二
    fn insert_newline(&mut self) {
        self.push_undo(EditKind::Discrete);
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
        // 光标落在新行行首。注意换行符本身占 1 个字符偏移，
        // prefix_len(line)+col 指向的是换行符之前（旧行行尾），会导致
        // 回车后继续打字插到旧行末尾。
        self.cursor = Self::prefix_len(&self.lines, line + 1);
        self.clamp_cursor();
        self.selection = None;
        self.invalidate_cache();
        self.notify_change();
    }

    /// 删除光标前一个字符（退格）
    fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.push_undo(EditKind::Delete);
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
        self.notify_change();
    }

    /// 删除光标后一个字符（Delete 键）
    fn delete_forward(&mut self) {
        let total = self.total_len();
        if self.cursor >= total {
            return;
        }
        self.push_undo(EditKind::Delete);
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
        self.notify_change();
    }

    /// 行前缀字符累计（行首的全局字符偏移）
    fn prefix_len(lines: &[String], up_to_line: usize) -> usize {
        lines[..up_to_line]
            .iter()
            .map(|l| l.chars().count() + 1)
            .sum::<usize>()
    }

    /// 行高（与 render 保持一致）
    fn line_height(&self) -> f32 {
        self.base.style.text_style.size * 1.5
    }

    /// 可视区域高度
    fn view_height(&self) -> f32 {
        let p = self.base.style.padding;
        (self.base.rect.h - p.top - p.bottom).max(0.0)
    }

    /// 最大滚动偏移
    fn max_scroll(&self) -> f32 {
        let content_h = self.lines.len() as f32 * self.line_height();
        (content_h - self.view_height()).max(0.0)
    }

    /// 光标移出视口时自动滚动跟随
    fn ensure_caret_visible(&mut self) {
        let line_h = self.line_height();
        let view_h = self.view_height();
        if view_h <= 0.0 || line_h <= 0.0 {
            return;
        }
        let (line, _) = self.split_offset(self.cursor);
        let top = line as f32 * line_h;
        let bottom = top + line_h;
        if top < self.scroll_y {
            self.scroll_y = top;
        } else if bottom > self.scroll_y + view_h {
            self.scroll_y = bottom - view_h;
        }
        self.scroll_y = self.scroll_y.clamp(0.0, self.max_scroll());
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
        let line_len = self.lines[line].chars().count();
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
        self.push_undo(EditKind::Discrete);
        let (lo_line, lo_col) = self.split_offset(lo);
        let (hi_line, hi_col) = self.split_offset(hi);
        if lo_line == hi_line {
            let l = &mut self.lines[lo_line];
            let chars: Vec<char> = l.chars().collect();
            let new: String = chars[..lo_col]
                .iter()
                .chain(chars[hi_col.min(chars.len())..].iter())
                .collect();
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
        self.notify_change();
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

    fn is_focusable(&self) -> bool {
        true
    }

    /// IME 候选窗锚点：当前行的光标位置（随行号、横向列、纵向滚动移动）
    fn ime_caret_rect(&self) -> Option<crate::framework::Rect> {
        if !self.focused {
            return None;
        }
        let r = self.base.rect;
        let p = &self.base.style.padding;
        let fs = self.base.style.text_style.size;
        let line_h = fs * 1.5;
        let (line, col) = self.split_offset(self.cursor);
        let line_text = self.lines.get(line).map(|s| s.as_str()).unwrap_or("");
        let widths = self.char_widths(line_text, fs);
        let x = r.x + p.left + widths.iter().take(col.min(widths.len())).sum::<f32>();
        let y = r.y + p.top + line as f32 * line_h - self.scroll_y;
        Some(crate::framework::Rect::new(x, y, 1.0, line_h))
    }

    fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        if focused {
            self.cursor_blink_timer = 0.0;
            self.cursor_visible = true;
        } else {
            self.selecting = false;
            self.cursor_visible = false;
            // 失焦时丢弃未提交的预编辑文本
            self.preedit.clear();
        }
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
                Event::PointerRelease => {
                    // 拖选拖出窗口后收不到 MouseUp，兜底结束拖选
                    self.selecting = false;
                }
                Event::CharInput { ch } => {
                    if self.focused {
                        let ch = *ch;
                        self.edit_as_one(EditKind::Insert, |ed| {
                            ed.delete_selection();
                            ed.insert_char(ch);
                        });
                        self.cursor_blink_timer = 0.0;
                        self.cursor_visible = true;
                    }
                }
                Event::ImePreedit { text } => {
                    // 预编辑只做展示（带下划线），不写入正文
                    if self.focused {
                        self.preedit = text.clone();
                        self.cursor_blink_timer = 0.0;
                        self.cursor_visible = true;
                    }
                }
                Event::FileDrop { path } => {
                    // 文件拖入：把路径插入光标处（文件路径引用场景）
                    if self.focused {
                        let path = Self::normalize_newlines(&path.clone());
                        self.edit_as_one(EditKind::Discrete, |ed| {
                            ed.delete_selection();
                            for ch in path.chars() {
                                ed.insert_char(ch);
                            }
                        });
                    }
                }
                Event::ImeCommit { text } => {
                    if self.focused {
                        let text = Self::normalize_newlines(&text.clone());
                        self.edit_as_one(EditKind::Discrete, |ed| {
                            ed.delete_selection();
                            for ch in text.chars() {
                                ed.insert_char(ch);
                            }
                        });
                        // 提交后清空预编辑（winit 有时不发空 Preedit）
                        self.preedit.clear();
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
                                self.edit_as_one(EditKind::Discrete, |ed| {
                                    ed.delete_selection();
                                });
                            } else {
                                self.backspace();
                            }
                        }
                        Key::Delete => {
                            if self.selection.is_some() {
                                self.edit_as_one(EditKind::Discrete, |ed| {
                                    ed.delete_selection();
                                });
                            } else {
                                self.delete_forward();
                            }
                        }
                        Key::Enter => {
                            self.edit_as_one(EditKind::Discrete, |ed| {
                                if ed.selection.is_some() {
                                    ed.delete_selection();
                                }
                                ed.insert_newline();
                            });
                        }
                        Key::Escape => {
                            // 取消输入法预编辑
                            self.preedit.clear();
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
                            // 粘贴：插入剪贴板文本（整体算一个撤销单元）
                            if let Some(pasted) = crate::clipboard::get_text() {
                                let pasted = Self::normalize_newlines(&pasted);
                                self.edit_as_one(EditKind::Discrete, |ed| {
                                    ed.delete_selection();
                                    for ch in pasted.chars() {
                                        ed.insert_char(ch);
                                    }
                                });
                            }
                        }
                        Key::Z if modifiers.ctrl => {
                            if modifiers.shift {
                                self.redo();
                            } else {
                                self.undo();
                            }
                        }
                        Key::Y if modifiers.ctrl => {
                            self.redo();
                        }
                        Key::Tab => {}
                        _ => {}
                        } // close match key
                    } // close if self.focused
                }
                Event::MouseScroll { dx: _, dy, x, y } => {
                    if self.hit_test((*x, *y)) {
                        // 滚轮向上 dy>0 → 查看上方内容，scroll_y 减小
                        self.scroll_y -= *dy * 30.0;
                    }
                }
                _ => {}
            }
        }

        // 滚动范围与“光标保持在视口内”
        self.scroll_y = self.scroll_y.clamp(0.0, self.max_scroll());
        if self.focused {
            self.ensure_caret_visible();
        }

        actions
    }

    fn render(&self, renderer: &mut Renderer) {
        if !self.base.visible {
            return;
        }

        let rect = self.base.effective_rect();
        let padding = self.base.style.padding;
        let font_size = self.base.style.text_style.size;
        let alpha = self.base.effective_opacity();
        let line_h = font_size * 1.5;
        let bg = self.base.style.background;

        renderer.draw_rounded_rect(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            6.0,
            [bg.r, bg.g, bg.b, bg.a * alpha],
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

            // 计算本行选区范围（字符口径，与 cursor 一致）
            let line_start = Self::prefix_len(&self.lines, li);
            let line_end = line_start + line.chars().count();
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
                        self.base.style.foreground.r,
                        self.base.style.foreground.g,
                        self.base.style.foreground.b,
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

            // IME 预编辑 + 光标竖线（行尾 cur_col == 字符数时也必须画出来）
            let (cur_line, cur_col) = self.split_offset(self.cursor);
            if cur_line == li {
                let widths = self.char_widths(line, font_size);
                let mut caret_x: f32 = widths.iter().take(cur_col.min(widths.len())).sum();

                // 预编辑：淡底色 + 下划线，表示"正在输入、尚未提交"
                if !self.preedit.is_empty() {
                    let pre_w: f32 = self
                        .char_widths(&self.preedit, font_size)
                        .iter()
                        .sum::<f32>()
                        .max(font_size * 0.5);
                    let fg = self.base.style.foreground;
                    renderer.draw_rect(
                        content.x + caret_x,
                        line_y,
                        pre_w,
                        line_h,
                        [fg.r, fg.g, fg.b, 0.12 * alpha],
                    );
                    renderer.draw_text(
                        &self.preedit,
                        content.x + caret_x,
                        line_y + (line_h - font_size * 1.2) / 2.0,
                        &crate::text::TextStyle {
                            size: font_size,
                            color: [fg.r, fg.g, fg.b, alpha],
                            font_style: crate::text::FontStyle::Regular,
                            letter_spacing: 0.0,
                            line_height: 1.5,
                            shadow: None,
                            outline: None,
                            glow: None,
                            gradient: None,
                            underline: true,
                            underline_color: [fg.r, fg.g, fg.b, alpha],
                        },
                    );
                    // 组合中的光标停在预编辑文本末尾
                    caret_x += pre_w;
                }

                if self.focused && self.cursor_visible {
                    renderer.draw_rect(
                        content.x + caret_x,
                        line_y,
                        2.0,
                        line_h,
                        [0.2, 0.2, 0.2, alpha],
                    );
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
    fn test_editor_type_after_newline_stays_on_new_line() {
        let mut e = TextEditor::new("ed1", "ab");
        e.cursor = 1;
        e.insert_newline();
        assert_eq!(e.cursor, 2, "回车后光标应在换行符之后（新行行首）");
        e.insert_char('X');
        assert_eq!(e.text(), "a\nXb", "回车后输入应落在新行，不能回到旧行末尾");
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
        let events = vec![Event::FileDrop {
            path: "C:\\test\\file.txt".to_string(),
        }];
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

    // ==================== 撤销 / 重做 ====================

    #[test]
    fn test_undo_merges_consecutive_typing() {
        let mut e = TextEditor::new("ed1", "");
        e.focused = true;
        e.cursor = 0;
        for ch in ['a', 'b', 'c'] {
            e.update(0.0, &[Event::CharInput { ch }]);
        }
        assert_eq!(e.text(), "abc");
        assert!(e.undo(), "应能撤销");
        assert_eq!(e.text(), "", "连续输入合并为一个撤销单元");
        assert!(!e.undo(), "撤销栈已空");
    }

    #[test]
    fn test_redo_restores_undone_edit() {
        let mut e = TextEditor::new("ed1", "ab");
        e.focused = true;
        e.cursor = 2;
        e.update(0.0, &[Event::CharInput { ch: 'c' }]);
        assert_eq!(e.text(), "abc");

        assert!(e.undo());
        assert_eq!(e.text(), "ab");
        assert!(e.can_redo());

        assert!(e.redo());
        assert_eq!(e.text(), "abc");
        assert!(!e.can_redo());
    }

    #[test]
    fn test_new_edit_clears_redo() {
        let mut e = TextEditor::new("ed1", "");
        e.focused = true;
        e.update(0.0, &[Event::CharInput { ch: 'a' }]);
        e.undo();
        assert!(e.can_redo());

        e.update(0.0, &[Event::CharInput { ch: 'z' }]);
        assert!(!e.can_redo(), "新的编辑必须清空重做栈");
        assert_eq!(e.text(), "z");
    }

    #[test]
    fn test_undo_selection_replace_is_one_unit() {
        let mut e = TextEditor::new("ed1", "abcdef");
        e.focused = true;
        e.cursor = 5;
        e.selection = Some(1); // 选中 "bcde"

        e.update(0.0, &[Event::CharInput { ch: 'x' }]);
        assert_eq!(e.text(), "axf");

        assert!(e.undo());
        assert_eq!(e.text(), "abcdef", "删选区+输入必须一次撤销回去");
        assert_eq!(e.selection, Some(1), "选区也应恢复");
    }

    #[test]
    fn test_undo_newline_is_discrete() {
        let mut e = TextEditor::new("ed1", "ab");
        e.focused = true;
        e.cursor = 2;
        e.update(
            0.0,
            &[Event::KeyDown {
                key: Key::Enter,
                modifiers: crate::framework::Modifiers::default(),
            }],
        );
        assert_eq!(e.text(), "ab\n");
        assert!(e.undo());
        assert_eq!(e.text(), "ab");
    }

    #[test]
    fn test_undo_ctrl_z_and_ctrl_y() {
        let mut e = TextEditor::new("ed1", "");
        e.focused = true;
        e.update(0.0, &[Event::CharInput { ch: 'a' }]);
        let ctrl = crate::framework::Modifiers {
            ctrl: true,
            ..Default::default()
        };
        e.update(
            0.0,
            &[Event::KeyDown {
                key: Key::Z,
                modifiers: ctrl,
            }],
        );
        assert_eq!(e.text(), "");

        e.update(
            0.0,
            &[Event::KeyDown {
                key: Key::Y,
                modifiers: ctrl,
            }],
        );
        assert_eq!(e.text(), "a");
    }

    #[test]
    fn test_undo_stack_is_capped() {
        let mut e = TextEditor::new("ed1", "");
        e.focused = true;
        for i in 0..(UNDO_LIMIT + 20) {
            e.update(
                0.0,
                &[Event::KeyDown {
                    key: Key::Enter,
                    modifiers: crate::framework::Modifiers::default(),
                }],
            );
            let _ = i;
        }
        assert!(e.undo_stack.len() <= UNDO_LIMIT);
    }

    // ==================== IME 预编辑 ====================

    #[test]
    fn test_preedit_not_inserted_until_commit() {
        let mut e = TextEditor::new("ed1", "a");
        e.focused = true;
        e.update(
            0.0,
            &[Event::ImePreedit {
                text: "zhong".to_string(),
            }],
        );
        assert_eq!(e.text(), "a", "预编辑不能写入正文");
        assert_eq!(e.preedit(), "zhong");
        assert_eq!(e.cursor, 1, "预编辑期间光标不动");

        e.update(
            0.0,
            &[Event::ImeCommit {
                text: "中".to_string(),
            }],
        );
        assert_eq!(e.text(), "a中");
        assert_eq!(e.preedit(), "", "提交后清空预编辑");
    }

    #[test]
    fn test_preedit_cleared_on_blur() {
        let mut e = TextEditor::new("ed1", "");
        e.focused = true;
        e.update(
            0.0,
            &[Event::ImePreedit {
                text: "nihao".to_string(),
            }],
        );
        assert_eq!(e.preedit(), "nihao");
        e.set_focused(false);
        assert_eq!(e.preedit(), "");
    }

    #[test]
    fn test_ime_commit_undoable_as_one_unit() {
        let mut e = TextEditor::new("ed1", "");
        e.focused = true;
        e.update(
            0.0,
            &[Event::ImeCommit {
                text: "中文".to_string(),
            }],
        );
        assert_eq!(e.text(), "中文");
        assert!(e.undo());
        assert_eq!(e.text(), "", "整段 IME 提交应一次撤销");
    }

    // ==================== 换行归一化 / 控制字符 ====================

    #[test]
    fn test_crlf_normalized_in_new_and_set_text() {
        let e = TextEditor::new("ed1", "a\r\nb\rc");
        assert_eq!(
            e.lines,
            vec!["a", "b", "c"],
            "\\r\\n 与孤立 \\r 都应归一化成换行"
        );
        assert_eq!(e.text(), "a\nb\nc");

        let mut e = TextEditor::new("ed1", "");
        e.set_text("x\r\ny");
        assert_eq!(e.text(), "x\ny");
        assert_eq!(e.lines.len(), 2);
    }

    #[test]
    fn test_control_chars_ignored_when_inserting() {
        let mut e = TextEditor::new("ed1", "ab");
        e.cursor = 1;
        e.insert_char('\r');
        e.insert_char('\t');
        e.insert_char('\u{0}');
        assert_eq!(e.text(), "ab", "控制字符不能进入行内容");
        assert_eq!(e.cursor, 1, "被丢弃的字符不应移动光标");

        // 换行仍正常
        e.insert_char('\n');
        assert_eq!(e.text(), "a\nb");
    }

    #[test]
    fn test_ime_commit_crlf_splits_lines() {
        let mut e = TextEditor::new("ed1", "");
        e.focused = true;
        e.update(
            0.0,
            &[Event::ImeCommit {
                text: "一\r\n二".to_string(),
            }],
        );
        assert_eq!(e.text(), "一\n二");
        assert_eq!(e.lines.len(), 2);
    }

    #[test]
    fn test_ime_caret_rect_tracks_line_and_column() {
        let mut e = TextEditor::new("ed1", "ab\ncd");
        e.base.rect = crate::framework::Rect::new(0.0, 0.0, 300.0, 200.0);
        e.focused = false;
        assert!(e.ime_caret_rect().is_none(), "未聚焦时不应报光标位置");

        e.focused = true;
        e.cursor = 0; // 第 1 行行首
        let first = e.ime_caret_rect().expect("聚焦时应有光标矩形");
        e.cursor = 3; // 第 2 行行首（"ab\n" 之后）
        let second = e.ime_caret_rect().expect("聚焦时应有光标矩形");
        assert!(
            second.y > first.y,
            "换行后候选窗应下移：{first:?} -> {second:?}"
        );
        e.cursor = 5; // 第 2 行行尾
        let second_end = e.ime_caret_rect().expect("聚焦时应有光标矩形");
        assert!(
            second_end.x > second.x,
            "行内光标后移时锚点应右移：{second:?} -> {second_end:?}"
        );
    }
}
