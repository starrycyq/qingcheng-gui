//! ListView——动态垂直列表容器
//!
//! 应用场景：待办列表、动态表单、日志流等"行数不定"的 UI。
//! 子组件（行）通过 request_add_child / request_remove_child 动态增删
//!（见 child_ops），框架下一帧处理请求后 ListView 自动按行堆叠。
//!
//! # 用法
//! ```rust,no_run
//! use qingcheng_gui::prelude::*;
//! use qingcheng_gui::child_ops::{request_add_child, request_remove_child};
//!
//! let mut list = ListView::new("todo_list").with_row_height(48.0);
//! list.add_row(Box::new(Container::new("row_0")));
//! // 动态加行（事件回调里调用）
//! request_add_child("todo_list".to_string(), Box::new(Container::new("row_1")));
//! // 动态删行
//! request_remove_child("todo_list".to_string(), "row_1".to_string());
//! ```
//!
//! # 契约
//! - 子组件按行堆叠：y = i × row_height，宽 = ListView 宽
//! - size_hint：宽 0（auto，由 ScrollContainer 拉伸填满）、高 = 行数 × row_height
//! - 事件：MouseDown 按 y 定位行，冒泡转发给该行（行内控件正常响应）
//! - update：转发广播事件（键盘/IME 到达行内 Input）

use crate::framework::{
    Action, Component, ComponentBase, Event, Layout, Rect, Rgba, Size, Style,
};
use crate::renderer::Renderer;

/// 动态垂直列表容器
pub struct ListView {
    pub base: ComponentBase,
    /// 行高（所有行统一）
    row_height: f32,
    children: Vec<Box<dyn Component>>,
}

impl ListView {
    pub fn new(id: &str) -> Self {
        use crate::framework::qingcheng;
        let mut base = ComponentBase::new(id);
        base.style = Style::default()
            .background(Rgba::TRANSPARENT)
            .foreground(qingcheng::light::TEXT_PRIMARY);
        Self {
            base,
            row_height: 44.0,
            children: Vec::new(),
        }
    }

    /// 设置行高
    pub fn with_row_height(mut self, h: f32) -> Self {
        self.row_height = h.max(1.0);
        self
    }

    /// 添加一行（初始构建时调用；运行时用 request_add_child）
    pub fn add_row(&mut self, row: Box<dyn Component>) {
        self.children.push(row);
    }

    /// 按行堆叠定位子组件：y = i × row_height，宽 = ListView 宽
    pub fn apply_layout(&mut self) {
        let rect = self.base.rect;
        for (i, child) in self.children.iter_mut().enumerate() {
            let row_rect = Rect::new(
                rect.x,
                rect.y + i as f32 * self.row_height,
                rect.w,
                self.row_height,
            );
            child.set_rect(row_rect);
            child.set_relative_rect(Rect::new(
                0.0,
                i as f32 * self.row_height,
                rect.w,
                self.row_height,
            ));
        }
    }
}

impl Component for ListView {
    fn id(&self) -> &str {
        &self.base.id
    }
    fn rect(&self) -> Rect {
        self.base.rect
    }
    fn set_rect(&mut self, rect: Rect) {
        self.base.rect = rect;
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
        // 宽 0 = auto（ScrollContainer 拉伸填满视口宽）；
        // 高 = 行数 × 行高（ScrollContainer 据此算滚动范围）
        Size::new(0.0, self.children.len() as f32 * self.row_height)
    }
    fn update(&mut self, dt: f32, events: &[Event]) -> Vec<Action> {
        // 广播事件（键盘/IME）转发给所有行
        let mut actions = Vec::new();
        for child in self.children.iter_mut() {
            actions.extend(child.update(dt, events));
        }
        actions
    }
    fn render(&self, renderer: &mut Renderer) {
        for child in &self.children {
            child.render(renderer);
        }
    }
    fn children(&self) -> Option<&[Box<dyn Component>]> {
        Some(&self.children)
    }
    fn children_mut(&mut self) -> Option<&mut Vec<Box<dyn Component>>> {
        Some(&mut self.children)
    }

    /// 子组件增删后重新按行堆叠（child_ops 路径——request_add_child
    /// 直接 push children，不走 add_row，必须在此重放布局）
    fn on_children_changed(&mut self) {
        self.apply_layout();
    }

    /// 鼠标事件：按 y 定位行，冒泡转发
    fn handle_event(&mut self, event: &Event) -> crate::framework::EventResult {
        use crate::framework::EventResult;
        let Event::MouseDown { x, y, .. } = event else {
            return EventResult::none();
        };
        let rect = self.base.rect;
        if !rect.contains(*x, *y) {
            return EventResult::none();
        }
        let i = ((y - rect.y) / self.row_height).floor() as usize;
        if let Some(child) = self.children.get_mut(i) {
            return child.handle_event_bubbling(event);
        }
        EventResult::none()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framework::Component;

    fn make_row(id: &str) -> Box<dyn Component> {
        Box::new(crate::ui::widgets::Container::new(id))
    }

    #[test]
    fn test_list_view_row_stacking() {
        let mut list = ListView::new("lv").with_row_height(48.0);
        list.add_row(make_row("r0"));
        list.add_row(make_row("r1"));
        list.set_rect(Rect::new(10.0, 20.0, 300.0, 400.0));

        // 行堆叠：r0 在 y=20，r1 在 y=68
        let rows = list.children().unwrap(); assert_eq!(rows[0].rect().y, 20.0);
        assert_eq!(rows[1].rect().y, 68.0);
        assert_eq!(rows[0].rect().h, 48.0);
    }

    #[test]
    fn test_list_view_size_hint() {
        let mut list = ListView::new("lv").with_row_height(44.0);
        list.add_row(make_row("r0"));
        list.add_row(make_row("r1"));
        list.add_row(make_row("r2"));
        let hint = list.size_hint();
        assert_eq!(hint.width, 0.0); // auto
        assert_eq!(hint.height, 132.0); // 3 × 44
    }
}

