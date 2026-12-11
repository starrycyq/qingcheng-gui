use crate::framework::{
    Action, Component, ComponentBase, Direction, Event, Layout, LayoutEngine, MouseButton, Padding,
    Rect, Rgba, Size, Style,
};
use crate::renderer::Renderer;

pub struct Container {
    pub base: ComponentBase,
    children: Vec<Box<dyn Component>>,
    /// 标志：正在进行布局计算，避免递归调用apply_layout
    layouting: bool,
    /// 是否可点击（导航项、卡片等）
    clickable: bool,
    on_click: Option<Box<dyn Fn() + 'static>>,
    hovered: bool,
    pressed: bool,
}

impl Container {
    pub fn new(id: &str) -> Self {
        use crate::framework::qingcheng;
        let mut base = ComponentBase::new(id).with_size(0.0, 0.0);
        // Container 是布局原语：默认透明背景（继承父容器）、亮色主题文字、无圆角/阴影/边框/padding。
        // 视觉样式（卡片层）由 qingcheng_card() 等预设显式赋予，符合 AGENTS.md 三层分层模型。
        base.style = Style::default()
            .background(Rgba::TRANSPARENT)
            .foreground(qingcheng::light::TEXT_PRIMARY)
            .corner_radius(0.0)
            .padding(Padding::all(0.0));
        base.layout = Layout::flex_col();

        Self {
            base,
            children: Vec::new(),
            layouting: false,
            clickable: false,
            on_click: None,
            hovered: false,
            pressed: false,
        }
    }

    pub fn with_rect(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.base.rect = Rect::new(x, y, w, h);
        self.base.relative_rect = Rect::new(x, y, w, h);
        // flex 父容器按 size_hint 布局，必须同步 size，否则 with_rect 的宽高会被忽略
        if w > 0.0 || h > 0.0 {
            self.base.size = Size::new(w, h);
        }
        self
    }

    #[allow(dead_code)]
    pub fn with_style(mut self, style: Style) -> Self {
        self.base.style = style;
        self
    }

    pub fn with_layout(mut self, layout: Layout) -> Self {
        self.base.layout = layout;
        self
    }

    /// 将容器标记为可点击，点击时会发出 `Action::Clicked`
    pub fn clickable(mut self) -> Self {
        self.clickable = true;
        self
    }

    /// 设置点击回调（同时开启可点击）
    #[allow(dead_code)]
    pub fn on_click<F: Fn() + 'static>(mut self, f: F) -> Self {
        self.clickable = true;
        self.on_click = Some(Box::new(f));
        self
    }

    #[allow(dead_code)]
    pub fn child(&self, id: &str) -> Option<&dyn Component> {
        self.children
            .iter()
            .find(|c| c.id() == id)
            .map(|c| c.as_ref())
    }

    pub fn apply_layout(&mut self) {
        if self.layouting {
            return; // 防止递归调用
        }
        self.layouting = true;

        if self.children.is_empty() {
            self.layouting = false;
            return;
        }

        let rect = self.base.rect;
        let padding = self.base.style.padding;
        let content_rect = Rect::new(
            padding.left,
            padding.top,
            (rect.w - padding.left - padding.right).max(0.0),
            (rect.h - padding.top - padding.bottom).max(0.0),
        );

        match &self.base.layout {
            Layout::Flex {
                direction,
                align,
                justify,
                gap,
                wrap,
            } => {
                // 跳过不可见子组件：隐藏页面不占布局空间，切换不抖
                let visible: Vec<usize> = self
                    .children
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.is_visible())
                    .map(|(i, _)| i)
                    .collect();

                let mut sizes: Vec<(f32, f32)> = visible
                    .iter()
                    .map(|&i| {
                        let hint = self.children[i].size_hint();
                        (hint.width.max(0.0), hint.height.max(0.0))
                    })
                    .collect();

                // 使用共享的 Flex 尺寸分配逻辑
                let available_main = if *direction == Direction::Horizontal {
                    content_rect.w
                } else {
                    content_rect.h
                };
                crate::framework::LayoutEngine::distribute_flex_sizes(
                    *direction,
                    &mut sizes,
                    available_main,
                    *gap,
                );

                let positions = LayoutEngine::compute_flex_layout_wrap(
                    *direction,
                    *align,
                    *justify,
                    *gap,
                    *wrap,
                    content_rect,
                    &sizes,
                );

                for (vi, &child_idx) in visible.iter().enumerate() {
                    if let Some(rel_pos) = positions.get(vi) {
                        let abs_rect = Rect::new(
                            rect.x + content_rect.x + rel_pos.x,
                            rect.y + content_rect.y + rel_pos.y,
                            rel_pos.w,
                            rel_pos.h,
                        );
                        self.children[child_idx].set_rect(abs_rect);
                        self.children[child_idx].set_relative_rect(Rect::new(
                            content_rect.x + rel_pos.x,
                            content_rect.y + rel_pos.y,
                            rel_pos.w,
                            rel_pos.h,
                        ));
                    }
                }
            }
            Layout::Absolute { .. } => {
                for child in self.children.iter_mut() {
                    let rel = child.relative_rect();
                    let abs = Rect::new(rect.x + rel.x, rect.y + rel.y, rel.w, rel.h);
                    child.set_rect(abs);
                }
            }
            Layout::Stack { align } => {
                // 跳过不可见子组件（页面切换：只有可见页参与布局）
                let visible: Vec<usize> = self
                    .children
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.is_visible())
                    .map(|(i, _)| i)
                    .collect();

                let sizes: Vec<(f32, f32)> = visible
                    .iter()
                    .map(|&i| {
                        let hint = self.children[i].size_hint();
                        (hint.width.max(0.0), hint.height.max(0.0))
                    })
                    .collect();
                let positions = LayoutEngine::compute_stack_layout(*align, content_rect, &sizes);

                for (vi, &child_idx) in visible.iter().enumerate() {
                    if let Some(rel_pos) = positions.get(vi) {
                        let abs_rect = Rect::new(
                            rect.x + content_rect.x + rel_pos.x,
                            rect.y + content_rect.y + rel_pos.y,
                            rel_pos.w,
                            rel_pos.h,
                        );
                        self.children[child_idx].set_rect(abs_rect);
                        self.children[child_idx].set_relative_rect(Rect::new(
                            content_rect.x + rel_pos.x,
                            content_rect.y + rel_pos.y,
                            rel_pos.w,
                            rel_pos.h,
                        ));
                    }
                }
            }
            Layout::Grid {
                columns,
                rows,
                gap_x,
                gap_y,
            } => {
                // 跳过不可见子组件
                let visible: Vec<usize> = self
                    .children
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| c.is_visible())
                    .map(|(i, _)| i)
                    .collect();

                let sizes: Vec<(f32, f32)> = visible
                    .iter()
                    .map(|&i| {
                        let hint = self.children[i].size_hint();
                        (hint.width.max(0.0), hint.height.max(0.0))
                    })
                    .collect();
                let positions = LayoutEngine::compute_grid_layout(
                    *columns,
                    *rows,
                    *gap_x,
                    *gap_y,
                    content_rect,
                    &sizes,
                );

                for (vi, &child_idx) in visible.iter().enumerate() {
                    if let Some(rel_pos) = positions.get(vi) {
                        let abs_rect = Rect::new(
                            rect.x + content_rect.x + rel_pos.x,
                            rect.y + content_rect.y + rel_pos.y,
                            rel_pos.w,
                            rel_pos.h,
                        );
                        self.children[child_idx].set_rect(abs_rect);
                        self.children[child_idx].set_relative_rect(Rect::new(
                            content_rect.x + rel_pos.x,
                            content_rect.y + rel_pos.y,
                            rel_pos.w,
                            rel_pos.h,
                        ));
                    }
                }
            }
        }
        self.layouting = false;
    }
}

impl Component for Container {
    fn id(&self) -> &str {
        &self.base.id
    }

    fn rect(&self) -> Rect {
        self.base.rect
    }

    fn set_rect(&mut self, rect: Rect) {
        self.base.rect = rect;
        self.base.viewport_height = rect.h;
        self.apply_layout();
        // 传播视口高度到所有子组件
        for child in self.children.iter_mut() {
            child.set_viewport_height(rect.h);
        }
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
        for child in self.children.iter_mut() {
            child.update_absolute_rect(self.base.rect.x, self.base.rect.y);
        }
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
        self.apply_layout();
    }

    fn is_visible(&self) -> bool {
        self.base.visible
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

    /// hit_test 也检查子组件：子组件（如 Select 下拉框）可能超出容器 rect，
    /// 容器高度为 0 时（size_hint 不算子组件）子组件在 rect 外，
    /// 不检查子组件会导致点击命不中。
    fn hit_test(&self, pos: (f32, f32)) -> bool {
        if self.base.rect.contains(pos.0, pos.1) {
            return true;
        }
        if let Some(children) = self.children() {
            for child in children {
                if child.hit_test(pos) {
                    return true;
                }
            }
        }
        false
    }

    fn size_hint(&self) -> Size {
        // 如果两个维度都有明确值，直接返回
        if self.base.size.width > 0.0 && self.base.size.height > 0.0 {
            return self.base.size.clone();
        }

        // 计算基于内容的尺寸
        let padding = self.base.style.padding;
        let (_content_w, _content_h) = match &self.base.layout {
            Layout::Flex { direction, gap, .. } => {
                let is_row = *direction == Direction::Horizontal;
                let total_gap = *gap * (self.children.len().saturating_sub(1) as f32);
                let mut main_size = 0.0f32;
                let mut cross_size = 0.0f32;
                for child in &self.children {
                    let hint = child.size_hint();
                    let w = hint.width.max(0.0);
                    let h = hint.height.max(0.0);
                    if is_row {
                        main_size += w;
                        cross_size = cross_size.max(h);
                    } else {
                        main_size += h;
                        cross_size = cross_size.max(w);
                    }
                }
                main_size += total_gap;
                let w = if is_row {
                    main_size + padding.left + padding.right
                } else {
                    cross_size + padding.left + padding.right
                };
                let h = if is_row {
                    cross_size + padding.top + padding.bottom
                } else {
                    main_size + padding.top + padding.bottom
                };
                (w, h)
            }
            Layout::Grid {
                columns,
                rows,
                gap_x,
                gap_y,
            } => {
                let cols = (*columns as usize).max(1);
                let nrows = if *rows > 0 {
                    *rows as usize
                } else {
                    (self.children.len() + cols - 1) / cols
                }
                .max(1);
                let mut max_w = 0.0f32;
                let mut max_h = 0.0f32;
                for child in &self.children {
                    let hint = child.size_hint();
                    max_w = max_w.max(hint.width);
                    max_h = max_h.max(hint.height);
                }
                let cw = max_w * cols as f32 + *gap_x * cols.saturating_sub(1) as f32;
                let ch = max_h * nrows as f32 + *gap_y * nrows.saturating_sub(1) as f32;
                (
                    cw + padding.left + padding.right,
                    ch + padding.top + padding.bottom,
                )
            }
            _ => {
                if self.base.rect.w > 0.0 || self.base.rect.h > 0.0 {
                    (self.base.rect.w, self.base.rect.h)
                } else {
                    (400.0, 300.0)
                }
            }
        };

        // 每个维度独立判断：
        // - size > 0 → 使用固定值
        // - size == 0 → 使用内容尺寸（auto：子组件内容撑开）
        // 之前忽略内容尺寸直接返回 0，导致 auto Container（flex_row 日志行等）
        // size_hint 恒 (0,0) → ScrollContainer 堆叠 cursor 不累加 → 全叠 y=0。
        let w = if self.base.size.width > 0.0 {
            self.base.size.width
        } else {
            _content_w
        };
        let h = if self.base.size.height > 0.0 {
            self.base.size.height
        } else {
            _content_h
        };

        Size::new(w, h)
    }

    fn update(&mut self, dt: f32, events: &[Event]) -> Vec<Action> {
        self.base.update_animations(dt);

        let mut actions = Vec::new();

        // 可点击容器：检测 hover / click（导航项等）
        if self.clickable {
            let rect = self.base.rect;
            for event in events {
                match event {
                    Event::MouseMove { x, y } => {
                        self.hovered = rect.contains(*x, *y);
                    }
                    Event::MouseDown {
                        x,
                        y,
                        button: MouseButton::Left,
                    } => {
                        if rect.contains(*x, *y) {
                            self.pressed = true;
                        }
                    }
                    Event::MouseUp {
                        x,
                        y,
                        button: MouseButton::Left,
                    } => {
                        let was_pressed = self.pressed;
                        self.pressed = false;
                        if was_pressed && rect.contains(*x, *y) {
                            if let Some(cb) = &self.on_click {
                                cb();
                            }
                            actions.push(Action::Clicked {
                                component_id: self.base.id.clone(),
                            });
                        }
                    }
                    _ => {}
                }
            }
        }

        // 冒泡模式下跳过子组件传播（子组件已通过 handle_event_bubbling 收到事件）
        if !self.base.in_bubble {
            for child in self.children.iter_mut() {
                actions.extend(child.update(dt, events));
            }
        }

        actions
    }

    fn render(&self, renderer: &mut Renderer) {
        if !self.base.visible {
            return;
        }

        let rect = self.base.effective_rect();
        let style = &self.base.style;
        let alpha = self.base.effective_opacity();

        // 阴影 - 多层渐变实现柔和效果
        if style.shadow.blur > 0.0 {
            let shadow = style.shadow;
            let shadow_alpha = shadow.color.a * alpha;
            let base_x = rect.x + shadow.offset_x;
            let base_y = rect.y + shadow.offset_y;

            // 多层阴影实现柔和效果
            let blur_layers = [
                (shadow.blur * 1.5, 0.04),
                (shadow.blur, 0.08),
                (shadow.blur * 0.6, 0.15),
                (shadow.blur * 0.3, 0.25),
            ];

            for (blur_offset, alpha_mult) in blur_layers.iter() {
                let layer_alpha = shadow_alpha * alpha_mult;
                if layer_alpha > 0.005 {
                    renderer.draw_rounded_rect(
                        base_x - blur_offset * 0.3,
                        base_y + blur_offset * 0.5,
                        rect.w + blur_offset * 0.6,
                        rect.h + blur_offset * 0.5,
                        style.corner_radius + blur_offset * 0.3,
                        [shadow.color.r, shadow.color.g, shadow.color.b, layer_alpha],
                    );
                }
            }
        }

        // 背景（可点击容器支持 hover / pressed 状态色）
        // 透明背景必须真的不画：之前用页面底色填满，会盖住父级的卡片底色/阴影/渐变。
        let bg = if self.clickable && self.pressed {
            style
                .active_background
                .or(style.hover_background)
                .unwrap_or(style.background)
        } else if self.clickable && self.hovered {
            style.hover_background.unwrap_or(style.background)
        } else {
            style.background
        };
        if bg.a > 0.0 {
            renderer.draw_rounded_rect(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                style.corner_radius,
                [bg.r, bg.g, bg.b, bg.a * alpha],
            );
        }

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

        // 子组件使用绝对坐标，不需要 offset 转换
        // 视口剔除：跳过不可见与完全在父容器外的子组件（留 50px 容差）
        for child in &self.children {
            if !child.is_visible() {
                continue;
            }
            let cr = child.rect();
            if cr.y + cr.h < rect.y - 50.0 || cr.y > rect.y + rect.h + 50.0 {
                continue;
            }
            child.render(renderer);
        }
    }

    fn debug_render(&self, renderer: &mut Renderer, depth: u32) {
        let rect = self.base.rect; // 直接使用字段
        // 容器使用蓝色
        let alpha = (0.8 - depth as f32 * 0.15).max(0.2);
        let color = [0.2, 0.6, 1.0, alpha];

        renderer.draw_debug_rect(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            color,
            Some(&self.base.id),
            depth,
        );

        // 递归渲染子组件的调试信息
        for child in &self.children {
            child.debug_render(renderer, depth + 1);
        }
    }

    fn children(&self) -> Option<&[Box<dyn Component>]> {
        Some(&self.children)
    }

    fn children_mut(&mut self) -> Option<&mut Vec<Box<dyn Component>>> {
        Some(&mut self.children)
    }

    fn add_child(&mut self, mut child: Box<dyn Component>) {
        child.update_absolute_rect(self.base.rect.x, self.base.rect.y);
        self.children.push(child);
        if !matches!(self.base.layout, Layout::Absolute { .. }) {
            self.apply_layout();
        }
    }

    fn remove_child(&mut self, id: &str) -> Option<Box<dyn Component>> {
        if let Some(index) = self.children.iter().position(|c| c.id() == id) {
            let removed = self.children.remove(index);
            if !matches!(self.base.layout, Layout::Absolute { .. }) {
                self.apply_layout();
            }
            Some(removed)
        } else {
            None
        }
    }

    /// 递归删除：搜索所有后代组件（包括嵌套容器内的），找到就删。
    /// 比 remove_child 更宽容——不用管组件在树的哪一层。
    fn remove_descendant(&mut self, id: &str) -> Option<Box<dyn Component>> {
        // 先查直接子组件
        if let Some(index) = self.children.iter().position(|c| c.id() == id) {
            let removed = self.children.remove(index);
            if !matches!(self.base.layout, Layout::Absolute { .. }) {
                self.apply_layout();
            }
            return Some(removed);
        }
        // 再递归查每个子组件的后代
        for child in &mut self.children {
            // 尝试把 child 当容器用：调用它的 remove_descendant
            // 由于 child 是 Box<dyn Component>，需要用 trait 方法
            // Component trait 有 remove_descendant 默认实现（非递归），
            // Container 覆盖了它（递归），所以这里直接调就行
            if let Some(removed) = child.remove_descendant(id) {
                if !matches!(self.base.layout, Layout::Absolute { .. }) {
                    self.apply_layout();
                }
                return Some(removed);
            }
        }
        None
    }

    /// 子组件增删后重新应用布局（child_ops 路径绕过了 add_child/remove_child）
    fn on_children_changed(&mut self) {
        if !matches!(self.base.layout, Layout::Absolute { .. }) {
            self.apply_layout();
        }
    }

    fn set_viewport_height(&mut self, height: f32) {
        self.base.viewport_height = height;
        for child in self.children.iter_mut() {
            child.set_viewport_height(height);
        }
    }

    fn set_in_bubble(&mut self, in_bubble: bool) {
        self.base.in_bubble = in_bubble;
    }

    fn base_mut(&mut self) -> &mut crate::framework::ComponentBase {
        &mut self.base
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framework::Component;
    use crate::ui::widgets::label::Label;

    fn make_container(id: &str) -> Container {
        Container::new(id)
    }

    #[test]
    fn test_container_creation() {
        let c = make_container("c1");
        assert_eq!(c.id(), "c1");
        assert!(c.children.is_empty());
    }

    #[test]
    fn test_container_add_child() {
        let mut c = make_container("c1");
        c.base.rect = Rect::new(0.0, 0.0, 400.0, 300.0);
        let label = Label::new("lbl1", "Hello");
        c.add_child(Box::new(label));
        assert_eq!(c.children.len(), 1);
    }

    #[test]
    fn test_container_remove_child() {
        let mut c = make_container("c1");
        c.base.rect = Rect::new(0.0, 0.0, 400.0, 300.0);
        c.add_child(Box::new(Label::new("lbl1", "Hello")));
        c.add_child(Box::new(Label::new("lbl2", "World")));

        let removed = c.remove_child("lbl1");
        assert!(removed.is_some());
        assert_eq!(c.children.len(), 1);
        assert_eq!(c.children[0].id(), "lbl2");

        let not_found = c.remove_child("nonexistent");
        assert!(not_found.is_none());
    }

    #[test]
    fn test_container_children_accessors() {
        let mut c = make_container("c1");
        c.base.rect = Rect::new(0.0, 0.0, 400.0, 300.0);
        c.add_child(Box::new(Label::new("lbl1", "Hello")));

        assert!(c.children().is_some());
        assert_eq!(c.children().unwrap().len(), 1);
        assert!(c.children_mut().is_some());
    }

    #[test]
    fn test_container_size_hint() {
        let mut c = make_container("c1");
        // 默认 (0,0) 时返回基于内容的尺寸（无子组件，仅 padding）
        let hint = c.size_hint();
        assert!(hint.width >= 0.0);
        assert!(hint.height >= 0.0);

        // Explicit size takes priority
        c.base.size = Size::new(100.0, 50.0);
        let hint = c.size_hint();
        assert_eq!(hint.width, 100.0);
        assert_eq!(hint.height, 50.0);
    }

    #[test]
    fn test_container_flex_column_layout() {
        let mut c = make_container("c1");
        c.base.rect = Rect::new(0.0, 0.0, 200.0, 400.0);
        c.base.layout = Layout::flex_col().gap(10.0);

        c.add_child(Box::new({
            let mut l = Label::new("a", "A");
            l.base.size = Size::new(100.0, 50.0);
            l
        }));
        c.add_child(Box::new({
            let mut l = Label::new("b", "B");
            l.base.size = Size::new(100.0, 50.0);
            l
        }));

        // Children should be laid out vertically with gap
        let a_rect = c.children[0].rect();
        let b_rect = c.children[1].rect();
        assert_eq!(a_rect.y, 0.0); // padding.top (默认 0，Container 是布局原语)
        assert_eq!(b_rect.y, 0.0 + 50.0 + 10.0); // padding.top + a.height + gap
    }

    #[test]
    fn test_container_flex_row_layout() {
        let mut c = make_container("c1");
        c.base.rect = Rect::new(0.0, 0.0, 400.0, 100.0);
        c.base.layout = Layout::flex_row().gap(10.0);

        c.add_child(Box::new({
            let mut l = Label::new("a", "A");
            l.base.size = Size::new(100.0, 30.0);
            l
        }));
        c.add_child(Box::new({
            let mut l = Label::new("b", "B");
            l.base.size = Size::new(100.0, 30.0);
            l
        }));

        let a_rect = c.children[0].rect();
        let b_rect = c.children[1].rect();
        assert_eq!(a_rect.x, 0.0); // padding.left (默认 0，Container 是布局原语)
        assert_eq!(b_rect.x, 0.0 + 100.0 + 10.0); // padding.left + a.width + gap
    }

    #[test]
    fn test_container_set_rect_triggers_layout() {
        let mut c = make_container("c1");
        c.base.rect = Rect::new(0.0, 0.0, 200.0, 200.0);
        c.base.layout = Layout::flex_col().gap(0.0);
        c.add_child(Box::new({
            let mut l = Label::new("a", "A");
            l.base.size = Size::new(100.0, 50.0);
            l
        }));

        // Change rect -> should re-layout
        c.set_rect(Rect::new(0.0, 0.0, 200.0, 300.0));
        assert_eq!(c.base.rect.h, 300.0);
    }

    #[test]
    fn test_container_visible_enabled() {
        let mut c = make_container("c1");
        assert!(c.is_visible());
        assert!(c.is_enabled());

        c.set_visible(false);
        assert!(!c.is_visible());

        c.set_enabled(false);
        assert!(!c.is_enabled());
    }
}
