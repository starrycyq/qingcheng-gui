//! 滚动容器 - 支持内容溢出滚动、滚动条指示器

use crate::framework::{
    Action, Align, Component, ComponentBase, Direction, Event, Layout, LayoutEngine, Rect, Rgba,
    Size, Style,
};
use crate::renderer::Renderer;

/// 滚动容器
///
/// 当内容超出视口时，显示滚动条并支持鼠标滚轮滚动。
///
/// # Example
///
/// ```rust,ignore
/// let mut scroll = ScrollContainer::new("scroll")
///     .with_rect(0.0, 0.0, 400.0, 300.0);
///
/// // 内容可以超出视口
/// scroll.add_child(Box::new(long_content));
/// ```
pub struct ScrollContainer {
    pub base: ComponentBase,
    children: Vec<Box<dyn Component>>,
    /// 内容总宽度
    content_width: f32,
    /// 内容总高度
    content_height: f32,
    /// 水平滚动偏移
    scroll_x: f32,
    /// 垂直滚动偏移
    scroll_y: f32,
    /// 最大滚动偏移
    max_scroll_x: f32,
    max_scroll_y: f32,
    /// 滚动条是否可见
    show_h_scrollbar: bool,
    show_v_scrollbar: bool,
    /// 滚动条是否正在 hover
    v_scrollbar_hovered: bool,
    h_scrollbar_hovered: bool,
    /// 是否正在拖拽滚动条
    v_scrollbar_dragging: bool,
    h_scrollbar_dragging: bool,
    drag_start_y: f32,
    drag_start_x: f32,
    drag_start_offset_y: f32,
    drag_start_offset_x: f32,
    /// 滚动条宽度
    bar_thickness: f32,
    /// 标志：正在进行布局计算，避免递归调用apply_layout
    layouting: bool,
}

impl ScrollContainer {
    pub fn new(id: &str) -> Self {
        use crate::framework::qingcheng;
        let mut base = ComponentBase::new(id).with_size(400.0, 300.0);
        base.style = Style::default()
            .background(Rgba::TRANSPARENT)
            .corner_radius(qingcheng::RADIUS_MD);

        Self {
            base,
            children: Vec::new(),
            content_width: 0.0,
            content_height: 0.0,
            scroll_x: 0.0,
            scroll_y: 0.0,
            max_scroll_x: 0.0,
            max_scroll_y: 0.0,
            show_h_scrollbar: false,
            show_v_scrollbar: false,
            v_scrollbar_hovered: false,
            h_scrollbar_hovered: false,
            v_scrollbar_dragging: false,
            h_scrollbar_dragging: false,
            drag_start_y: 0.0,
            drag_start_x: 0.0,
            drag_start_offset_y: 0.0,
            drag_start_offset_x: 0.0,
            bar_thickness: 8.0,
            layouting: false,
        }
    }

    #[allow(dead_code)]
    pub fn with_rect(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.base.rect = Rect::new(x, y, w, h);
        self.base.relative_rect = Rect::new(x, y, w, h);
        if w > 0.0 || h > 0.0 {
            self.base.size = Size::new(w, h);
        }
        self
    }

    /// 链式设置尺寸（flex 下 0 表示 auto 拉伸）
    pub fn with_size(mut self, w: f32, h: f32) -> Self {
        self.base.size = Size::new(w, h);
        self
    }

    /// 链式设置布局（与 Container 一致）
    pub fn with_layout(mut self, layout: Layout) -> Self {
        self.base.layout = layout;
        self
    }

    /// 设置内容区域大小（由子组件计算得出）
    pub fn set_content_size(&mut self, width: f32, height: f32) {
        self.content_width = width;
        self.content_height = height;
        self.update_scroll_bounds();
    }

    /// 滚动到指定位置
    #[allow(dead_code)]
    pub fn scroll_to(&mut self, x: f32, y: f32) {
        self.scroll_x = x.clamp(0.0, self.max_scroll_x);
        self.scroll_y = y.clamp(0.0, self.max_scroll_y);
    }

    /// 相对滚动
    pub fn scroll_by(&mut self, dx: f32, dy: f32) {
        self.scroll_x = (self.scroll_x + dx).clamp(0.0, self.max_scroll_x);
        self.scroll_y = (self.scroll_y + dy).clamp(0.0, self.max_scroll_y);
    }

    /// 获取当前滚动偏移
    #[allow(dead_code)]
    pub fn scroll_offset(&self) -> (f32, f32) {
        (self.scroll_x, self.scroll_y)
    }

    /// 滚动到底部
    #[allow(dead_code)]
    pub fn scroll_to_bottom(&mut self) {
        self.scroll_y = self.max_scroll_y;
    }

    fn update_scroll_bounds(&mut self) {
        let viewport_w = self.base.rect.w;
        let viewport_h = self.base.rect.h;
        self.max_scroll_x = (self.content_width - viewport_w).max(0.0);
        self.max_scroll_y = (self.content_height - viewport_h).max(0.0);
        self.show_h_scrollbar = self.max_scroll_x > 0.001;
        self.show_v_scrollbar = self.max_scroll_y > 0.001;
        self.scroll_x = self.scroll_x.min(self.max_scroll_x);
        self.scroll_y = self.scroll_y.min(self.max_scroll_y);
    }

    /// 自动计算内容大小（遍历子组件）
    ///
    /// 使用 relative_rect（不随滚动偏移变化）而非 rect（已被滚动偏移修改），
    /// 否则滚动后 content_height 会缩小 → max_scroll_y 缩小 → scroll_y 被 clamp 回去，
    /// 形成反馈循环导致内容弹回、滚轮推不动、后面 section 定位不准。
    pub fn auto_content_size(&mut self) {
        let mut max_w = 0.0f32;
        let mut max_h = 0.0f32;
        for child in &self.children {
            let rel = child.relative_rect();
            let right = rel.x + rel.w;
            let bottom = rel.y + rel.h;
            if right > max_w {
                max_w = right;
            }
            if bottom > max_h {
                max_h = bottom;
            }
        }
        self.set_content_size(max_w, max_h);
    }

    /// 应用布局：计算子组件位置（类似 Container 的逻辑）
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
            rect.x + padding.left,
            rect.y + padding.top,
            (rect.w - padding.left - padding.right).max(0.0),
            (rect.h - padding.top - padding.bottom).max(0.0),
        );

        // 获取子组件尺寸（跳过不可见子组件）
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

        match &self.base.layout {
            Layout::Flex {
                direction,
                align,
                justify,
                gap,
                wrap,
            } => {
                // 滚动容器：子组件保持自然尺寸，不按视口均分填充。
                // 内容超出视口时通过滚动查看，因此跳过 distribute_flex_sizes。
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
                        let mut final_rect = *rel_pos;
                        match (*direction, *align) {
                            (Direction::Horizontal, Align::Stretch) => {
                                final_rect.h = content_rect.h.max(rel_pos.h);
                            }
                            (Direction::Vertical, Align::Stretch) => {
                                final_rect.w = content_rect.w.max(rel_pos.w);
                            }
                            _ => {}
                        }
                        let abs_rect = Rect::new(
                            content_rect.x + final_rect.x,
                            content_rect.y + final_rect.y,
                            final_rect.w,
                            final_rect.h,
                        );
                        self.children[child_idx].set_rect(abs_rect);
                        self.children[child_idx].set_relative_rect(Rect::new(
                            padding.left + final_rect.x,
                            padding.top + final_rect.y,
                            final_rect.w,
                            final_rect.h,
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
                let positions = LayoutEngine::compute_stack_layout(*align, content_rect, &sizes);

                for (vi, &child_idx) in visible.iter().enumerate() {
                    if let Some(rel_pos) = positions.get(vi) {
                        let abs_rect = Rect::new(
                            content_rect.x + rel_pos.x,
                            content_rect.y + rel_pos.y,
                            rel_pos.w,
                            rel_pos.h,
                        );
                        self.children[child_idx].set_rect(abs_rect);
                        self.children[child_idx].set_relative_rect(Rect::new(
                            padding.left + rel_pos.x,
                            padding.top + rel_pos.y,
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
                            content_rect.x + rel_pos.x,
                            content_rect.y + rel_pos.y,
                            rel_pos.w,
                            rel_pos.h,
                        );
                        self.children[child_idx].set_rect(abs_rect);
                        self.children[child_idx].set_relative_rect(Rect::new(
                            padding.left + rel_pos.x,
                            padding.top + rel_pos.y,
                            rel_pos.w,
                            rel_pos.h,
                        ));
                    }
                }
            }
        }

        // 更新滚动范围 + 把当前滚动偏移应用到子组件绝对坐标
        // （apply_layout 算的是未滚动坐标，不重新定位会让内容跳回顶部）
        self.auto_content_size();
        let abs_x = self.base.rect.x - self.scroll_x;
        let abs_y = self.base.rect.y - self.scroll_y;
        for child in self.children.iter_mut() {
            child.update_absolute_rect(abs_x, abs_y);
        }
        self.layouting = false;
    }

    fn scrollbar_v_rect(&self) -> Rect {
        let viewport_h = self.base.rect.h.max(1.0);
        // 比例条长，但不能长过视口（容器很矮时 24px 下限会超过视口）
        let mut bar_h = (viewport_h / self.content_height.max(1.0) * viewport_h).max(24.0);
        bar_h = bar_h.min(viewport_h);
        let travel = (viewport_h - bar_h).max(0.0);
        let bar_y = if self.max_scroll_y > 0.001 && travel > 0.0 {
            (self.scroll_y / self.max_scroll_y) * travel
        } else {
            0.0
        };
        Rect::new(
            self.base.rect.x + self.base.rect.w - self.bar_thickness - 4.0,
            self.base.rect.y + bar_y,
            self.bar_thickness,
            bar_h,
        )
    }

    fn scrollbar_h_rect(&self) -> Rect {
        let viewport_w = self.base.rect.w.max(1.0);
        let mut bar_w = (viewport_w / self.content_width.max(1.0) * viewport_w).max(24.0);
        bar_w = bar_w.min(viewport_w);
        let travel = (viewport_w - bar_w).max(0.0);
        let bar_x = if self.max_scroll_x > 0.001 && travel > 0.0 {
            (self.scroll_x / self.max_scroll_x) * travel
        } else {
            0.0
        };
        Rect::new(
            self.base.rect.x + bar_x,
            self.base.rect.y + self.base.rect.h - self.bar_thickness - 4.0,
            bar_w,
            self.bar_thickness,
        )
    }
}

impl Component for ScrollContainer {
    fn id(&self) -> &str {
        &self.base.id
    }

    fn rect(&self) -> Rect {
        self.base.rect
    }

    fn set_rect(&mut self, rect: Rect) {
        self.base.rect = rect;
        self.base.relative_rect = rect;
        self.update_scroll_bounds();
        // 触发子组件布局计算
        self.apply_layout();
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
            child.update_absolute_rect(
                parent_x + self.base.relative_rect.x - self.scroll_x,
                parent_y + self.base.relative_rect.y - self.scroll_y,
            );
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
        // 布局改变时重新计算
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

    fn has_active_animations(&self) -> bool {
        // 拖拽滚动条时需要持续重绘，否则 handle_mouse_move 不触发 request_redraw
        // 会导致拖拽时画面不更新（卡顿）
        self.v_scrollbar_dragging || self.h_scrollbar_dragging
    }

    fn size_hint(&self) -> Size {
        // auto 布局：宽高未设返回 (0,0)，让父容器 distribute_grow 拉伸填满。
        // flex_col 默认 align=Stretch（已修）让宽度链不塌；高度链靠 size_hint 0 让 distribute grow。
        // 之前高度固定 200 导致 ScrollContainer 不填满父容器剩余空间（日志页 log_scroll 高度 200 不填满）。
        if self.base.size.width <= 0.0 && self.base.size.height <= 0.0 {
            return Size::new(0.0, 0.0);
        }
        if self.base.size.width > 0.0 || self.base.size.height > 0.0 {
            return Size::new(self.base.size.width, self.base.size.height);
        }
        Size::new(0.0, 0.0)
    }

    fn update(&mut self, dt: f32, events: &[Event]) -> Vec<Action> {
        if self.layouting {
            return Vec::new();
        }
        self.layouting = true;
        self.base.update_animations(dt);
        let mut actions = Vec::new();

        let old_scroll_x = self.scroll_x;
        let old_scroll_y = self.scroll_y;

        for event in events {
            match event {
                Event::MouseMove { x, y } => {
                    let v_bar = self.scrollbar_v_rect();
                    let h_bar = self.scrollbar_h_rect();
                    self.v_scrollbar_hovered = self.show_v_scrollbar && v_bar.contains(*x, *y);
                    self.h_scrollbar_hovered = self.show_h_scrollbar && h_bar.contains(*x, *y);

                    if self.v_scrollbar_dragging {
                        let viewport_h = self.base.rect.h;
                        let bar_h = v_bar.h;
                        let denom = (viewport_h - bar_h).max(1.0);
                        let ratio = self.max_scroll_y / denom;
                        self.scroll_y = self.drag_start_offset_y + (*y - self.drag_start_y) * ratio;
                        self.scroll_y = self.scroll_y.clamp(0.0, self.max_scroll_y);
                    }
                    if self.h_scrollbar_dragging {
                        let viewport_w = self.base.rect.w;
                        let bar_w = h_bar.w;
                        let denom = (viewport_w - bar_w).max(1.0);
                        let ratio = self.max_scroll_x / denom;
                        self.scroll_x = self.drag_start_offset_x + (*x - self.drag_start_x) * ratio;
                        self.scroll_x = self.scroll_x.clamp(0.0, self.max_scroll_x);
                    }
                }
                Event::MouseScroll { dx, dy, x, y } => {
                    // 只在本组件区域内响应滚轮
                    if self.hit_test((*x, *y)) {
                        // winit: 滚轮向上 dy>0，应查看上方内容 → scroll_y 减小，故取反
                        // 系数 2.5：由 app 层把 line delta 乘 20 后再次放大，保持可感知速度
                        self.scroll_by(dx * 2.5, -dy * 2.5);
                    }
                }
                Event::MouseDown { x, y, .. } => {
                    // 只在滚动条可见且在条上时才进入拖拽
                    if self.show_v_scrollbar && self.v_scrollbar_hovered {
                        self.v_scrollbar_dragging = true;
                        self.drag_start_y = *y;
                        self.drag_start_offset_y = self.scroll_y;
                        actions.push(Action::Custom {
                            name: "scroll_drag_start".into(),
                            data: vec![],
                        });
                    }
                    if self.show_h_scrollbar && self.h_scrollbar_hovered {
                        self.h_scrollbar_dragging = true;
                        self.drag_start_x = *x;
                        self.drag_start_offset_x = self.scroll_x;
                    }
                }
                Event::MouseUp { .. } => {
                    self.v_scrollbar_dragging = false;
                    self.h_scrollbar_dragging = false;
                }
                Event::PointerRelease => {
                    // 拖拽到容器外松手时 MouseUp 不会送达，需兜底停止拖拽
                    self.v_scrollbar_dragging = false;
                    self.h_scrollbar_dragging = false;
                }
                _ => {}
            }
        }

        // 更新子组件（冒泡模式下跳过，子组件已通过 handle_event_bubbling 收到事件）
        if !self.base.in_bubble {
            for child in self.children.iter_mut() {
                actions.extend(child.update(dt, events));
            }
        }

        // 只在滚动偏移变化时重新计算内容大小和更新子组件位置，
        // 避免每帧都遍历整棵子树（主要性能瓶颈）
        let scroll_changed = (self.scroll_x - old_scroll_x).abs() > 0.01
            || (self.scroll_y - old_scroll_y).abs() > 0.01;
        if scroll_changed {
            self.auto_content_size();
            let abs_x = self.base.rect.x - self.scroll_x;
            let abs_y = self.base.rect.y - self.scroll_y;
            for child in self.children.iter_mut() {
                child.update_absolute_rect(abs_x, abs_y);
            }
        }

        self.layouting = false;
        actions
    }

    /// 子组件增删后：重算内容尺寸（滚动范围）+ 重新定位子组件
    ///（child_ops 路径绕过了 add_child/remove_child，必须在此刷新）
    fn on_children_changed(&mut self) {
        self.auto_content_size();
        self.apply_layout();
    }

    fn render(&self, renderer: &mut Renderer) {
        use crate::framework::qingcheng;
        if !self.base.visible {
            return;
        }

        let rect = self.base.effective_rect();
        let style = &self.base.style;
        let alpha = self.base.effective_opacity();

        // 背景：透明就不画（不能拿页面底色填满，否则会盖住父卡片）
        let bg = style.background;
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

        // 裁剪子组件到视口区域内
        let bar_margin = if self.show_v_scrollbar {
            self.bar_thickness + 8.0
        } else {
            0.0
        };
        let h_bar_margin = if self.show_h_scrollbar {
            self.bar_thickness + 8.0
        } else {
            0.0
        };
        renderer.push_clip(rect.x, rect.y, rect.w - bar_margin, rect.h - h_bar_margin);

        // 视口剔除：跳过完全在视口外的子组件，避免不必要的渲染开销
        let vp_x = self.base.rect.x;
        let vp_y = self.base.rect.y;
        let vp_w = self.base.rect.w;
        let vp_h = self.base.rect.h;
        for child in &self.children {
            let cr = child.rect();
            if cr.y + cr.h < vp_y - 50.0 || cr.y > vp_y + vp_h + 50.0 {
                continue;
            }
            if cr.x + cr.w < vp_x - 50.0 || cr.x > vp_x + vp_w + 50.0 {
                continue;
            }
            child.render(renderer);
        }

        renderer.pop_clip();

        // 滚动条轨道背景（垂直）
        if self.show_v_scrollbar {
            let track_x = self.base.rect.x + self.base.rect.w - self.bar_thickness - 4.0;
            let track_y = self.base.rect.y;
            let track_h = self.base.rect.h;
            renderer.draw_rounded_rect(
                track_x + 2.0,
                track_y + 2.0,
                self.bar_thickness - 4.0,
                track_h - 4.0,
                (self.bar_thickness - 4.0) / 2.0,
                [0.8, 0.8, 0.82, 0.05 * alpha],
            );

            let v_bar = self.scrollbar_v_rect();
            let bar_alpha = if self.v_scrollbar_dragging {
                0.75
            } else if self.v_scrollbar_hovered {
                0.5
            } else {
                0.25
            };
            let bar_color = qingcheng::neutral::C500
                .with_alpha(bar_alpha * alpha)
                .to_array();
            renderer.draw_rounded_rect(
                v_bar.x + 1.0,
                v_bar.y,
                v_bar.w - 2.0,
                v_bar.h,
                (v_bar.w - 2.0) / 2.0,
                bar_color,
            );
        }

        // 滚动条轨道背景（水平）
        if self.show_h_scrollbar {
            let track_x = self.base.rect.x;
            let track_y = self.base.rect.y + self.base.rect.h - self.bar_thickness - 4.0;
            let track_w = self.base.rect.w;
            renderer.draw_rounded_rect(
                track_x + 2.0,
                track_y + 2.0,
                track_w - 4.0,
                self.bar_thickness - 4.0,
                (self.bar_thickness - 4.0) / 2.0,
                qingcheng::neutral::C300.with_alpha(0.05 * alpha).to_array(),
            );

            let h_bar = self.scrollbar_h_rect();
            let bar_alpha = if self.h_scrollbar_dragging {
                0.75
            } else if self.h_scrollbar_hovered {
                0.5
            } else {
                0.25
            };
            let bar_color = qingcheng::neutral::C500
                .with_alpha(bar_alpha * alpha)
                .to_array();
            renderer.draw_rounded_rect(
                h_bar.x,
                h_bar.y + 1.0,
                h_bar.w,
                h_bar.h - 2.0,
                (h_bar.h - 2.0) / 2.0,
                bar_color,
            );
        }
    }

    fn children(&self) -> Option<&[Box<dyn Component>]> {
        Some(&self.children)
    }

    fn children_mut(&mut self) -> Option<&mut Vec<Box<dyn Component>>> {
        Some(&mut self.children)
    }

    fn add_child(&mut self, child: Box<dyn Component>) {
        self.children.push(child);
        // 注意：不在这里调用 apply_layout，因为此时可能还没有正确的 rect
        // 布局会在 set_rect 时自动触发
    }

    fn remove_child(&mut self, id: &str) -> Option<Box<dyn Component>> {
        if let Some(index) = self.children.iter().position(|c| c.id() == id) {
            Some(self.children.remove(index))
        } else {
            None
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

    fn scroll_offset(&self) -> (f32, f32) {
        (self.scroll_x, self.scroll_y)
    }

    fn scroll_to_child(&mut self, child_id: &str) -> bool {
        let base_y = self.base.rect.y;
        let pad_top = self.base.style.padding.top;
        let current_scroll = self.scroll_y;
        let max_scroll = self.max_scroll_y;

        fn find_rect(comp: &dyn Component, id: &str) -> Option<Rect> {
            if comp.id() == id {
                return Some(comp.rect());
            }
            if let Some(children) = comp.children() {
                for child in children {
                    if let Some(r) = find_rect(child.as_ref(), id) {
                        return Some(r);
                    }
                }
            }
            None
        }

        if let Some(child_rect) = find_rect(self, child_id) {
            let target_scroll = child_rect.y - base_y - pad_top + current_scroll;
            self.scroll_y = target_scroll.clamp(0.0, max_scroll);
            // 立即更新子组件位置，避免等待下一帧 update() 时因 scroll_changed 检测失效
            // （update() 在入口处捕获 old_scroll_y，此时已是新值，scroll_changed=false）
            let abs_x = self.base.rect.x - self.scroll_x;
            let abs_y = self.base.rect.y - self.scroll_y;
            for child in self.children.iter_mut() {
                child.update_absolute_rect(abs_x, abs_y);
            }
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framework::{Component, MouseButton};

    fn make_scrollable() -> ScrollContainer {
        let mut s = ScrollContainer::new("sc").with_rect(0.0, 0.0, 200.0, 100.0);
        s.set_content_size(200.0, 600.0);
        // 加一个子组件：auto_content_size 不会把它清零
        s.add_child(Box::new(
            crate::ui::widgets::Container::new("inner").with_rect(0.0, 0.0, 200.0, 600.0),
        ));
        s
    }

    #[test]
    fn test_scroll_drag_v_scrollbar() {
        let mut s = make_scrollable();
        // 垂直滚动条在右侧：x = 200 - 8 - 4 = 188, w=8
        let bar_x = 188.0;

        // 先 MouseMove 让 hover 状态正确
        s.update(
            0.0,
            &[Event::MouseMove {
                x: bar_x + 4.0,
                y: 10.0,
            }],
        );
        // MouseDown 在滚动条上 → 开始拖拽
        s.update(
            0.0,
            &[Event::MouseDown {
                x: bar_x + 4.0,
                y: 10.0,
                button: MouseButton::Left,
            }],
        );
        // 拖到下方 → scroll_y 增大
        s.update(
            0.0,
            &[Event::MouseMove {
                x: bar_x + 4.0,
                y: 50.0,
            }],
        );
        assert!(
            s.scroll_y > 0.0,
            "拖拽滚动条应产生滚动偏移，实际 {}",
            s.scroll_y
        );

        // MouseUp 停止拖拽
        s.update(
            0.0,
            &[Event::MouseUp {
                x: bar_x + 4.0,
                y: 50.0,
                button: MouseButton::Left,
            }],
        );
        // PointerRelease 兜底（拖到容器外松手）
        s.update(0.0, &[Event::PointerRelease]);
    }

    #[test]
    fn test_scroll_pointer_release_stops_drag() {
        let mut s = make_scrollable();
        // 模拟拖拽中：MouseDown 在滚动条上
        s.update(0.0, &[Event::MouseMove { x: 192.0, y: 10.0 }]);
        s.update(
            0.0,
            &[Event::MouseDown {
                x: 192.0,
                y: 10.0,
                button: MouseButton::Left,
            }],
        );
        // 拖拽中
        s.update(0.0, &[Event::MouseMove { x: 192.0, y: 30.0 }]);
        let y_before = s.scroll_y;
        assert!(y_before > 0.0);

        // PointerRelease 兜底：拖到容器外松手，MouseUp 不送达
        s.update(0.0, &[Event::PointerRelease]);
        // 再 MouseMove 不应继续改变 scroll_y（dragging 已停）
        let y_after = s.scroll_y;
        s.update(0.0, &[Event::MouseMove { x: 192.0, y: 80.0 }]);
        assert_eq!(s.scroll_y, y_after, "PointerRelease 后不应继续拖拽");
    }

    #[test]
    fn test_scroll_wheel_updates_offset() {
        let mut s = make_scrollable();
        assert_eq!(s.scroll_y, 0.0);
        // 滚轮向下（dy<0）→ scroll_y 增大
        s.update(
            0.0,
            &[Event::MouseScroll {
                dx: 0.0,
                dy: -3.0,
                x: 50.0,
                y: 50.0,
            }],
        );
        assert!(s.scroll_y > 0.0, "滚轮向下应产生滚动偏移");
        // 滚轮向上（dy>0）→ scroll_y 减小
        let y_down = s.scroll_y;
        s.update(
            0.0,
            &[Event::MouseScroll {
                dx: 0.0,
                dy: 3.0,
                x: 50.0,
                y: 50.0,
            }],
        );
        assert!(s.scroll_y < y_down, "滚轮向上应减小偏移");
    }

    #[test]
    fn test_scroll_clamp_to_max() {
        let mut s = make_scrollable();
        // 滚很多次 → 不超过 max_scroll_y
        for _ in 0..100 {
            s.update(
                0.0,
                &[Event::MouseScroll {
                    dx: 0.0,
                    dy: -100.0,
                    x: 50.0,
                    y: 50.0,
                }],
            );
        }
        assert!(s.scroll_y <= s.max_scroll_y + 0.01, "scroll_y 不应超过 max");
    }
}
