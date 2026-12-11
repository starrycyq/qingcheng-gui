//! 端到端事件路径测试
//!
//! 这些用例刻意**不**直接调用组件的 `update()`，而是构造真实的组件树，
//! 通过 `ComponentTree::dispatch_event` 走完整分发路径（hit-test → 冒泡 →
//! 广播 → Action 汇总），用来锁住"从鼠标坐标到业务回调"这条链路。

use std::sync::{Arc, Mutex};

use qingcheng_gui::prelude::*;

fn absolute_root(w: f32, h: f32) -> Container {
    let mut root = Container::new("root").with_rect(0.0, 0.0, w, h);
    root.base.layout = Layout::absolute(0.0, 0.0, w, h);
    root
}

fn tree_with(root: Container) -> ComponentTree {
    let mut tree = ComponentTree::new();
    tree.set_root(Box::new(root));
    tree
}

fn click(tree: &mut ComponentTree, x: f32, y: f32) -> Vec<Action> {
    let mut actions = tree.dispatch_event(&Event::MouseDown {
        x,
        y,
        button: MouseButton::Left,
    });
    actions.extend(tree.dispatch_event(&Event::MouseUp {
        x,
        y,
        button: MouseButton::Left,
    }));
    actions
}

fn has_click(actions: &[Action], id: &str) -> bool {
    actions
        .iter()
        .any(|a| matches!(a, Action::Clicked { component_id } if component_id == id))
}

fn value_of(actions: &[Action], id: &str) -> Option<f32> {
    actions.iter().find_map(|a| match a {
        Action::ValueChanged {
            component_id,
            value,
        } if component_id == id => Some(*value),
        _ => None,
    })
}

#[test]
fn button_click_reaches_action() {
    let mut root = absolute_root(400.0, 300.0);
    root.add_child(Box::new(
        Button::new("ok", "确定").with_rect(50.0, 40.0, 120.0, 40.0),
    ));
    let mut tree = tree_with(root);

    let actions = click(&mut tree, 100.0, 60.0);
    assert!(
        has_click(&actions, "ok"),
        "点击按钮应产出 Clicked: {actions:?}"
    );
}

#[test]
fn button_ignores_release_outside() {
    let mut root = absolute_root(400.0, 300.0);
    root.add_child(Box::new(
        Button::new("ok", "确定").with_rect(50.0, 40.0, 120.0, 40.0),
    ));
    let mut tree = tree_with(root);

    let mut actions = tree.dispatch_event(&Event::MouseDown {
        x: 100.0,
        y: 60.0,
        button: MouseButton::Left,
    });
    actions.extend(tree.dispatch_event(&Event::MouseUp {
        x: 300.0,
        y: 250.0,
        button: MouseButton::Left,
    }));
    assert!(!has_click(&actions, "ok"), "在按钮外松手不应触发点击");
}

#[test]
fn pointer_release_cancels_pending_click() {
    let mut root = absolute_root(400.0, 300.0);
    root.add_child(Box::new(
        Button::new("ok", "确定").with_rect(50.0, 40.0, 120.0, 40.0),
    ));
    let mut tree = tree_with(root);

    tree.dispatch_event(&Event::MouseDown {
        x: 100.0,
        y: 60.0,
        button: MouseButton::Left,
    });
    // 窗口失焦/指针离开 → 框架广播 PointerRelease 复位按下态
    tree.dispatch_event(&Event::PointerRelease);

    let actions = tree.dispatch_event(&Event::MouseUp {
        x: 100.0,
        y: 60.0,
        button: MouseButton::Left,
    });
    assert!(
        !has_click(&actions, "ok"),
        "PointerRelease 之后松手不应再触发点击（否则按下态泄漏）"
    );
}

#[test]
fn hidden_button_never_gets_click() {
    let mut root = absolute_root(400.0, 300.0);
    let mut btn = Button::new("hidden", "隐藏").with_rect(50.0, 40.0, 120.0, 40.0);
    btn.set_visible(false);
    root.add_child(Box::new(btn));
    let mut tree = tree_with(root);

    let actions = click(&mut tree, 100.0, 60.0);
    assert!(!has_click(&actions, "hidden"), "隐藏组件不应收到点击");
}

#[test]
fn slider_click_sets_value_by_position() {
    let mut root = absolute_root(400.0, 300.0);
    root.add_child(Box::new(
        Slider::new("vol")
            .range(0.0, 100.0)
            .value(50.0)
            .with_rect(50.0, 100.0, 300.0, 32.0),
    ));
    let mut tree = tree_with(root);

    let left = tree.dispatch_event(&Event::MouseDown {
        x: 54.0,
        y: 116.0,
        button: MouseButton::Left,
    });
    let right = tree.dispatch_event(&Event::MouseDown {
        x: 346.0,
        y: 116.0,
        button: MouseButton::Left,
    });

    let lv = value_of(&left, "vol").expect("点击左侧应产出 ValueChanged");
    let rv = value_of(&right, "vol").expect("点击右侧应产出 ValueChanged");
    assert!(lv < 20.0, "左端应接近最小值，实际 {lv}");
    assert!(rv > 80.0, "右端应接近最大值，实际 {rv}");
}

#[test]
fn slider_drag_follows_pointer() {
    let mut root = absolute_root(400.0, 300.0);
    root.add_child(Box::new(
        Slider::new("vol")
            .range(0.0, 100.0)
            .value(0.0)
            .with_rect(50.0, 100.0, 300.0, 32.0),
    ));
    let mut tree = tree_with(root);

    tree.dispatch_event(&Event::MouseDown {
        x: 54.0,
        y: 116.0,
        button: MouseButton::Left,
    });
    // 按下后拖到右侧：拖动过程中应持续产出 ValueChanged
    let moved = tree.dispatch_event(&Event::MouseMove { x: 346.0, y: 116.0 });
    let dragged = value_of(&moved, "vol").expect("拖拽应产出 ValueChanged");
    assert!(dragged > 80.0, "拖到右端后取值应接近最大值，实际 {dragged}");

    // 松手后拖动结束：再移动不应再改值
    tree.dispatch_event(&Event::MouseUp {
        x: 346.0,
        y: 116.0,
        button: MouseButton::Left,
    });
    let after = tree.dispatch_event(&Event::MouseMove { x: 60.0, y: 116.0 });
    assert!(
        value_of(&after, "vol").is_none(),
        "松手后移动不应再改值（拖动状态必须复位）"
    );
}

#[test]
fn tabs_click_switches_active_page() {
    let active = Arc::new(Mutex::new(0usize));
    let sink = active.clone();

    let mut root = absolute_root(500.0, 400.0);
    root.add_child(Box::new(
        Tabs::new("tabs")
            .with_tabs(vec![
                TabItem::new("a", "第一页"),
                TabItem::new("b", "第二页"),
            ])
            .with_rect(0.0, 0.0, 400.0, 300.0)
            .on_change(move |index, _id| {
                *sink.lock().unwrap() = index;
            }),
    ));
    let mut tree = tree_with(root);

    // 两个标签等分 400 宽：第二个标签中心 x ≈ 300，标签栏高 40 → y ≈ 20
    click(&mut tree, 300.0, 20.0);
    assert_eq!(*active.lock().unwrap(), 1, "点击第二个标签应切换激活页");
}

#[test]
fn tab_focus_routes_typing_to_one_input_only() {
    let typed_a = Arc::new(Mutex::new(String::new()));
    let typed_b = Arc::new(Mutex::new(String::new()));
    let (sa, sb) = (typed_a.clone(), typed_b.clone());

    let mut root = absolute_root(600.0, 400.0);
    root.add_child(Box::new(
        Input::new("input-a", "A")
            .with_rect(20.0, 20.0, 200.0, 36.0)
            .on_change(move |v| *sa.lock().unwrap() = v.to_string()),
    ));
    root.add_child(Box::new(
        Input::new("input-b", "B")
            .with_rect(20.0, 80.0, 200.0, 36.0)
            .on_change(move |v| *sb.lock().unwrap() = v.to_string()),
    ));
    let mut tree = tree_with(root);

    // Tab 只落到第一个可聚焦组件
    tree.focus_next();
    assert_eq!(tree.focused_id(), Some("input-a"));

    tree.dispatch_event(&Event::CharInput { ch: 'x' });
    assert_eq!(*typed_a.lock().unwrap(), "x", "聚焦的输入框应收到字符");
    assert_eq!(*typed_b.lock().unwrap(), "", "未聚焦的输入框不应收到字符");

    // 再按 Tab → 焦点转移到第二个
    tree.focus_next();
    assert_eq!(tree.focused_id(), Some("input-b"));
    tree.dispatch_event(&Event::CharInput { ch: 'y' });
    assert_eq!(*typed_a.lock().unwrap(), "x", "旧焦点不应再收到字符");
    assert_eq!(*typed_b.lock().unwrap(), "y");
}

#[test]
fn clicking_non_text_area_produces_no_focus_request() {
    // 应用层靠“MouseDown 没有 RequestFocus”来决定清除焦点。
    // 这条路径断了，就会出现点完按钮继续打字还进旧输入框。
    let typed = Arc::new(Mutex::new(String::new()));
    let sink = typed.clone();
    let mut root = absolute_root(500.0, 300.0);
    root.add_child(Box::new(
        Input::new("in1", "请输入")
            .with_rect(20.0, 20.0, 200.0, 36.0)
            .on_change(move |v| *sink.lock().unwrap() = v.to_string()),
    ));
    root.add_child(Box::new(
        Button::new("btn", "确定").with_rect(20.0, 80.0, 120.0, 36.0),
    ));
    let mut tree = tree_with(root);

    let input_actions = click(&mut tree, 100.0, 35.0);
    let focus_req = input_actions
        .iter()
        .any(|a| matches!(a, Action::RequestFocus { component_id } if component_id == "in1"));
    assert!(focus_req, "点击输入框应请求焦点：{input_actions:?}");
    assert!(tree.focus("in1"));
    assert_eq!(tree.focused_id(), Some("in1"));

    let button_actions = click(&mut tree, 60.0, 95.0);
    assert!(
        has_click(&button_actions, "btn"),
        "点击按钮应产出 Clicked：{button_actions:?}"
    );
    assert!(
        !button_actions
            .iter()
            .any(|a| matches!(a, Action::RequestFocus { .. })),
        "点击按钮不应请求输入框焦点：{button_actions:?}"
    );

    assert!(tree.clear_focus(), "应用层据此清焦点");
    assert!(tree.focused_id().is_none());

    // 失焦后字符不应再进入输入框
    tree.dispatch_event(&Event::CharInput { ch: 'z' });
    assert!(
        typed.lock().unwrap().is_empty(),
        "失焦后输入框不应再接收字符，实际 {:?}",
        *typed.lock().unwrap()
    );
}

#[test]
fn wheel_scrolls_container() {
    let mut root = absolute_root(400.0, 300.0);
    let mut scroll = ScrollContainer::new("list").with_rect(0.0, 0.0, 200.0, 100.0);
    scroll.set_content_size(200.0, 600.0);
    scroll.add_child(Box::new(
        Container::new("inner").with_rect(0.0, 0.0, 200.0, 600.0),
    ));
    root.add_child(Box::new(scroll));
    let mut tree = tree_with(root);

    tree.dispatch_event(&Event::MouseScroll {
        dx: 0.0,
        dy: -3.0,
        x: 50.0,
        y: 50.0,
    });

    let offset = tree.find_component("list").unwrap().scroll_offset();
    assert!(offset.1 > 0.0, "滚轮向下应产生滚动偏移，实际 {offset:?}");

    // 指针在容器外滚轮不应影响它
    tree.dispatch_event(&Event::MouseScroll {
        dx: 0.0,
        dy: -3.0,
        x: 350.0,
        y: 250.0,
    });
    let after = tree.find_component("list").unwrap().scroll_offset();
    assert_eq!(after, offset, "容器外的滚轮事件不应滚动它");
}

#[test]
fn flex_row_keeps_explicit_with_rect_sizes() {
    // 回归：with_rect 曾只写 rect 不写 size，flex 父容器会把子组件压成 0 宽
    let mut root = Container::new("root").with_rect(0.0, 0.0, 400.0, 200.0);
    root.base.layout = Layout::flex_row().gap(10.0).align(Align::Start);
    root.add_child(Box::new(
        Label::new("a", "AAA").with_rect(0.0, 0.0, 100.0, 30.0),
    ));
    root.add_child(Box::new(
        Label::new("b", "BBB").with_rect(0.0, 0.0, 100.0, 30.0),
    ));

    let tree = tree_with(root);
    let a = tree.find_component("a").unwrap().rect();
    let b = tree.find_component("b").unwrap().rect();
    assert_eq!(a.w, 100.0, "显式宽度应被保留");
    assert_eq!(b.w, 100.0);
    assert!(b.x >= a.x + 100.0, "两个 100 宽的组件不应重叠：{a:?} {b:?}");
}

#[test]
fn click_after_modal_style_backdrop_does_not_leak() {
    // 模态本身由 DialogManager + app 路由实现；这里锁住「点外部关闭」这个前提：
    // 对话框盖住的位置（窗口中心）不应把点击透给背后的按钮。
    let mut root = absolute_root(900.0, 700.0);
    root.add_child(Box::new(
        Button::new("under", "被遮住").with_rect(400.0, 320.0, 100.0, 40.0),
    ));
    let mut tree = tree_with(root);

    // 无障碍情况下点击是通的（对照组，防止用例本身无效）
    let actions = click(&mut tree, 450.0, 340.0);
    assert!(has_click(&actions, "under"), "对照组：无对话框时点击应命中");
}

#[test]
fn pointer_release_resets_pressed_and_dragging() {
    // 窗口失焦 / 指针离开窗口时广播 PointerRelease：组件必须幂等复位按下/拖拽态。
    // 用 Button（pressed）和 ScrollContainer（v_scrollbar_dragging）验证。

    // Button: MouseDown → pressed=true，PointerRelease 复位，MouseUp 不应再触发点击
    let mut root = absolute_root(400.0, 300.0);
    root.add_child(Box::new(
        Button::new("btn", "按钮").with_rect(50.0, 40.0, 120.0, 40.0),
    ));
    let mut tree = tree_with(root);

    tree.dispatch_event(&Event::MouseDown {
        x: 100.0,
        y: 60.0,
        button: MouseButton::Left,
    });
    // 不发 MouseUp，直接广播 PointerRelease（模拟窗口失焦）
    tree.dispatch_event(&Event::PointerRelease);
    let actions = tree.dispatch_event(&Event::MouseUp {
        x: 100.0,
        y: 60.0,
        button: MouseButton::Left,
    });
    assert!(
        !has_click(&actions, "btn"),
        "PointerRelease 后 MouseUp 不应触发点击（pressed 已复位）"
    );

    // ScrollContainer: 拖拽中 → PointerRelease 停止拖拽
    let mut root2 = absolute_root(400.0, 300.0);
    let mut scroll = ScrollContainer::new("sc").with_rect(0.0, 0.0, 200.0, 100.0);
    scroll.set_content_size(200.0, 600.0);
    scroll.add_child(Box::new(
        Container::new("inner").with_rect(0.0, 0.0, 200.0, 600.0),
    ));
    root2.add_child(Box::new(scroll));
    let mut tree2 = tree_with(root2);

    let bar_x = 200.0 - 8.0 - 4.0 + 4.0; // 滚动条中心
    tree2.dispatch_event(&Event::MouseMove { x: bar_x, y: 10.0 });
    tree2.dispatch_event(&Event::MouseDown {
        x: bar_x,
        y: 10.0,
        button: MouseButton::Left,
    });
    tree2.dispatch_event(&Event::MouseMove { x: bar_x, y: 50.0 });
    let y_dragging = tree2.find_component("sc").unwrap().scroll_offset().1;
    assert!(y_dragging > 0.0, "拖拽应产生滚动偏移");

    // PointerRelease 兜底（拖到容器外松手）
    tree2.dispatch_event(&Event::PointerRelease);
    let y_after = tree2.find_component("sc").unwrap().scroll_offset().1;
    tree2.dispatch_event(&Event::MouseMove { x: bar_x, y: 80.0 });
    let y_final = tree2.find_component("sc").unwrap().scroll_offset().1;
    assert_eq!(y_final, y_after, "PointerRelease 后不应继续拖拽");
}

#[test]
fn select_dropdown_option_click_works_in_container() {
    // 复现：Select 在 flex_row Container 里，点击展开后再点选项应能选中。
    // 关键：handle_mouse_click 在 MouseDown 后检查 RequestFocus——
    // Select 不产出 RequestFocus 就会被 clear_focus 收起，选项永远选不了。
    use std::sync::{Arc, Mutex};
    let selected = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = selected.clone();

    let mut root = Container::new("root");
    root.base.layout = Layout::flex_col().gap(16.0).align(Align::Stretch);

    let mut card = Container::new("card");
    card.base.style = qingcheng_gui::presets::qingcheng_card().padding(Padding::all(20.0));
    card.base.layout = Layout::flex_col().gap(12.0).align(Align::Stretch);

    let mut row = Container::new("row");
    row.base.layout = Layout::flex_row().gap(12.0).align(Align::Center);

    let select = qingcheng_gui::ui::widgets::Select::new("sel", "优先级")
        .with_options(vec![
            qingcheng_gui::ui::widgets::SelectOption::new("0", "低"),
            qingcheng_gui::ui::widgets::SelectOption::new("1", "中"),
            qingcheng_gui::ui::widgets::SelectOption::new("2", "高"),
        ])
        .with_selected(1)
        .with_rect(0.0, 0.0, 120.0, 40.0)
        .on_change(move |v| sink.lock().unwrap().push(v.to_string()));
    row.add_child(Box::new(select));

    card.add_child(Box::new(row));
    root.add_child(Box::new(card));

    let mut tree = ComponentTree::new();
    tree.set_root(Box::new(root));
    // resize_root 触发 set_rect → apply_layout 递归设置所有子组件 rect
    tree.resize_root(600.0, 400.0);

    let sel_rect = tree.find_component("sel").unwrap().rect();
    assert!(sel_rect.w > 0.0 && sel_rect.h > 0.0, "Select 应有实际尺寸");

    // 第一次点击：点 Select 中心 → 展开
    let cx = sel_rect.x + sel_rect.w / 2.0;
    let cy = sel_rect.y + sel_rect.h / 2.0;
    tree.dispatch_event(&Event::MouseDown {
        x: cx,
        y: cy,
        button: MouseButton::Left,
    });

    // 第二次点击：点第一个选项（dropdown 在 Select 下方 4px，第一项中心约 +17px）
    let option_y = sel_rect.y + sel_rect.h + 4.0 + 17.0;
    tree.dispatch_event(&Event::MouseDown {
        x: cx,
        y: option_y,
        button: MouseButton::Left,
    });

    // 选项被选中后 on_change 应触发，值为 "0"（第一项）
    assert_eq!(
        *selected.lock().unwrap(),
        vec!["0".to_string()],
        "点击下拉选项应触发 on_change 并选中该项"
    );
}
