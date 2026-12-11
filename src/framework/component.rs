use super::{Action, Animation, Event, EventResult, Layout, Rect, Size, Style};
use crate::renderer::Renderer;

pub trait Component {
    fn id(&self) -> &str;
    fn rect(&self) -> Rect;
    fn set_rect(&mut self, rect: Rect);

    fn relative_rect(&self) -> Rect;
    fn set_relative_rect(&mut self, rect: Rect);
    fn update_absolute_rect(&mut self, parent_x: f32, parent_y: f32);

    #[allow(dead_code)]
    fn style(&self) -> &Style;
    #[allow(dead_code)]
    fn set_style(&mut self, style: Style);

    #[allow(dead_code)]
    fn layout(&self) -> &Layout;
    fn set_layout(&mut self, layout: Layout);

    fn size_hint(&self) -> Size;

    /// 设置文本（仅文本类组件覆盖；默认不做事）
    /// 动态改文本用：外部通过 find_component_mut(id) 拿到 dyn 引用后调用。
    fn set_text(&mut self, _text: &str) {}

    /// 设置输入框值（仅 Input 覆盖；默认不做事）
    /// 动态改输入值用（'static 回调清空输入框等场景）。
    fn set_value(&mut self, _value: &str) {}

    /// IME 候选窗应锚定的光标矩形（逻辑坐标）。文本类组件覆盖。
    /// 返回 None 表示当前没有可跟随的光标（未聚焦、非文本组件）。
    fn ime_caret_rect(&self) -> Option<Rect> {
        None
    }

    /// 更新：动画 + 广播事件处理。默认 no-op——自定义组件按需覆盖。
    /// 需要接收键盘/IME 事件的组件必须覆盖并转发给子组件（见 dispatch 契约）。
    fn update(&mut self, _dt: f32, _events: &[Event]) -> Vec<Action> {
        Vec::new()
    }

    /// 渲染。默认 no-op——自定义组件按需覆盖（自绘组件必须覆盖）。
    fn render(&self, _renderer: &mut Renderer) {}

    /// 调试渲染：绘制组件边界框和调试信息
    fn debug_render(&self, renderer: &mut Renderer, depth: u32) {
        let rect = self.rect();
        // 根据组件类型选择颜色
        let type_name = std::any::type_name::<Self>();
        let color = if type_name.contains("Container") {
            [0.2, 0.6, 1.0, 1.0] // 蓝色 - 容器
        } else if type_name.contains("Button") {
            [0.3, 0.8, 0.4, 1.0] // 绿色 - 按钮
        } else if type_name.contains("Label") {
            [0.9, 0.7, 0.2, 1.0] // 黄色 - 标签
        } else if type_name.contains("Tabs") {
            [0.9, 0.3, 0.6, 1.0] // 粉色 - Tabs
        } else if type_name.contains("Input") || type_name.contains("Select") {
            [0.6, 0.5, 0.8, 1.0] // 紫色 - 输入框
        } else if type_name.contains("Scroll") {
            [0.5, 0.8, 0.7, 1.0] // 青色 - 滚动容器
        } else {
            [0.8, 0.8, 0.8, 1.0] // 灰色 - 其他
        };

        renderer.draw_debug_rect(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            color,
            Some(self.id()),
            depth,
        );
    }

    /// 处理单个事件，返回事件处理结果（支持冒泡控制）
    fn handle_event(&mut self, _event: &Event) -> EventResult {
        EventResult::none()
    }

    /// 处理事件并支持冒泡：先 hit-test 子组件，再处理自己
    /// MouseDown/MouseUp 通过此方法精确分发，避免广播给无关组件
    ///
    /// ★ hit-test 覆盖契约（踩坑总结）：子组件按"后添加在上"逆序检测，
    /// 第一个 rect 命中的子组件消费事件——**宽组件会盖住旁边的小组件**
    ///（如宽 Input 盖住并排的 Select，点击全落在 Input 上）。
    /// 并排交互控件必须显式设固定宽度防重叠。
    fn handle_event_bubbling(&mut self, event: &Event) -> EventResult {
        let mut result = EventResult::none();

        // 1. 先尝试分发给子组件（从顶层开始，即后添加的先处理）
        if let Some(children) = self.children_mut() {
            for child in children.iter_mut().rev() {
                // 不可见子组件跳过（隐藏的行不应收到事件）
                if !child.is_visible() {
                    continue;
                }
                if child.hit_test_for_event(event) {
                    let child_result = child.handle_event_bubbling(event);
                    result.actions.extend(child_result.actions);
                    if child_result.stop_bubble {
                        return result;
                    }
                }
            }
        }

        // 2. 自己处理事件
        let self_result = self.handle_event(event);
        result.actions.extend(self_result.actions);

        // 3. 如果未阻止默认行为，调用 update 进行状态更新
        // 设置 in_bubble 标志，让容器在 update 中跳过子组件传播
        // （子组件已通过 handle_event_bubbling 递归收到事件，避免重复分发）
        if !result.prevent_default {
            self.set_in_bubble(true);
            let actions = self.update(0.0, std::slice::from_ref(event));
            self.set_in_bubble(false);
            result.actions.extend(actions);
        }

        result
    }

    /// 设置冒泡标志：容器在 update 中检查此标志跳过子组件传播
    fn set_in_bubble(&mut self, _: bool) {}

    /// 判断事件是否应该由该组件处理（用于 hit-test）
    fn hit_test_for_event(&self, event: &Event) -> bool {
        match event.position() {
            Some(pos) => self.hit_test(pos),
            None => true, // 非位置事件（如键盘事件）默认传递给所有组件
        }
    }

    fn hit_test(&self, pos: (f32, f32)) -> bool {
        self.rect().contains(pos.0, pos.1)
    }

    /// 检查组件或其子组件是否有活跃动画
    ///
    /// ★ 重绘驱动（踩坑总结）：App 在 about_to_wait 里检查此方法决定是否
    /// request_redraw——返回 true 保持 60fps 重绘，false 时空闲降帧。
    /// **需要持续刷新的组件（倒计时、闪烁光标、加载动画）必须在活跃时返回 true**，
    /// 否则画面冻结（秒数不动）。静态组件返回 false 即可。
    fn has_active_animations(&self) -> bool {
        false
    }

    #[allow(unused)]
    fn is_enabled(&self) -> bool {
        true
    }
    #[allow(unused)]
    fn set_enabled(&mut self, _enabled: bool) {}

    /// 是否参与 Tab 焦点循环（只有可交互组件返回 true）
    fn is_focusable(&self) -> bool {
        false
    }

    /// 接收/失去焦点。框架在 Tab 切换、点击请求焦点时调用；
    /// 组件必须把该状态反映到自身的 focused 字段，键盘事件才会生效。
    fn set_focused(&mut self, _focused: bool) {}

    /// 获取 ComponentBase 的可变引用（用于主题传播等）
    #[allow(unused)]
    fn base_mut(&mut self) -> &mut ComponentBase {
        // 默认实现：子组件需覆盖此方法返回 &mut self.base
        // 无法安全实现时返回空，不传播主题
        unimplemented!("base_mut not implemented for this component")
    }

    #[allow(unused)]
    fn is_visible(&self) -> bool {
        true
    }
    #[allow(unused)]
    fn set_visible(&mut self, _visible: bool) {}

    #[allow(unused)]
    fn children(&self) -> Option<&[Box<dyn Component>]> {
        None
    }
    #[allow(unused)]
    fn children_mut(&mut self) -> Option<&mut Vec<Box<dyn Component>>> {
        None
    }

    #[allow(unused)]
    fn add_child(&mut self, _child: Box<dyn Component>) {}
    #[allow(unused)]
    fn remove_child(&mut self, _id: &str) -> Option<Box<dyn Component>> {
        None
    }

    /// 递归删除后代组件（搜索整棵子树）。默认非递归——容器覆盖为递归。
    /// 比 remove_child 宽容：不用管组件在树的哪一层。
    fn remove_descendant(&mut self, _id: &str) -> Option<Box<dyn Component>> {
        self.remove_child(_id)
    }

    /// 子组件增删后调用（request_add_child/request_remove_child 处理后）。
    /// 容器组件覆盖此方法重新应用布局——否则动态加的行 rect 恒 (0,0,0,0)
    ///（不可见/不可点）。默认 no-op。
    fn on_children_changed(&mut self) {}

    /// 滚动到指定子组件（仅滚动容器有效）
    fn scroll_to_child(&mut self, _child_id: &str) -> bool {
        false
    }

    /// 当前滚动偏移（仅滚动容器有效；默认 (0, 0)）
    fn scroll_offset(&self) -> (f32, f32) {
        (0.0, 0.0)
    }

    /// 递归传播视口高度到所有子组件（用于下拉菜单等边界检测）
    fn set_viewport_height(&mut self, height: f32) {
        if let Some(children) = self.children_mut() {
            for child in children.iter_mut() {
                child.set_viewport_height(height);
            }
        }
    }
}

pub trait Interactive: Component {
    #[allow(dead_code)]
    fn is_hovered(&self) -> bool;
    #[allow(dead_code)]
    fn is_pressed(&self) -> bool;
    #[allow(dead_code)]
    fn is_focused(&self) -> bool;

    #[allow(unused)]
    fn on_hover(&mut self, _hovered: bool) {}
    #[allow(unused)]
    fn on_press(&mut self, _pressed: bool) {}
    #[allow(unused)]
    fn on_focus(&mut self, _focused: bool) {}
    #[allow(unused)]
    fn on_click(&mut self) -> Vec<Action> {
        Vec::new()
    }
}

pub trait Stateful<T: Clone>: Component {
    #[allow(dead_code)]
    fn state(&self) -> &T;
    #[allow(dead_code)]
    fn set_state(&mut self, state: T);
    #[allow(unused)]
    fn on_state_changed(&mut self, _old: &T, _new: &T) -> Vec<Action> {
        Vec::new()
    }
}

pub struct ComponentBase {
    pub id: String,
    pub rect: Rect,          // 绝对屏幕坐标
    pub relative_rect: Rect, // 相对于父容器的坐标
    pub style: Style,
    pub layout: Layout,
    pub size: Size,
    pub enabled: bool,
    pub visible: bool,
    pub opacity: Animation,
    pub scale: Animation,
    pub viewport_height: f32, // 窗口视口高度（用于下拉菜单等边界检测）
    /// 冒泡标志：handle_event_bubbling 调用 update 时设为 true，
    /// 容器检查此标志跳过子组件传播，避免事件重复分发
    pub in_bubble: bool,
    /// 当前主题模式（运行时切换）
    pub theme: crate::framework::qingcheng::Theme,
}

impl ComponentBase {
    pub fn new(id: &str) -> Self {
        Self {
            id: id.to_string(),
            rect: Rect::default(),
            relative_rect: Rect::default(),
            style: Style::default(),
            layout: Layout::default(),
            size: Size::default(),
            enabled: true,
            visible: true,
            opacity: Animation::new(1.0),
            scale: Animation::new(1.0),
            viewport_height: 0.0,
            in_bubble: false,
            theme: crate::framework::qingcheng::Theme::Light,
        }
    }

    #[allow(dead_code)]
    pub fn with_rect(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.relative_rect = Rect::new(x, y, w, h);
        self.rect = Rect::new(x, y, w, h);
        // 同时更新 size_hint 使用的 size
        if w > 0.0 || h > 0.0 {
            self.size = Size::new(w, h);
        }
        self
    }

    #[allow(dead_code)]
    pub fn with_style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    #[allow(dead_code)]
    pub fn with_layout(mut self, layout: Layout) -> Self {
        self.layout = layout;
        self
    }

    pub fn with_size(mut self, width: f32, height: f32) -> Self {
        self.size = Size::new(width, height);
        self
    }

    pub fn update_animations(&mut self, dt: f32) {
        self.opacity.update(dt);
        self.scale.update(dt);
    }

    pub fn effective_opacity(&self) -> f32 {
        self.style.opacity * self.opacity.value()
    }

    pub fn effective_rect(&self) -> Rect {
        let s = self.scale.value();
        let w = self.rect.w * s;
        let h = self.rect.h * s;
        let x = self.rect.x + (self.rect.w - w) / 2.0;
        let y = self.rect.y + (self.rect.h - h) / 2.0;
        Rect::new(x, y, w, h)
    }

    pub fn hit_test(&self, pos: (f32, f32)) -> bool {
        self.rect.contains(pos.0, pos.1)
    }

    // 更新绝对坐标（基于父容器的位置）
    #[allow(dead_code)]
    pub fn update_absolute_rect(&mut self, parent_x: f32, parent_y: f32) {
        self.rect.x = parent_x + self.relative_rect.x;
        self.rect.y = parent_y + self.relative_rect.y;
        self.rect.w = self.relative_rect.w;
        self.rect.h = self.relative_rect.h;
    }
}

impl Default for ComponentBase {
    fn default() -> Self {
        Self::new("")
    }
}

pub struct ComponentTree {
    root: Option<Box<dyn Component>>,
    focus_order: Vec<String>,
    focused_index: Option<usize>,
}

impl ComponentTree {
    pub fn new() -> Self {
        Self {
            root: None,
            focus_order: Vec::new(),
            focused_index: None,
        }
    }

    pub fn set_root(&mut self, root: Box<dyn Component>) {
        self.root = Some(root);
        self.rebuild_focus_order();
    }

    /// 只读访问根组件（用于光标检测等）
    pub fn root(&self) -> Option<&dyn Component> {
        self.root.as_ref().map(|r| r.as_ref())
    }

    /// 递归传播主题到所有组件
    pub fn propagate_theme(&mut self, theme: crate::framework::qingcheng::Theme) {
        if let Some(root) = self.root.as_mut() {
            Self::propagate_theme_recursive(root.as_mut(), theme);
        }
    }

    fn propagate_theme_recursive(
        comp: &mut dyn Component,
        theme: crate::framework::qingcheng::Theme,
    ) {
        comp.base_mut().theme = theme;
        if let Some(children) = comp.children_mut() {
            for child in children.iter_mut() {
                Self::propagate_theme_recursive(child.as_mut(), theme);
            }
        }
    }

    /// 通过冒泡机制分发事件到组件树
    pub fn dispatch_event(&mut self, event: &Event) -> Vec<Action> {
        if let Some(root) = self.root.as_mut() {
            Self::dispatch_event_static(root.as_mut(), event)
        } else {
            Vec::new()
        }
    }

    /// 执行布局计算：递归更新所有组件的绝对坐标
    /// 应在窗口大小变化或组件树结构变化后调用
    #[allow(dead_code)]
    pub fn perform_layout(&mut self) {
        if let Some(root) = &mut self.root {
            Self::update_layout_recursive(root.as_mut());
        }
    }

    /// 递归更新组件树的布局
    #[allow(dead_code)]
    fn update_layout_recursive(component: &mut dyn Component) {
        let rect = component.rect();
        if let Some(children) = component.children_mut() {
            for child in children.iter_mut() {
                child.update_absolute_rect(rect.x, rect.y);
                Self::update_layout_recursive(child.as_mut());
            }
        }
    }

    /// 调整根容器大小（响应窗口 resize）
    pub fn resize_root(&mut self, width: f32, height: f32) {
        if let Some(root) = &mut self.root {
            let new_rect = Rect::new(0.0, 0.0, width, height);
            root.set_rect(new_rect);
        }
    }

    /// 主更新方法：处理动画和事件分发
    pub fn update(&mut self, dt: f32, events: &[Event]) -> Vec<Action> {
        let mut actions = Vec::new();

        // 1. 更新所有组件的动画（每帧一次，不依赖事件）
        if let Some(root) = &mut self.root {
            actions.extend(root.update(dt, &[]));
        }

        // 2. 处理事件分发
        for event in events {
            if let Some(root) = &mut self.root {
                let event_actions = Self::dispatch_event_static(root.as_mut(), event);
                actions.extend(event_actions);
            }
        }

        actions
    }

    /// 事件分发策略：
    /// - MouseMove：广播给所有组件（hover 检测需要每个组件都收到）
    /// - MouseDown/MouseUp：hit-test 精确分发 + 冒泡（只发给目标路径上的组件）
    /// - MouseScroll：广播（滚动容器可能在树的任意位置）
    /// - 键盘/IME/其他：广播
    fn dispatch_event_static(root: &mut dyn Component, event: &Event) -> Vec<Action> {
        match event {
            // 鼠标按下/抬起：hit-test 找到目标，沿路径冒泡
            Event::MouseDown { .. } | Event::MouseUp { .. } => {
                let result = root.handle_event_bubbling(event);
                result.actions
            }
            // 其他事件（MouseMove/MouseScroll/键盘/IME）：广播给整棵树
            // MouseMove 必须广播——所有组件都需要更新 hover 状态
            //
            // ★ 自定义组件契约（踩坑总结）：广播事件走 `update`——
            // 自定义组件必须实现 update 并把事件转发给子组件
            //（`actions.extend(child.update(dt, events))`），
            // 否则子组件（Input/Button 等）永远收不到键盘/IME 事件。
            // 只实现 render 不实现 update = 画面正常但交互全废。
            _ => root.update(0.0, std::slice::from_ref(event)),
        }
    }

    /// 检查组件树中是否有活跃动画
    pub fn has_active_animations(&self) -> bool {
        if let Some(root) = &self.root {
            Self::check_active_animations_recursive(root.as_ref())
        } else {
            false
        }
    }

    fn check_active_animations_recursive(component: &dyn Component) -> bool {
        if component.has_active_animations() {
            return true;
        }
        if let Some(children) = component.children() {
            for child in children {
                if Self::check_active_animations_recursive(child.as_ref()) {
                    return true;
                }
            }
        }
        false
    }

    pub fn render(&self, renderer: &mut Renderer) {
        if let Some(root) = &self.root {
            root.render(renderer);
        }
    }

    /// 调试渲染：绘制所有组件的边界框
    pub fn debug_render(&self, renderer: &mut Renderer, depth: u32) {
        if let Some(root) = &self.root {
            root.debug_render(renderer, depth);
        }
    }

    #[allow(dead_code)]
    pub fn print_positions(&self) {
        fn print_recursive(component: &dyn Component, depth: usize) {
            let indent = "  ".repeat(depth);
            let rect = component.rect();
            let rel = component.relative_rect();
            println!(
                "{}{}: abs=({:.1},{:.1},{:.1},{:.1}) rel=({:.1},{:.1},{:.1},{:.1})",
                indent,
                component.id(),
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                rel.x,
                rel.y,
                rel.w,
                rel.h,
            );
            if let Some(children) = component.children() {
                for child in children {
                    print_recursive(child.as_ref(), depth + 1);
                }
            }
        }
        if let Some(root) = &self.root {
            print_recursive(root.as_ref(), 0);
        }
    }

    #[allow(dead_code)]
    pub fn find_component(&self, id: &str) -> Option<&dyn Component> {
        self.root
            .as_ref()
            .and_then(|r| Self::find_in(r.as_ref(), id))
    }

    #[allow(dead_code)]
    pub fn find_component_mut(&mut self, id: &str) -> Option<&mut dyn Component> {
        self.root
            .as_mut()
            .and_then(|r| Self::find_in_mut(r.as_mut(), id))
    }

    #[allow(dead_code)]
    fn find_in<'a>(component: &'a dyn Component, id: &str) -> Option<&'a dyn Component> {
        if component.id() == id {
            return Some(component);
        }
        if let Some(children) = component.children() {
            for child in children {
                if let Some(found) = Self::find_in(child.as_ref(), id) {
                    return Some(found);
                }
            }
        }
        None
    }

    #[allow(dead_code)]
    fn find_in_mut<'a>(
        component: &'a mut dyn Component,
        id: &str,
    ) -> Option<&'a mut dyn Component> {
        if component.id() == id {
            return Some(component);
        }
        if let Some(children) = component.children_mut() {
            for child in children.iter_mut() {
                if let Some(found) = Self::find_in_mut(child.as_mut(), id) {
                    return Some(found);
                }
            }
        }
        None
    }

    /// 一次性遍历组件树，更新所有侧边栏导航项的激活样式。
    /// 替代多次 find_component_mut 调用，将 27 次树遍历降为 1 次。
    pub fn rebuild_focus_order(&mut self) {
        let previous = self.focused_id().map(|s| s.to_string());
        self.focus_order.clear();
        if let Some(root) = &self.root {
            Self::collect_focusable(root.as_ref(), &mut self.focus_order);
        }
        // 保留原焦点：组件还在序里就沿用，不在则清空索引
        self.focused_index = previous.and_then(|id| self.focus_order.iter().position(|s| *s == id));
    }

    /// 子组件增删后递归刷新布局：子级先重排，父级再按新的内容尺寸刷新
    /// （外层 ScrollContainer 必须重算滚动范围，否则新行永远滚不到）。
    pub fn refresh_layout(&mut self) {
        if let Some(root) = &mut self.root {
            Self::refresh_layout_recursive(root.as_mut());
        }
    }

    fn refresh_layout_recursive(component: &mut dyn Component) {
        if let Some(children) = component.children_mut() {
            for child in children.iter_mut() {
                Self::refresh_layout_recursive(child.as_mut());
            }
        }
        component.on_children_changed();
    }

    fn collect_focusable(component: &dyn Component, order: &mut Vec<String>) {
        // 只收真正可交互的组件：容器/Label 不可聚焦，
        // 否则 Tab 会在几十个布局节点之间空转。
        if component.is_visible() && component.is_enabled() && component.is_focusable() {
            order.push(component.id().to_string());
        }
        if let Some(children) = component.children() {
            for child in children {
                Self::collect_focusable(child.as_ref(), order);
            }
        }
    }

    /// 清除焦点：当前焦点组件收到 FocusOut 语义。返回是否原本有焦点。
    /// 应用层在“点击空白处/非输入组件”时调用，避免旧输入框继续吞键盘与 IME。
    pub fn clear_focus(&mut self) -> bool {
        let Some(old_id) = self.focused_id().map(|s| s.to_string()) else {
            return false;
        };
        if let Some(root) = self.root.as_mut()
            && let Some(c) = Self::find_in_mut(root.as_mut(), &old_id)
        {
            c.set_focused(false);
        }
        self.focused_index = None;
        true
    }

    /// 把焦点交给指定组件：旧焦点收 FocusOut 语义（set_focused(false)），
    /// 新焦点收 FocusIn 语义（set_focused(true)）。返回是否成功。
    pub fn focus(&mut self, id: &str) -> bool {
        if self.focus_order.iter().all(|s| s != id) {
            self.rebuild_focus_order();
            if self.focus_order.iter().all(|s| s != id) {
                return false;
            }
        }
        let old = self.focused_id().map(|s| s.to_string());
        if old.as_deref() == Some(id) {
            return true;
        }
        if let Some(old_id) = old {
            let target = self
                .root
                .as_mut()
                .and_then(|r| Self::find_in_mut(r.as_mut(), &old_id));
            if let Some(c) = target {
                c.set_focused(false);
            }
        }
        let target = self
            .root
            .as_mut()
            .and_then(|r| Self::find_in_mut(r.as_mut(), id));
        match target {
            Some(c) => {
                c.set_focused(true);
                self.focused_index = self.focus_order.iter().position(|s| s == id);
                true
            }
            None => false,
        }
    }

    #[allow(clippy::match_like_matches_macro)]
    pub fn focus_next(&mut self) {
        if self.focus_order.is_empty() {
            self.rebuild_focus_order();
        }
        if self.focus_order.is_empty() {
            return;
        }
        let index = match self.focused_index {
            Some(i) => (i + 1) % self.focus_order.len(),
            _ => 0,
        };
        let id = self.focus_order[index].clone();
        self.focus(&id);
    }

    #[allow(clippy::match_like_matches_macro)]
    pub fn focus_prev(&mut self) {
        if self.focus_order.is_empty() {
            self.rebuild_focus_order();
        }
        if self.focus_order.is_empty() {
            return;
        }
        let len = self.focus_order.len();
        let index = match self.focused_index {
            Some(i) => (i + len - 1) % len,
            _ => len - 1,
        };
        let id = self.focus_order[index].clone();
        self.focus(&id);
    }

    /// 获取当前焦点组件的 ID
    pub fn focused_id(&self) -> Option<&str> {
        self.focused_index
            .and_then(|i| self.focus_order.get(i))
            .map(|s| s.as_str())
    }

    /// 当前焦点组件的光标矩形（供 IME 候选窗定位）；无焦点或非文本组件返回 None
    pub fn focused_ime_rect(&self) -> Option<Rect> {
        let id = self.focused_id()?.to_string();
        self.find_component(&id)?.ime_caret_rect()
    }
}

impl Default for ComponentTree {
    fn default() -> Self {
        Self::new()
    }
}

#[macro_export]
macro_rules! impl_component_base {
    ($ty:ty { $($body:tt)* }) => {
        impl $crate::framework::Component for $ty {
            fn id(&self) -> &str {
                &self.base.id
            }

            fn rect(&self) -> $crate::framework::Rect {
                self.base.rect
            }

            fn set_rect(&mut self, rect: $crate::framework::Rect) {
                self.base.rect = rect;
            }

            fn relative_rect(&self) -> $crate::framework::Rect {
                self.base.relative_rect
            }

            fn set_relative_rect(&mut self, rect: $crate::framework::Rect) {
                self.base.relative_rect = rect;
            }

            fn update_absolute_rect(&mut self, parent_x: f32, parent_y: f32) {
                self.base.rect.x = parent_x + self.base.relative_rect.x;
                self.base.rect.y = parent_y + self.base.relative_rect.y;
            }

            fn style(&self) -> &$crate::framework::Style {
                &self.base.style
            }

            fn set_style(&mut self, style: $crate::framework::Style) {
                self.base.style = style;
            }

            fn layout(&self) -> &$crate::framework::Layout {
                &self.base.layout
            }

            fn set_layout(&mut self, layout: $crate::framework::Layout) {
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

            fn set_viewport_height(&mut self, height: f32) {
                self.base.viewport_height = height;
            }

            fn set_in_bubble(&mut self, in_bubble: bool) {
                self.base.in_bubble = in_bubble;
            }

            fn base_mut(&mut self) -> &mut ComponentBase {
                &mut self.base
            }

            $($body)*
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framework::{Key, Modifiers, MouseButton};
    use crate::ui::widgets::{Button, Container, Label};

    // === 辅助函数 ===

    /// 构建测试树：root(Absolute 布局) 下有两个 Button
    fn make_tree_with_buttons() -> ComponentTree {
        let mut root = Container::new("root");
        root.base.rect = Rect::new(0.0, 0.0, 400.0, 300.0);
        root.base.layout = Layout::Absolute {
            x: 0.0,
            y: 0.0,
            w: 400.0,
            h: 300.0,
        };

        let btn1 = Button::new("btn1", "B1").with_rect(10.0, 10.0, 100.0, 40.0);
        let btn2 = Button::new("btn2", "B2").with_rect(120.0, 10.0, 100.0, 40.0);

        root.add_child(Box::new(btn1));
        root.add_child(Box::new(btn2));

        let mut tree = ComponentTree::new();
        tree.set_root(Box::new(root));
        tree
    }

    // === 构造与根组件 ===

    #[test]
    fn test_tree_new_empty() {
        let tree = ComponentTree::new();
        assert!(tree.root().is_none());
        assert!(tree.focused_id().is_none());
    }

    #[test]
    fn test_tree_default_is_empty() {
        let tree = ComponentTree::default();
        assert!(tree.root().is_none());
    }

    #[test]
    fn test_tree_set_root() {
        let tree = make_tree_with_buttons();
        assert!(tree.root().is_some());
        assert_eq!(tree.root().unwrap().id(), "root");
    }

    #[test]
    fn test_tree_resize_root() {
        let mut tree = make_tree_with_buttons();
        tree.resize_root(800.0, 600.0);
        let rect = tree.root().unwrap().rect();
        assert_eq!(rect.w, 800.0);
        assert_eq!(rect.h, 600.0);
    }

    // === 事件分发 ===

    #[test]
    fn test_dispatch_no_root_returns_empty() {
        let mut tree = ComponentTree::new();
        let event = Event::MouseMove { x: 10.0, y: 10.0 };
        let actions = tree.dispatch_event(&event);
        assert!(actions.is_empty());
    }

    #[test]
    fn test_dispatch_click_on_button_returns_clicked() {
        let mut tree = make_tree_with_buttons();

        // 在 btn1 内部 (10,10 → 110,50) 点击
        let events = [
            Event::MouseDown {
                x: 50.0,
                y: 30.0,
                button: MouseButton::Left,
            },
            Event::MouseUp {
                x: 50.0,
                y: 30.0,
                button: MouseButton::Left,
            },
        ];
        let actions = tree.update(0.0, &events);

        assert!(
            actions
                .iter()
                .any(|a| matches!(a, Action::Clicked { component_id } if component_id == "btn1")),
            "btn1 应产生 Clicked 动作"
        );
    }

    #[test]
    fn test_dispatch_click_outside_no_action() {
        let mut tree = make_tree_with_buttons();

        let events = [
            Event::MouseDown {
                x: 300.0,
                y: 200.0,
                button: MouseButton::Left,
            },
            Event::MouseUp {
                x: 300.0,
                y: 200.0,
                button: MouseButton::Left,
            },
        ];
        let actions = tree.update(0.0, &events);
        assert!(!actions.iter().any(|a| matches!(a, Action::Clicked { .. })));
    }

    #[test]
    fn test_dispatch_click_second_button_only() {
        let mut tree = make_tree_with_buttons();

        // 点击 btn2 (120,10 → 220,50)
        let events = [
            Event::MouseDown {
                x: 150.0,
                y: 30.0,
                button: MouseButton::Left,
            },
            Event::MouseUp {
                x: 150.0,
                y: 30.0,
                button: MouseButton::Left,
            },
        ];
        let actions = tree.update(0.0, &events);

        assert!(
            actions
                .iter()
                .any(|a| matches!(a, Action::Clicked { component_id } if component_id == "btn2"))
        );
        assert!(
            !actions
                .iter()
                .any(|a| matches!(a, Action::Clicked { component_id } if component_id == "btn1"))
        );
    }

    #[test]
    fn test_dispatch_keyboard_event_no_panic() {
        let mut tree = make_tree_with_buttons();
        let event = Event::KeyDown {
            key: Key::Enter,
            modifiers: Modifiers::default(),
        };
        let actions = tree.dispatch_event(&event);
        // 没有组件处理键盘事件
        assert!(actions.is_empty());
    }

    #[test]
    fn test_dispatch_multiple_events_in_one_update() {
        let mut tree = make_tree_with_buttons();

        // 先点击 btn1，再点击 btn2
        let events = [
            Event::MouseDown {
                x: 50.0,
                y: 30.0,
                button: MouseButton::Left,
            },
            Event::MouseUp {
                x: 50.0,
                y: 30.0,
                button: MouseButton::Left,
            },
            Event::MouseDown {
                x: 150.0,
                y: 30.0,
                button: MouseButton::Left,
            },
            Event::MouseUp {
                x: 150.0,
                y: 30.0,
                button: MouseButton::Left,
            },
        ];
        let actions = tree.update(0.0, &events);

        let click_ids: Vec<&str> = actions
            .iter()
            .filter_map(|a| match a {
                Action::Clicked { component_id } => Some(component_id.as_str()),
                _ => None,
            })
            .collect();
        assert!(click_ids.contains(&"btn1"));
        assert!(click_ids.contains(&"btn2"));
    }

    // === 焦点管理 ===

    #[test]
    fn test_focused_id_initially_none() {
        let tree = make_tree_with_buttons();
        assert!(tree.focused_id().is_none());
    }

    #[test]
    fn test_focus_next_cycles() {
        let mut tree = make_tree_with_buttons();
        // 焦点序只包含可聚焦组件（Button），容器 root 不参与
        tree.focus_next();
        assert_eq!(tree.focused_id(), Some("btn1"));

        tree.focus_next();
        assert_eq!(tree.focused_id(), Some("btn2"));

        // 回到开头
        tree.focus_next();
        assert_eq!(tree.focused_id(), Some("btn1"));
    }

    #[test]
    fn test_focus_prev_cycles() {
        let mut tree = make_tree_with_buttons();

        // 第一次 focus_prev → 末尾
        tree.focus_prev();
        assert_eq!(tree.focused_id(), Some("btn2"));

        tree.focus_prev();
        assert_eq!(tree.focused_id(), Some("btn1"));

        // 回到末尾
        tree.focus_prev();
        assert_eq!(tree.focused_id(), Some("btn2"));
    }

    #[test]
    fn test_focus_empty_tree() {
        let mut tree = ComponentTree::new();
        tree.focus_next();
        assert!(tree.focused_id().is_none());
        tree.focus_prev();
        assert!(tree.focused_id().is_none());
    }

    #[test]
    fn test_focus_next_then_prev_returns() {
        let mut tree = make_tree_with_buttons();

        tree.focus_next(); // btn1
        tree.focus_next(); // btn2
        tree.focus_prev(); // 回到 btn1
        assert_eq!(tree.focused_id(), Some("btn1"));
    }

    #[test]
    fn test_focus_is_exclusive() {
        // 焦点必须互斥：转移后旧组件必须收到 set_focused(false)，
        // 否则多个输入框会同时接收键盘输入。
        let mut tree = make_tree_with_buttons();
        assert!(tree.focus("btn1"));
        assert_eq!(tree.focused_id(), Some("btn1"));
        assert!(tree.focus("btn2"));
        assert_eq!(tree.focused_id(), Some("btn2"));
        // 不存在的 id 不改变焦点
        assert!(!tree.focus("nope"));
        assert_eq!(tree.focused_id(), Some("btn2"));
    }
    #[test]
    fn test_focused_ime_rect_only_for_text_components() {
        let mut tree = make_tree_with_buttons();
        assert!(tree.focus("btn1"));
        assert!(
            tree.focused_ime_rect().is_none(),
            "按钮没有文本光标，不应参与 IME 定位"
        );

        let mut root = Container::new("root").with_rect(0.0, 0.0, 300.0, 200.0);
        root.add_child(Box::new(
            crate::ui::widgets::Input::new("in1", "").with_rect(0.0, 0.0, 200.0, 36.0),
        ));
        let mut tree = ComponentTree::new();
        tree.set_root(Box::new(root));
        assert!(tree.focus("in1"));
        assert!(
            tree.focused_ime_rect().is_some(),
            "聚焦的输入框应提供光标矩形"
        );
    }

    #[test]
    fn test_clear_focus_releases_focus() {
        let mut tree = make_tree_with_buttons();
        assert!(tree.focus("btn1"));
        assert!(tree.clear_focus(), "有焦点时应返回 true");
        assert!(tree.focused_id().is_none());
        assert!(!tree.clear_focus(), "无焦点时返回 false");
    }

    #[test]
    fn test_container_not_focusable() {
        // 容器/Label 不应进入 Tab 焦点序
        let mut tree = make_tree_with_buttons();
        assert!(!tree.focus("root"));
        assert!(tree.focused_id().is_none());
    }

    // === find_component ===

    #[test]
    fn test_find_component_root() {
        let tree = make_tree_with_buttons();
        let found = tree.find_component("root");
        assert!(found.is_some());
        assert_eq!(found.unwrap().id(), "root");
    }

    #[test]
    fn test_find_component_child() {
        let tree = make_tree_with_buttons();
        let found = tree.find_component("btn1");
        assert!(found.is_some());
        assert_eq!(found.unwrap().id(), "btn1");
    }

    #[test]
    fn test_find_component_nonexistent() {
        let tree = make_tree_with_buttons();
        assert!(tree.find_component("nope").is_none());
    }

    #[test]
    fn test_find_component_deeply_nested() {
        let mut root = Container::new("root");
        root.base.rect = Rect::new(0.0, 0.0, 400.0, 300.0);
        root.base.layout = Layout::Absolute {
            x: 0.0,
            y: 0.0,
            w: 400.0,
            h: 300.0,
        };

        let mut mid = Container::new("mid");
        mid.base.rect = Rect::new(0.0, 0.0, 200.0, 200.0);
        mid.base.layout = Layout::Absolute {
            x: 0.0,
            y: 0.0,
            w: 200.0,
            h: 200.0,
        };
        mid.add_child(Box::new(Label::new("leaf", "deep")));

        root.add_child(Box::new(mid));

        let mut tree = ComponentTree::new();
        tree.set_root(Box::new(root));

        let found = tree.find_component("leaf");
        assert!(found.is_some());
        assert_eq!(found.unwrap().id(), "leaf");
    }

    #[test]
    fn test_find_component_mut_basic() {
        let mut tree = make_tree_with_buttons();
        let found = tree.find_component_mut("btn2");
        assert!(found.is_some());
        assert_eq!(found.unwrap().id(), "btn2");
    }

    #[test]
    fn test_find_component_mut_nonexistent() {
        let mut tree = make_tree_with_buttons();
        assert!(tree.find_component_mut("ghost").is_none());
    }

    // === has_active_animations ===

    #[test]
    fn test_no_active_animations_initially() {
        let tree = make_tree_with_buttons();
        assert!(!tree.has_active_animations());
    }

    #[test]
    fn test_active_animations_after_hover() {
        let mut tree = make_tree_with_buttons();

        // 触发 btn1 的 hover 动画
        tree.dispatch_event(&Event::MouseMove { x: 50.0, y: 30.0 });

        assert!(tree.has_active_animations(), "hover 动画应被检测为活跃");
    }

    #[test]
    fn test_no_active_animations_empty_tree() {
        let tree = ComponentTree::new();
        assert!(!tree.has_active_animations());
    }

    // === update_nav_styles ===

    // === ComponentBase 测试 ===

    #[test]
    fn test_base_new_defaults() {
        let base = ComponentBase::new("comp");
        assert_eq!(base.id, "comp");
        assert!(base.visible);
        assert!(base.enabled);
        assert_eq!(base.opacity.value(), 1.0);
        assert_eq!(base.scale.value(), 1.0);
        assert_eq!(base.viewport_height, 0.0);
    }

    #[test]
    fn test_base_with_size() {
        let base = ComponentBase::new("c").with_size(200.0, 100.0);
        assert_eq!(base.size.width, 200.0);
        assert_eq!(base.size.height, 100.0);
    }

    #[test]
    fn test_base_with_rect() {
        let base = ComponentBase::new("c").with_rect(10.0, 20.0, 100.0, 50.0);
        assert_eq!(base.rect.x, 10.0);
        assert_eq!(base.rect.w, 100.0);
        assert_eq!(base.relative_rect.x, 10.0);
        assert_eq!(base.size.width, 100.0);
    }

    #[test]
    fn test_base_effective_opacity() {
        let mut base = ComponentBase::new("c");
        base.style.opacity = 0.8;
        assert!((base.effective_opacity() - 0.8).abs() < 0.001);
    }

    #[test]
    fn test_base_effective_rect_no_scale() {
        let mut base = ComponentBase::new("c");
        base.rect = Rect::new(10.0, 20.0, 100.0, 50.0);
        let r = base.effective_rect();
        assert_eq!(r.x, 10.0);
        assert_eq!(r.w, 100.0);
    }

    #[test]
    fn test_base_effective_rect_with_scale() {
        let mut base = ComponentBase::new("c");
        base.rect = Rect::new(0.0, 0.0, 100.0, 50.0);
        base.scale.set_target(0.5);
        // 推进到完成
        for _ in 0..10 {
            base.scale.update(0.05);
        }
        let r = base.effective_rect();
        assert!(
            (r.w - 50.0).abs() < 0.1,
            "缩放 0.5 后宽度应为 50，得到 {}",
            r.w
        );
        assert!((r.h - 25.0).abs() < 0.1);
    }

    #[test]
    fn test_base_update_animations() {
        let mut base = ComponentBase::new("c");
        base.opacity.set_target(0.0);
        base.update_animations(0.05);
        assert!(base.opacity.is_active() || base.opacity.is_done());
    }

    #[test]
    fn test_base_default() {
        let base = ComponentBase::default();
        assert_eq!(base.id, "");
    }

    // === EventResult 测试 ===

    #[test]
    fn test_event_result_none() {
        let r = EventResult::none();
        assert!(r.actions.is_empty());
        assert!(!r.stop_bubble);
        assert!(!r.prevent_default);
    }

    #[test]
    fn test_event_result_handled() {
        let r = EventResult::handled();
        assert!(r.stop_bubble);
        assert!(r.prevent_default);
    }

    #[test]
    fn test_event_result_bubble_stop() {
        let r = EventResult::none().bubble_stop();
        assert!(r.stop_bubble);
        assert!(!r.prevent_default);
    }

    #[test]
    fn test_event_result_prevent_default() {
        let r = EventResult::none().prevent_default();
        assert!(r.prevent_default);
        assert!(!r.stop_bubble);
    }
}

#[cfg(test)]
mod macro_export_tests {
    use crate::prelude::*;

    struct TestWidget {
        base: ComponentBase,
    }

    // 验证 impl_component_base 宏经 prelude 可用（子智能体踩坑修复）
    impl_component_base!(TestWidget {
        fn size_hint(&self) -> Size {
            Size::new(100.0, 50.0)
        }
    });

    #[test]
    fn test_macro_via_prelude() {
        let w = TestWidget {
            base: ComponentBase::new("tw"),
        };
        assert_eq!(w.size_hint().width, 100.0);
    }
}
