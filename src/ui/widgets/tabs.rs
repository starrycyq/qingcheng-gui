use crate::framework::{
    Action, Animation, Component, ComponentBase, Easing, Event, Interactive, Layout, MouseButton,
    Rect, Rgba, Size, Style,
};
use crate::renderer::Renderer;
use crate::text::TextStyle as RenderTextStyle;

/// Tab 项
#[derive(Clone, Debug)]
pub struct TabItem {
    pub id: String,
    pub label: String,
    #[allow(dead_code)]
    pub icon: Option<String>,
    pub disabled: bool,
    pub badge: Option<String>,
}

impl TabItem {
    pub fn new(id: &str, label: &str) -> Self {
        Self {
            id: id.to_string(),
            label: label.to_string(),
            icon: None,
            disabled: false,
            badge: None,
        }
    }

    #[allow(dead_code)]
    pub fn with_icon(mut self, icon: &str) -> Self {
        self.icon = Some(icon.to_string());
        self
    }

    #[allow(dead_code)]
    pub fn disabled(mut self) -> Self {
        self.disabled = true;
        self
    }

    pub fn with_badge(mut self, badge: &str) -> Self {
        self.badge = Some(badge.to_string());
        self
    }
}

/// Tab 类型
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TabsType {
    Line, // 线条样式
    Card, // 卡片样式
    #[allow(dead_code)]
    Pill, // 胶囊样式
    #[allow(dead_code)]
    Button, // 按钮样式
}

/// Tab 位置
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum TabsPosition {
    Top,
    Left,
    Right,
    Bottom,
}

pub struct Tabs {
    pub base: ComponentBase,
    tabs: Vec<TabItem>,
    active_index: usize,
    tabs_type: TabsType,
    position: TabsPosition,
    hovered: bool,
    hovered_tab: Option<usize>,
    tab_height: f32,
    /// 指示器当前位置（动画插值）
    indicator_x: f32,
    /// 指示器目标位置
    indicator_target_x: f32,
    /// 指示器当前宽度
    indicator_width: f32,
    /// 指示器目标宽度
    indicator_target_width: f32,
    /// 指示器动画
    indicator_anim: Animation,
    /// 内容区切换动画
    content_opacity: Animation,
    on_change: Option<Box<dyn Fn(usize, &str) + 'static>>,
    children: Vec<Box<dyn Component>>,
}

impl Tabs {
    pub fn new(id: &str) -> Self {
        let mut base = ComponentBase::new(id).with_size(0.0, 0.0);
        base.style = Style::default().background(Rgba::TRANSPARENT);

        let mut indicator_anim = Animation::new(0.0);
        indicator_anim.duration = 0.3;
        indicator_anim.easing = Easing::EaseOutCubic;

        let mut content_opacity = Animation::new(1.0);
        content_opacity.duration = 0.2;
        content_opacity.easing = Easing::EaseOutQuad;

        Self {
            base,
            tabs: Vec::new(),
            active_index: 0,
            tabs_type: TabsType::Line,
            position: TabsPosition::Top,
            hovered: false,
            hovered_tab: None,
            tab_height: 40.0,
            indicator_x: 0.0,
            indicator_target_x: 0.0,
            indicator_width: 0.0,
            indicator_target_width: 0.0,
            indicator_anim,
            content_opacity,
            on_change: None,
            children: Vec::new(),
        }
    }

    #[allow(dead_code)]
    pub fn with_rect(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.base.rect = crate::framework::Rect::new(x, y, w, h);
        self.base.relative_rect = crate::framework::Rect::new(x, y, w, h);
        self
    }

    pub fn with_tabs(mut self, tabs: Vec<TabItem>) -> Self {
        self.tabs = tabs;
        self
    }

    pub fn with_type(mut self, tabs_type: TabsType) -> Self {
        self.tabs_type = tabs_type;
        self
    }

    #[allow(dead_code)]
    pub fn with_position(mut self, position: TabsPosition) -> Self {
        self.position = position;
        self
    }

    pub fn with_active(mut self, index: usize) -> Self {
        self.active_index = index.min(self.tabs.len().saturating_sub(1));
        self
    }

    pub fn on_change<F>(mut self, callback: F) -> Self
    where
        F: Fn(usize, &str) + 'static,
    {
        self.on_change = Some(Box::new(callback));
        self
    }

    pub fn add_child(&mut self, child: Box<dyn Component>) {
        self.children.push(child);
    }

    #[allow(dead_code)]
    pub fn active_index(&self) -> usize {
        self.active_index
    }

    #[allow(dead_code)]
    pub fn active_tab_id(&self) -> Option<&str> {
        self.tabs.get(self.active_index).map(|t| t.id.as_str())
    }

    pub fn set_active(&mut self, index: usize) {
        if index < self.tabs.len() && !self.tabs[index].disabled && index != self.active_index {
            self.active_index = index;

            // 启动指示器动画
            self.start_indicator_animation();

            // 启动内容切换动画
            self.content_opacity.from = self.content_opacity.current;
            self.content_opacity.to = 0.0;
            self.content_opacity.elapsed = 0.0;
            self.content_opacity.duration = 0.15;
            self.content_opacity.state = crate::framework::AnimationState::Running;

            // 更新新激活页面的位置
            let content_rect = self.content_rect();
            if let Some(child) = self.children.get_mut(self.active_index) {
                child.set_rect(content_rect);
                child.set_relative_rect(Rect::new(
                    0.0,
                    self.tab_height,
                    content_rect.w,
                    content_rect.h,
                ));
            }

            if let Some(ref callback) = self.on_change {
                callback(index, &self.tabs[index].id);
            }
        }
    }

    /// 启动指示器位置动画
    fn start_indicator_animation(&mut self) {
        let target_tab = self.tab_rect(self.active_index);
        self.indicator_target_width = target_tab.w * 0.5;
        self.indicator_target_x = target_tab.x + (target_tab.w - self.indicator_target_width) / 2.0;

        // 设置动画起点 - 使用当前指示器位置作为起点
        self.indicator_anim.from = self.indicator_x;
        self.indicator_anim.to = self.indicator_target_x;
        self.indicator_anim.current = self.indicator_x;
        self.indicator_anim.elapsed = 0.0;
        self.indicator_anim.duration = 0.3;
        self.indicator_anim.state = crate::framework::AnimationState::Running;
    }

    fn tab_rect(&self, index: usize) -> Rect {
        let rect = self.base.rect;

        match self.position {
            TabsPosition::Top | TabsPosition::Bottom => {
                let x = rect.x + self.tab_x_offset(index);
                let y = if self.position == TabsPosition::Top {
                    rect.y
                } else {
                    rect.y + rect.h - self.tab_height
                };

                Rect::new(x, y, self.tab_width(index), self.tab_height)
            }
            TabsPosition::Left | TabsPosition::Right => {
                let x = if self.position == TabsPosition::Left {
                    rect.x
                } else {
                    rect.x + rect.w - 120.0
                };

                Rect::new(
                    x,
                    rect.y + index as f32 * self.tab_height,
                    120.0,
                    self.tab_height,
                )
            }
        }
    }

    fn tab_x_offset(&self, index: usize) -> f32 {
        if self.tabs.is_empty() {
            return 0.0;
        }
        let available = self.base.rect.w;
        if available > 0.0 {
            // 等分布局：每个 tab 占据相同宽度
            available / self.tabs.len() as f32 * index as f32
        } else {
            // 布局前 fallback
            80.0 * index as f32
        }
    }

    fn tab_width(&self, _index: usize) -> f32 {
        if self.tabs.is_empty() {
            return 0.0;
        }
        let available = self.base.rect.w;
        if available > 0.0 {
            // 等分布局：每个 tab 占据相同宽度，避免标签重叠
            available / self.tabs.len() as f32
        } else {
            // 布局前 fallback
            80.0
        }
    }

    #[allow(dead_code)]
    fn content_rect(&self) -> Rect {
        let rect = self.base.rect;

        match self.position {
            TabsPosition::Top => Rect::new(
                rect.x,
                rect.y + self.tab_height,
                rect.w,
                rect.h - self.tab_height,
            ),
            TabsPosition::Bottom => Rect::new(rect.x, rect.y, rect.w, rect.h - self.tab_height),
            TabsPosition::Left => Rect::new(rect.x + 120.0, rect.y, rect.w - 120.0, rect.h),
            TabsPosition::Right => Rect::new(rect.x, rect.y, rect.w - 120.0, rect.h),
        }
    }

    fn update_indicator(&mut self) {
        let target_tab = self.tab_rect(self.active_index);
        self.indicator_x = target_tab.x + (target_tab.w - self.indicator_width) / 2.0;
        self.indicator_width = target_tab.w * 0.5;
        self.indicator_target_x = self.indicator_x;
        self.indicator_target_width = self.indicator_width;
    }
}

impl Component for Tabs {
    fn id(&self) -> &str {
        &self.base.id
    }

    fn rect(&self) -> Rect {
        self.base.rect
    }

    fn set_rect(&mut self, rect: Rect) {
        self.base.rect = rect;
        self.update_indicator();
        let content_rect = self.content_rect();
        // 更新所有子组件（所有页面）的 rect，确保最大化时所有页面都正确布局
        for child in self.children.iter_mut() {
            child.set_rect(content_rect);
            // relative_rect 必须包含 tab_height 偏移，
            // 否则 update_absolute_rect 会把内容放到标签栏区域（重叠）
            child.set_relative_rect(Rect::new(
                0.0,
                self.tab_height,
                content_rect.w,
                content_rect.h,
            ));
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
        // rect 位置变化后需重新计算指示器位置
        self.update_indicator();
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
        self.base.opacity.is_active()
            || self.base.scale.is_active()
            || self.indicator_anim.is_active()
            || self.content_opacity.is_active()
    }

    fn size_hint(&self) -> Size {
        // 宽度：优先用显式设置，否则用 rect，最后 0（auto stretch）
        let w = if self.base.size.width > 0.0 {
            self.base.size.width
        } else if self.base.rect.w > 0.0 {
            self.base.rect.w
        } else {
            0.0
        };

        // 高度：显式设置优先，否则自动计算 tab_height + 内容区高度
        let content_h = if self.active_index < self.children.len() {
            self.children[self.active_index].size_hint().height.max(0.0)
        } else {
            0.0
        };
        let h = if self.base.size.height > 0.0 {
            self.base.size.height
        } else {
            self.tab_height + content_h
        };

        Size::new(w, h)
    }

    fn children(&self) -> Option<&[Box<dyn Component>]> {
        // 只返回当前激活页面的子组件，避免事件分发到非激活页面
        if self.active_index < self.children.len() {
            Some(std::slice::from_ref(&self.children[self.active_index]))
        } else {
            Some(&[])
        }
    }

    fn children_mut(&mut self) -> Option<&mut Vec<Box<dyn Component>>> {
        // 返回所有子组件（tabs），允许 child_ops 增删 tab
        // 事件分发仍由 children()（只读）控制，只返回激活页
        Some(&mut self.children)
    }

    fn add_child(&mut self, mut child: Box<dyn Component>) {
        child.update_absolute_rect(self.base.rect.x, self.base.rect.y);
        self.children.push(child);
    }

    fn remove_child(&mut self, id: &str) -> Option<Box<dyn Component>> {
        if let Some(index) = self.children.iter().position(|c| c.id() == id) {
            Some(self.children.remove(index))
        } else {
            None
        }
    }

    fn update(&mut self, dt: f32, events: &[Event]) -> Vec<Action> {
        self.base.update_animations(dt);
        self.indicator_anim.update(dt);
        self.content_opacity.update(dt);

        // 指示器位置更新
        match self.indicator_anim.state {
            crate::framework::AnimationState::Running => {
                self.indicator_x = self.indicator_anim.current;
                self.indicator_width = self.indicator_target_width;
            }
            crate::framework::AnimationState::Completed | crate::framework::AnimationState::Idle => {
                self.indicator_x = self.indicator_target_x;
                self.indicator_width = self.indicator_target_width;
            }
            _ => {}
        }

        // 内容淡入：当淡出完成后开始淡入（只触发一次）
        if self.content_opacity.is_done()
            && self.content_opacity.to < 0.1
            && self.content_opacity.from < 0.1
        {
            self.content_opacity.from = 0.0;
            self.content_opacity.to = 1.0;
            self.content_opacity.current = 0.0;
            self.content_opacity.elapsed = 0.0;
            self.content_opacity.duration = 0.2;
            self.content_opacity.state = crate::framework::AnimationState::Running;
        }

        let mut actions = Vec::new();
        let mut tab_clicked = false;

        for event in events {
            match event {
                Event::MouseMove { x, y } => {
                    let pos = (*x, *y);
                    self.hovered = self.base.hit_test(pos);

                    self.hovered_tab = None;
                    for i in 0..self.tabs.len() {
                        let tab_rect = self.tab_rect(i);
                        if tab_rect.contains(pos.0, pos.1) {
                            self.hovered_tab = Some(i);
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

                    for i in 0..self.tabs.len() {
                        let tab_rect = self.tab_rect(i);
                        if tab_rect.contains(pos.0, pos.1) && !self.tabs[i].disabled {
                            self.set_active(i);
                            tab_clicked = true;
                            break;
                        }
                    }
                }
                _ => {}
            }
        }

        // 更新子组件（当前激活的 Tab 内容）
        // 注意：如果点击的是 Tab 标签栏，不将事件转发给子组件
        // 冒泡模式下跳过，子组件已通过 handle_event_bubbling 收到事件
        if !self.base.in_bubble && !tab_clicked {
            if let Some(child) = self.children.get_mut(self.active_index) {
                actions.extend(child.update(dt, events));
            }
        }

        actions
    }

    fn render(&self, renderer: &mut Renderer) {
        let rect = self.base.rect;
        let style = &self.base.style;
        let opacity = self.base.effective_opacity();

        // 背景（主题感知：透明背景用页面背景色）
        let bg = if style.background.a < 0.01 {
            crate::framework::qingcheng::bg_primary(self.base.theme)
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
                bg.with_alpha(opacity).to_array(),
            );
        }

        // 渲染 Tabs 标签栏
        for i in 0..self.tabs.len() {
            let tab = &self.tabs[i];
            let tab_rect = self.tab_rect(i);
            let is_active = self.active_index == i;
            let is_hovered = self.hovered_tab == Some(i);

            // Tab 背景
            match self.tabs_type {
                TabsType::Card => {
                    if is_active {
                        renderer.draw_rounded_rect(
                            tab_rect.x,
                            tab_rect.y,
                            tab_rect.w,
                            tab_rect.h,
                            8.0,
                            Rgba::WHITE.with_alpha(opacity).to_array(),
                        );

                        let shadow = crate::framework::qingcheng::shadow_soft();
                        let shadow_color = shadow
                            .color
                            .with_alpha(shadow.color.a * opacity * 0.5)
                            .to_array();
                        renderer.draw_shadow(
                            tab_rect.x,
                            tab_rect.y,
                            tab_rect.w,
                            tab_rect.h,
                            8.0,
                            shadow_color,
                            shadow.blur,
                            shadow.offset_y,
                        );
                    } else if is_hovered {
                        renderer.draw_rounded_rect(
                            tab_rect.x,
                            tab_rect.y,
                            tab_rect.w,
                            tab_rect.h,
                            8.0,
                            crate::framework::qingcheng::neutral::C100
                                .with_alpha(opacity * 0.5)
                                .to_array(),
                        );
                    }
                }
                TabsType::Pill => {
                    if is_active {
                        renderer.draw_rounded_rect(
                            tab_rect.x + 4.0,
                            tab_rect.y + 4.0,
                            tab_rect.w - 8.0,
                            tab_rect.h - 8.0,
                            16.0,
                            crate::framework::qingcheng::flame::C500
                                .with_alpha(opacity)
                                .to_array(),
                        );
                    } else if is_hovered {
                        renderer.draw_rounded_rect(
                            tab_rect.x + 4.0,
                            tab_rect.y + 4.0,
                            tab_rect.w - 8.0,
                            tab_rect.h - 8.0,
                            16.0,
                            crate::framework::qingcheng::neutral::C200
                                .with_alpha(opacity * 0.5)
                                .to_array(),
                        );
                    }
                }
                TabsType::Button => {
                    let bg_color = if is_active {
                        crate::framework::qingcheng::flame::C500
                    } else if is_hovered {
                        crate::framework::qingcheng::flame::C100
                    } else {
                        Rgba::TRANSPARENT
                    };

                    renderer.draw_rounded_rect(
                        tab_rect.x + 2.0,
                        tab_rect.y + 2.0,
                        tab_rect.w - 4.0,
                        tab_rect.h - 4.0,
                        6.0,
                        bg_color.with_alpha(opacity).to_array(),
                    );
                }
                _ => {
                    // Line 类型：hover 时显示轻微背景
                    if is_hovered && !is_active {
                        renderer.draw_rounded_rect(
                            tab_rect.x + 8.0,
                            tab_rect.y + 4.0,
                            tab_rect.w - 16.0,
                            tab_rect.h - 8.0,
                            6.0,
                            crate::framework::qingcheng::neutral::C100
                                .with_alpha(opacity * 0.5)
                                .to_array(),
                        );
                    }
                }
            }

            // Tab 文字
            let text_color = match self.tabs_type {
                TabsType::Pill | TabsType::Button => {
                    if is_active {
                        Rgba::WHITE
                    } else if tab.disabled {
                        crate::framework::qingcheng::neutral::C400
                    } else {
                        crate::framework::qingcheng::neutral::C600
                    }
                }
                _ => {
                    if is_active {
                        crate::framework::qingcheng::flame::C500
                    } else if tab.disabled {
                        crate::framework::qingcheng::neutral::C400
                    } else {
                        crate::framework::qingcheng::neutral::C600
                    }
                }
            };

            let tab_text_style = RenderTextStyle {
                size: 14.0,
                color: text_color.with_alpha(opacity).to_array(),
                font_style: if is_active {
                    crate::text::FontStyle::Bold
                } else {
                    crate::text::FontStyle::Regular
                },
                shadow: None,
                outline: None,
                letter_spacing: 0.0,
                line_height: 1.0,
                underline: false,
                underline_color: [0.0, 0.0, 0.0, 0.0],
                glow: None,
                gradient: None,
            };

            // 测量文字宽度并居中显示
            let (tw, th) = renderer.text_renderer.measure_text(
                &tab.label,
                14.0,
                "",
                tab_text_style.font_style,
                0.0,
            );
            let tx = tab_rect.x + (tab_rect.w - tw) / 2.0;
            let ty = tab_rect.y + (tab_rect.h - th) / 2.0;

            renderer.draw_text(&tab.label, tx, ty, &tab_text_style);

            // Badge
            if let Some(ref badge) = tab.badge {
                let badge_x = tab_rect.x + tab_rect.w - 12.0;
                let badge_y = tab_rect.y + 8.0;

                renderer.draw_circle(
                    badge_x,
                    badge_y,
                    6.0,
                    crate::framework::qingcheng::semantic::ERROR
                        .with_alpha(opacity)
                        .to_array(),
                );

                let badge_style = RenderTextStyle {
                    size: 10.0,
                    color: Rgba::WHITE.with_alpha(opacity).to_array(),
                    font_style: crate::text::FontStyle::Bold,
                    shadow: None,
                    outline: None,
                    letter_spacing: 0.0,
                    line_height: 1.0,
                    underline: false,
                    underline_color: [0.0, 0.0, 0.0, 0.0],
                    glow: None,
                    gradient: None,
                };
                let (bw, _bh) = renderer.text_renderer.measure_text(
                    badge,
                    10.0,
                    "",
                    crate::text::FontStyle::Bold,
                    0.0,
                );
                renderer.draw_text(badge, badge_x - bw / 2.0, badge_y - 3.0, &badge_style);
            }
        }

        // 指示器（Line 类型）- 平滑动画
        if self.tabs_type == TabsType::Line {
            let indicator_width = self.indicator_width;
            let indicator_x = self.indicator_x;

            // 主指示器线 - 使用动画插值的位置
            renderer.draw_rounded_rect(
                indicator_x,
                rect.y + self.tab_height - 3.0,
                indicator_width,
                3.0,
                1.5,
                crate::framework::qingcheng::flame::C500
                    .with_alpha(opacity)
                    .to_array(),
            );

            // 指示器发光效果
            let glow_color = crate::framework::qingcheng::flame::C500
                .with_alpha(opacity * 0.3)
                .to_array();
            renderer.draw_rounded_rect(
                indicator_x,
                rect.y + self.tab_height - 4.0,
                indicator_width,
                5.0,
                2.5,
                glow_color,
            );
        }

        // 分隔线
        if self.tabs_type == TabsType::Line || self.tabs_type == TabsType::Card {
            let line_y = if self.position == TabsPosition::Top {
                rect.y + self.tab_height
            } else {
                rect.y + rect.h - self.tab_height - 1.0
            };

            renderer.draw_rect(
                rect.x,
                line_y,
                rect.w,
                1.0,
                crate::framework::qingcheng::neutral::C200
                    .with_alpha(opacity * 0.5)
                    .to_array(),
            );
        }

        // 渲染当前激活的子组件（内容区）
        if let Some(child) = self.children.get(self.active_index) {
            child.render(renderer);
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

impl Interactive for Tabs {
    fn is_hovered(&self) -> bool {
        self.hovered
    }

    fn is_pressed(&self) -> bool {
        false
    }

    fn is_focused(&self) -> bool {
        false
    }

    fn on_hover(&mut self, hovered: bool) {
        self.hovered = hovered;
    }
}
