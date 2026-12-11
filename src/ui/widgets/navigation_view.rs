//! NavigationView——页面切换容器（侧边栏导航场景）
//!
//! 应用场景：多页应用（待办/提醒/速记/设置），侧边栏点击切换主内容区。
//! 替代手写 PageStack 样板（15 个 trait 方法）。
//!
//! # 用法
//! ```rust,no_run
//! use qingcheng_gui::prelude::*;
//!
//! let mut nav = NavigationView::new("main_nav");
//! nav.add_page(Box::new(Container::new("page_todo")));
//! nav.add_page(Box::new(Container::new("page_remind")));
//! // 侧边栏点击时：
//! nav.select_page(1);
//! ```
//!
//! # 契约
//! - 只渲染/更新/分发事件给当前激活页（其余页不响应，节省开销）
//! - set_rect 转发给激活页（页面 rect 由 NavigationView 管理）
//! - 页面切换后激活页 rect 已初始化（set_rect 时即转发）
//!
//! ★ 注意：页面**不在 children 里**——`find_component` 进不了页面内部。
//! 侧边栏切换用共享索引（`Arc<Mutex<usize>>`），每帧同步
//! `nav.select_page(*index.lock().unwrap())`；页面内部控件的事件由
//! NavigationView 的 handle_event/update 转发给激活页（已内置）。

use crate::framework::{Action, Component, ComponentBase, Event, Layout, Rect, Size, Style};
use crate::renderer::Renderer;

/// 页面切换容器
pub struct NavigationView {
    pub base: ComponentBase,
    pages: Vec<Box<dyn Component>>,
    active: usize,
}

impl NavigationView {
    pub fn new(id: &str) -> Self {
        let mut base = ComponentBase::new(id);
        base.style = Style::default();
        Self {
            base,
            pages: Vec::new(),
            active: 0,
        }
    }

    /// 添加页面（初始构建时调用）
    pub fn add_page(&mut self, page: Box<dyn Component>) {
        self.pages.push(page);
    }

    /// 切换到指定页（侧边栏点击回调里调用）
    pub fn select_page(&mut self, index: usize) {
        if index < self.pages.len() {
            // 同页也要校正 rect：初始 select_page(0) 时页面往往还没拿到尺寸
            self.active = index;
            if let Some(page) = self.pages.get_mut(self.active) {
                page.set_rect(self.base.rect);
            }
        }
    }

    /// 当前激活页索引
    pub fn active_index(&self) -> usize {
        self.active
    }
}

impl Component for NavigationView {
    fn id(&self) -> &str {
        &self.base.id
    }
    fn rect(&self) -> Rect {
        self.base.rect
    }
    fn set_rect(&mut self, rect: Rect) {
        self.base.rect = rect;
        // 页面 rect 由 NavigationView 管理——转发给激活页
        if let Some(page) = self.pages.get_mut(self.active) {
            page.set_rect(rect);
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
        // 页面 rect 由 NavigationView 管理，必须跟随移动，否则滚动后页面错位
        if let Some(page) = self.pages.get_mut(self.active) {
            page.update_absolute_rect(self.base.rect.x, self.base.rect.y);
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
    fn size_hint(&self) -> Size {
        Size::new(0.0, 0.0)
    }
    fn update(&mut self, dt: f32, events: &[Event]) -> Vec<Action> {
        // 冒泡分发时激活页已通过 handle_event_bubbling 处理过事件
        if self.base.in_bubble {
            return Vec::new();
        }
        // 只更新激活页（事件/动画路由）
        if let Some(page) = self.pages.get_mut(self.active) {
            page.update(dt, events)
        } else {
            Vec::new()
        }
    }
    fn render(&self, renderer: &mut Renderer) {
        if let Some(page) = self.pages.get(self.active) {
            page.render(renderer);
        }
    }

    fn handle_event_bubbling(&mut self, event: &Event) -> crate::framework::EventResult {
        // 页面不在 children 里，默认冒泡进不去，必须显式转发给激活页。
        // 之前同时实现 handle_event + update 转发，导致页面收到两遍事件。
        if let Some(page) = self.pages.get_mut(self.active) {
            if page.is_visible() && page.hit_test_for_event(event) {
                return page.handle_event_bubbling(event);
            }
        }
        crate::framework::EventResult::none()
    }

    fn children(&self) -> Option<&[Box<dyn Component>]> {
        // 只暴露激活页：主题传播/动画检测/find 能找到页面内部
        if self.active < self.pages.len() {
            Some(std::slice::from_ref(&self.pages[self.active]))
        } else {
            Some(&[])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framework::Component;

    fn make_page(id: &str) -> Box<dyn Component> {
        Box::new(crate::ui::widgets::Container::new(id))
    }

    #[test]
    fn test_navigation_view_page_switch() {
        let mut nav = NavigationView::new("nv");
        nav.add_page(make_page("p0"));
        nav.add_page(make_page("p1"));
        assert_eq!(nav.active_index(), 0);

        nav.set_rect(Rect::new(0.0, 0.0, 500.0, 400.0));
        // 激活页收到 rect
        assert_eq!(nav.pages[0].rect().w, 500.0);

        nav.select_page(1);
        assert_eq!(nav.active_index(), 1);
        // 切换后激活页收到 rect
        assert_eq!(nav.pages[1].rect().w, 500.0);
    }

    #[test]
    fn test_navigation_view_out_of_range() {
        let mut nav = NavigationView::new("nv");
        nav.add_page(make_page("p0"));
        nav.select_page(5); // 越界不 panic
        assert_eq!(nav.active_index(), 0);
    }
}
