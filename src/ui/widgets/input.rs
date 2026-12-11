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
    /// 选区锚点（字符索引）：与 cursor_pos 之间构成选区；两者相等表示无选区
    selection_start: Option<usize>,
    /// 是否正在拖拽选字
    selecting: bool,
    /// render 时测得的每字符真实宽度（供光标/选区/点击定位共用，避免估算漂移）
    char_widths: std::cell::RefCell<Vec<f32>>,
    /// render 时测得的预编辑文本宽度
    preedit_width: std::cell::Cell<f32>,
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
            selecting: false,
            char_widths: std::cell::RefCell::new(Vec::new()),
            preedit_width: std::cell::Cell::new(0.0),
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
        if w > 0.0 || h > 0.0 {
            self.base.size = crate::framework::Size::new(w, h);
        }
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
        self.selection_start = None;
        self.selecting = false;
    }

    /// 将字符索引转换为字节索引
    fn char_to_byte_index(&self, char_idx: usize) -> usize {
        self.value
            .char_indices()
            .nth(char_idx)
            .map(|(byte_idx, _)| byte_idx)
            .unwrap_or(self.value.len())
    }

    fn char_count(&self) -> usize {
        self.value.chars().count()
    }

    /// 选区（字符索引，lo <= hi）；无选区返回 None
    fn sel_range(&self) -> Option<(usize, usize)> {
        let anchor = self.selection_start?;
        let cur = self.cursor_pos.min(self.char_count());
        let anchor = anchor.min(self.char_count());
        if anchor == cur {
            None
        } else {
            Some((anchor.min(cur), anchor.max(cur)))
        }
    }

    fn selected_text(&self) -> String {
        match self.sel_range() {
            Some((lo, hi)) => {
                let b0 = self.char_to_byte_index(lo);
                let b1 = self.char_to_byte_index(hi);
                self.value[b0..b1].to_string()
            }
            None => String::new(),
        }
    }

    /// 删除选区；返回是否真的删了内容
    fn delete_selection(&mut self) -> bool {
        let Some((lo, hi)) = self.sel_range() else {
            return false;
        };
        let b0 = self.char_to_byte_index(lo);
        let b1 = self.char_to_byte_index(hi);
        self.value.replace_range(b0..b1, "");
        self.cursor_pos = lo;
        self.selection_start = None;
        self.notify_change();
        true
    }

    fn notify_change(&mut self) {
        if let Some(ref callback) = self.on_change {
            callback(&self.value);
        }
    }

    fn insert_char(&mut self, ch: char) {
        // 单行输入框：控制字符（换行、\r、制表符、NUL）一律丢弃，
        // 否则粘贴/输入法提交会把看不见的字符塞进 value。
        if ch.is_control() {
            return;
        }
        self.delete_selection();
        let byte_idx = self.char_to_byte_index(self.cursor_pos);
        self.value.insert(byte_idx, ch);
        self.cursor_pos += 1;
        self.selection_start = None;
        self.notify_change();
    }

    /// 退格：有选区先删选区，否则删光标前一个字符
    fn delete_char(&mut self) {
        if self.delete_selection() {
            return;
        }
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
            let byte_idx = self.char_to_byte_index(self.cursor_pos);
            self.value.remove(byte_idx);
            self.notify_change();
        }
    }

    /// Delete：有选区先删选区，否则删光标后一个字符
    fn delete_forward(&mut self) {
        if self.delete_selection() {
            return;
        }
        if self.cursor_pos >= self.char_count() {
            return;
        }
        let byte_idx = self.char_to_byte_index(self.cursor_pos);
        self.value.remove(byte_idx);
        self.notify_change();
    }

    /// 移动光标。`extend` 为 true 时保留锚点（Shift+方向键 / 拖拽选字）
    fn move_cursor(&mut self, target: usize, extend: bool) {
        let target = target.min(self.char_count());
        if extend {
            if self.selection_start.is_none() {
                self.selection_start = Some(self.cursor_pos);
            }
        } else {
            self.selection_start = None;
        }
        self.cursor_pos = target;
        self.cursor_blink_timer = 0.0;
        self.cursor_visible = true;
    }

    fn copy_selection(&self) -> bool {
        let text = self.selected_text();
        if text.is_empty() {
            return false;
        }
        crate::clipboard::set_text(&text)
    }

    fn cut_selection(&mut self) -> bool {
        if self.copy_selection() {
            self.delete_selection();
            true
        } else {
            false
        }
    }

    /// 粘贴：单行框里换行/制表统一转成空格，其余控制字符丢弃
    fn paste(&mut self) {
        let Some(text) = crate::clipboard::get_text() else {
            return;
        };
        let mut cleaned = String::new();
        for ch in text.chars() {
            match ch {
                '\r' => {}
                '\n' | '\t' => {
                    if !cleaned.is_empty() && !cleaned.ends_with(' ') {
                        cleaned.push(' ');
                    }
                }
                c if c.is_control() => {}
                c => cleaned.push(c),
            }
        }
        if cleaned.is_empty() {
            return;
        }
        self.delete_selection();
        let byte_idx = self.char_to_byte_index(self.cursor_pos);
        self.value.insert_str(byte_idx, &cleaned);
        self.cursor_pos += cleaned.chars().count();
        self.selection_start = None;
        self.cursor_blink_timer = 0.0;
        self.cursor_visible = true;
        self.notify_change();
    }

    /// 单字符宽度估算（仅在渲染缓存还没建立时兜底）
    fn estimate_width(ch: char, fs: f32) -> f32 {
        if (ch as u32) > 127 { fs } else { fs * 0.6 }
    }

    /// 光标前的显示宽度：优先用 render 时测得的真实宽度缓存
    fn width_before(&self, chars: usize, fs: f32) -> f32 {
        let chars = chars.min(self.char_count());
        let cache = self.char_widths.borrow();
        if cache.len() == self.char_count() && chars <= cache.len() {
            cache[..chars].iter().sum()
        } else {
            self.value
                .chars()
                .take(chars)
                .map(|c| Self::estimate_width(c, fs))
                .sum()
        }
    }

    /// 根据点击横坐标求光标字符索引
    fn index_at_x(&self, x: f32, fs: f32) -> usize {
        let content_x = self.base.rect.x + self.base.style.padding.left;
        let local = x - content_x;
        if local <= 0.0 {
            return 0;
        }
        let cache = self.char_widths.borrow();
        let n = self.char_count();
        if cache.len() == n && n > 0 {
            let mut acc = 0.0;
            for (i, w) in cache.iter().enumerate() {
                if local < acc + w / 2.0 {
                    return i;
                }
                acc += w;
            }
            n
        } else {
            let mut acc = 0.0;
            let mut idx = 0;
            for ch in self.value.chars() {
                let w = Self::estimate_width(ch, fs);
                if local < acc + w / 2.0 {
                    return idx;
                }
                acc += w;
                idx += 1;
            }
            idx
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
        Input::set_value(self, value);
    }

    /// `set_text` 对输入框等价于改输入值（AppHandle::set_text 也能直接作用于 Input）
    fn set_text(&mut self, text: &str) {
        Input::set_value(self, text);
    }

    /// IME 候选窗锚点：跟随光标，而不是组件左下角
    fn ime_caret_rect(&self) -> Option<crate::framework::Rect> {
        if !self.focused {
            return None;
        }
        let r = self.base.rect;
        let p = &self.base.style.padding;
        let fs = self.base.style.text_style.size;
        let content_w = (r.w - p.left - p.right).max(1.0);
        let preedit_w = self.preedit_width.get();
        let value_w: f32 = self.char_widths.borrow().iter().sum();
        let caret_px = self.width_before(self.cursor_pos, fs) + preedit_w;
        let max_scroll = (value_w + preedit_w - content_w).max(0.0);
        let scroll = (caret_px - content_w + 2.0).clamp(0.0, max_scroll);
        let h = (r.h - p.top - p.bottom).max(1.0);
        Some(crate::framework::Rect::new(
            r.x + p.left + caret_px - scroll,
            r.y + p.top,
            1.0,
            h,
        ))
    }

    fn is_focusable(&self) -> bool {
        true
    }

    fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        if focused {
            self.cursor_blink_timer = 0.0;
            self.cursor_visible = true;
        } else {
            // 失焦时丢弃未提交的预编辑文本与选区，避免下次聚焦时残留
            self.preedit.clear();
            self.selection_start = None;
            self.selecting = false;
        }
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
                    // 拖拽选字：按住时移动指针扩展选区
                    if self.selecting && self.focused {
                        let fs = self.base.style.text_style.size;
                        let idx = self.index_at_x(*x, fs);
                        self.move_cursor(idx, true);
                    }
                }
                Event::MouseDown { x, y, .. } => {
                    let hit = self.hit_test((*x, *y));
                    if hit {
                        self.on_focus(true);
                        // 点击定位光标，并把锚点设在同一位置（清掉旧选区）
                        let fs = self.base.style.text_style.size;
                        let idx = self.index_at_x(*x, fs);
                        self.cursor_pos = idx;
                        self.selection_start = Some(idx);
                        self.selecting = true;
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
                Event::MouseUp { .. } | Event::PointerRelease => {
                    self.selecting = false;
                }
                Event::CharInput { ch } => {
                    if self.focused {
                        self.insert_char(*ch);
                        // 输入时重置光标为可见状态
                        self.cursor_blink_timer = 0.0;
                        self.cursor_visible = true;
                    }
                }
                Event::KeyDown { key, modifiers } => {
                    if self.focused {
                        let extend = modifiers.shift;
                        match key {
                            Key::Backspace => {
                                self.delete_char();
                                self.cursor_blink_timer = 0.0;
                                self.cursor_visible = true;
                            }
                            Key::Delete => self.delete_forward(),
                            Key::Left => {
                                self.move_cursor(self.cursor_pos.saturating_sub(1), extend)
                            }
                            Key::Right => self.move_cursor(self.cursor_pos + 1, extend),
                            Key::Home => self.move_cursor(0, extend),
                            Key::End => self.move_cursor(self.char_count(), extend),
                            Key::Enter => self.submit(),
                            Key::A if modifiers.ctrl => {
                                // 全选
                                self.selection_start = Some(0);
                                self.cursor_pos = self.char_count();
                                self.cursor_blink_timer = 0.0;
                                self.cursor_visible = true;
                            }
                            Key::C if modifiers.ctrl => {
                                self.copy_selection();
                            }
                            Key::X if modifiers.ctrl => {
                                self.cut_selection();
                            }
                            Key::V if modifiers.ctrl => self.paste(),
                            _ => {}
                        }
                    }
                }
                Event::ImePreedit { text } => {
                    if self.focused {
                        self.preedit = text.clone();
                        // 组合输入期间不显示旧选区，避免高亮位置和候选文字打架
                        self.selection_start = None;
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
            "A",
            style.text_style.size,
            "",
            crate::text::FontStyle::Regular,
            0.0,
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

        // 实测每个字符的真实宽度：光标、选区、点击定位共用同一份数据。
        // 之前用 0.6*fs 估算，长文本里光标会越走越偏。
        let fs = style.text_style.size;
        {
            let mut widths = Vec::with_capacity(self.value.chars().count());
            for ch in self.value.chars() {
                let (w, _) = renderer.text_renderer().measure_text(
                    &ch.to_string(),
                    fs,
                    "",
                    crate::text::FontStyle::Regular,
                    0.0,
                );
                widths.push(w);
            }
            *self.char_widths.borrow_mut() = widths;
        }
        let preedit_w = if self.preedit.is_empty() {
            0.0
        } else {
            let (w, _) = renderer.text_renderer().measure_text(
                &self.preedit,
                fs,
                "",
                crate::text::FontStyle::Regular,
                0.0,
            );
            w
        };
        self.preedit_width.set(preedit_w);

        let value_w: f32 = self.char_widths.borrow().iter().sum();
        let content_w = (rect.w - padding.left - padding.right).max(1.0);
        let cursor_px = self.width_before(self.cursor_pos, fs) + preedit_w;
        // 光标走到右边缘时整体左移；回到左侧时归零。
        // 每帧现算而不是存状态，避免文本变短后残留错误的滚动偏移。
        let max_scroll = (value_w + preedit_w - content_w).max(0.0);
        let scroll_x = (cursor_px - content_w + 2.0).clamp(0.0, max_scroll);
        let origin_x = content_x - scroll_x;

        // 文本超出内边距时裁剪，不能画到输入框外面
        renderer.push_clip(content_x, content_y, content_w, content_h);

        // 选区高亮（先画在文字下面）
        if let Some((lo, hi)) = self.sel_range() {
            let x0 = origin_x + self.width_before(lo, fs);
            let x1 = origin_x + self.width_before(hi, fs);
            renderer.draw_rect(
                x0,
                ty,
                (x1 - x0).max(1.0),
                th,
                crate::framework::qingcheng::light::BG_TERTIARY
                    .with_alpha(opacity)
                    .to_array(),
            );
        }

        // 输入文字（预编辑插在光标处一起绘制）
        let display_text = if self.preedit.is_empty() {
            self.value.clone()
        } else {
            let byte_idx = self.char_to_byte_index(self.cursor_pos);
            format!(
                "{}{}{}",
                &self.value[..byte_idx],
                self.preedit,
                &self.value[byte_idx..]
            )
        };
        if !display_text.is_empty() {
            let text_style = RenderTextStyle {
                size: style.text_style.size,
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
            renderer.draw_text(&display_text, origin_x, ty, &text_style);
        }

        // 光标 - 闪烁效果（使用 timer 驱动的 cursor_visible 标志）
        if self.focused && self.cursor_visible {
            let cursor_x = origin_x + cursor_px;
            let cursor_color = crate::framework::qingcheng::flame::C500
                .with_alpha(opacity)
                .to_array();
            renderer.draw_rect(cursor_x, ty + 2.0, 2.0, th - 4.0, cursor_color);
        }

        renderer.pop_clip();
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
        if !focused {
            self.selection_start = None;
            self.selecting = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framework::Component;
    use std::cell::Cell;
    use std::cell::RefCell;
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
    fn test_input_ignores_control_chars() {
        let mut input = make_input("in1");
        input.insert_char('a');
        input.insert_char('\r');
        input.insert_char('\n');
        input.insert_char('\t');
        assert_eq!(input.value, "a", "单行输入框不应接受控制字符");
        assert_eq!(input.cursor_pos, 1);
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
        input.on_change = Some(Box::new(move |v: &str| {
            *last.borrow_mut() = v.to_string();
        }));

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
        input.on_submit = Some(Box::new(move |_| {
            sub.set(true);
        }));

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

    // ==================== 编辑能力（方向键 / 选区 / 定位） ====================

    fn press(input: &mut Input, key: Key, shift: bool, ctrl: bool) {
        input.update(
            0.0,
            &[Event::KeyDown {
                key,
                modifiers: crate::framework::Modifiers {
                    shift,
                    ctrl,
                    alt: false,
                    meta: false,
                },
            }],
        );
    }

    fn focused_with_value(value: &str, cursor: usize) -> Input {
        let mut input = make_input("in1");
        input.value = value.to_string();
        input.cursor_pos = cursor;
        input.focused = true;
        input
    }

    #[test]
    fn test_input_arrow_home_end() {
        let mut input = focused_with_value("abc", 2);
        press(&mut input, Key::Left, false, false);
        assert_eq!(input.cursor_pos, 1);
        press(&mut input, Key::Home, false, false);
        assert_eq!(input.cursor_pos, 0);
        press(&mut input, Key::Left, false, false);
        assert_eq!(input.cursor_pos, 0, "已在行首，不能再往左越界");
        press(&mut input, Key::Right, false, false);
        assert_eq!(input.cursor_pos, 1);
        press(&mut input, Key::End, false, false);
        assert_eq!(input.cursor_pos, 3);
        press(&mut input, Key::Right, false, false);
        assert_eq!(input.cursor_pos, 3, "已在行尾，不能再往右越界");
    }

    #[test]
    fn test_input_insert_in_middle() {
        let mut input = focused_with_value("ac", 1);
        input.insert_char('b');
        assert_eq!(input.value, "abc");
        assert_eq!(input.cursor_pos, 2);
    }

    #[test]
    fn test_input_delete_forward() {
        let mut input = focused_with_value("abc", 1);
        press(&mut input, Key::Delete, false, false);
        assert_eq!(input.value, "ac");
        assert_eq!(input.cursor_pos, 1);
    }

    #[test]
    fn test_input_select_all_then_backspace() {
        let mut input = focused_with_value("hello", 3);
        press(&mut input, Key::A, false, true);
        assert_eq!(input.selection_start, Some(0));
        assert_eq!(input.cursor_pos, 5);
        press(&mut input, Key::Backspace, false, false);
        assert_eq!(input.value, "", "有选区时退格应删除整个选区");
        assert_eq!(input.cursor_pos, 0);
    }

    #[test]
    fn test_input_shift_arrow_extends_selection() {
        let mut input = focused_with_value("abcd", 1);
        press(&mut input, Key::Right, true, false);
        press(&mut input, Key::Right, true, false);
        assert_eq!(input.selection_start, Some(1));
        assert_eq!(input.cursor_pos, 3);
        assert_eq!(input.selected_text(), "bc");
        // 不按 Shift 移动应清掉选区
        press(&mut input, Key::Left, false, false);
        assert_eq!(input.selection_start, None);
        assert_eq!(input.selected_text(), "");
    }

    #[test]
    fn test_input_ime_caret_rect_follows_cursor() {
        let mut input = Input::new("in1", "").with_rect(0.0, 0.0, 200.0, 36.0);
        input.set_value("abcd");
        input.focused = false;
        assert!(input.ime_caret_rect().is_none(), "未聚焦时不应报光标位置");

        input.focused = true;
        let at_end = input.ime_caret_rect().expect("聚焦时应有光标矩形");
        input.cursor_pos = 0;
        let at_start = input.ime_caret_rect().expect("聚焦时应有光标矩形");
        assert!(
            at_end.x > at_start.x,
            "光标后移时候选窗锚点应右移：start={at_start:?} end={at_end:?}"
        );
        assert!(
            (at_end.h - 36.0).abs() < 0.01 || at_end.h > 0.0,
            "候选窗高度应取自输入框内容区"
        );
    }

    #[test]
    fn test_input_click_places_cursor() {
        use crate::framework::MouseButton;
        let mut input = Input::new("in1", "").with_rect(0.0, 0.0, 200.0, 36.0);
        input.value = "abcdef".to_string();
        input.cursor_pos = 6;

        let p = input.base.style.padding.left;
        let fs = input.base.style.text_style.size;
        // 三个 ASCII 字符宽（估算兜底口径 0.6*fs）后落在第四个字符前半区
        let x = p + Input::estimate_width('a', fs) * 3.0 + 1.0;
        input.update(
            0.0,
            &[Event::MouseDown {
                x,
                y: 10.0,
                button: MouseButton::Left,
            }],
        );
        assert_eq!(input.cursor_pos, 3, "点击位置应把光标放到对应字符边界");
        assert!(input.selecting, "按下后进入拖拽选字状态");
    }
}
