//! 全 API 冒烟测试：每个组件的每个构造器/方法/事件变体都被调用一遍，断言不崩溃。
//!
//! 定位：行为正确性由各组件专项测试保证；这里只保证「API 面全覆盖后不 panic」。
//! 覆盖不到的：渲染（需 GL 上下文，见 examples）、AppHandle（pub(crate)，已有专项测试）、
//! child_ops 的 process（pub(crate)，由应用运行时覆盖）。

use qingcheng_gui::prelude::*;
use qingcheng_gui::text::FontStyle;
use qingcheng_gui::ui::widgets::{
    BadgeShape, BadgeVariant, DialogButton, DialogType, SelectOption, TabItem, TabsPosition,
    TabsType, TextDecoration, TextOverflow,
};

/// 全事件变体电池：每种 Event 都出现一次，KeyDown 覆盖代表性按键与修饰键组合。
fn battery() -> Vec<Event> {
    let mut events = vec![
        Event::MouseMove { x: 10.0, y: 10.0 },
        Event::MouseDown {
            x: 10.0,
            y: 10.0,
            button: MouseButton::Left,
        },
        Event::MouseDown {
            x: 10.0,
            y: 10.0,
            button: MouseButton::Right,
        },
        Event::MouseDown {
            x: 10.0,
            y: 10.0,
            button: MouseButton::Middle,
        },
        Event::MouseUp {
            x: 12.0,
            y: 12.0,
            button: MouseButton::Left,
        },
        Event::PointerRelease,
        Event::MouseScroll {
            dx: 1.0,
            dy: -3.0,
            x: 5.0,
            y: 5.0,
        },
        Event::CharInput { ch: 'a' },
        Event::CharInput { ch: '中' },
        Event::ImePreedit {
            text: "zh".to_string(),
        },
        Event::ImeCommit {
            text: "中".to_string(),
        },
        Event::ImeDisabled,
        Event::FocusIn,
        Event::FocusOut,
        Event::FileDrop {
            path: r"C:\temp\a.txt".to_string(),
        },
        Event::WindowResize {
            width: 800.0,
            height: 600.0,
        },
    ];

    let keys = [
        Key::A,
        Key::C,
        Key::V,
        Key::X,
        Key::Z,
        Key::Y,
        Key::Enter,
        Key::Escape,
        Key::Backspace,
        Key::Tab,
        Key::Delete,
        Key::Insert,
        Key::Home,
        Key::End,
        Key::Left,
        Key::Right,
        Key::Up,
        Key::Down,
        Key::Space,
        Key::Num0,
        Key::F1,
        Key::F12,
        Key::Unknown,
    ];
    for key in keys {
        events.push(Event::KeyDown {
            key,
            modifiers: Modifiers::default(),
        });
        events.push(Event::KeyDown {
            key,
            modifiers: Modifiers {
                shift: true,
                ctrl: true,
                alt: true,
                meta: true,
            },
        });
        events.push(Event::KeyUp {
            key,
            modifiers: Modifiers::default(),
        });
    }
    events
}

/// 对一个组件跑完整电池：dt=0 与 dt>0 各一轮（动画路径也要走），再过一遍 trait 方法面。
fn smoke_component(comp: &mut dyn Component) {
    let events = battery();
    let _ = comp.update(0.0, &events);
    let _ = comp.update(0.016, &events);
    // trait 方法面
    let _ = comp.rect();
    let _ = comp.relative_rect();
    let _ = comp.size_hint();
    let _ = comp.is_visible();
    let _ = comp.is_enabled();
    let _ = comp.is_focusable();
    let _ = comp.scroll_offset();
    let _ = comp.ime_caret_rect();
    comp.set_focused(true);
    comp.set_focused(false);
    let _ = comp.children();
    let mut rect = comp.rect();
    rect.w += 1.0;
    comp.set_rect(rect);
    let mut rel = comp.relative_rect();
    rel.h += 1.0;
    comp.set_relative_rect(rel);
    comp.update_absolute_rect(1.0, 2.0);
    comp.set_text("smoke");
    comp.set_value("smoke");
}

#[test]
fn all_components_survive_event_battery() {
    // 17 个组件：每个把所有链式构造器接满，再跑事件电池
    let mut button = Button::new("b", "按钮")
        .with_rect(0.0, 0.0, 120.0, 40.0)
        .with_size(120.0, 40.0)
        .with_disabled(true)
        .with_ripple(true)
        .with_icon("star")
        .on_click(|| {});
    smoke_component(&mut button);

    let mut label = Label::new("l", "标签")
        .with_foreground(Rgba::from_hex("#FFAA00"))
        .with_text_size(16.0)
        .with_text_align(TextAlign::Center)
        .with_font_style(FontStyle::Bold)
        .with_line_height(1.5)
        .with_max_lines(2)
        .with_overflow(TextOverflow::Ellipsis)
        .with_decoration(TextDecoration::Underline)
        .with_text_shadow([0.1, 0.1, 0.1, 0.5])
        .with_rect(0.0, 0.0, 200.0, 40.0)
        .with_size(200.0, 40.0);
    smoke_component(&mut label);

    let mut input = Input::new("i", "占位")
        .with_rect(0.0, 0.0, 200.0, 36.0)
        .with_size(200.0, 36.0)
        .with_value("值")
        .on_change(|_v| {})
        .on_submit(|_v| {});
    smoke_component(&mut input);

    let mut checkbox = Checkbox::new("c", "复选")
        .with_rect(0.0, 0.0, 160.0, 32.0)
        .with_size(160.0, 32.0)
        .on_toggle(|_v| {});
    smoke_component(&mut checkbox);

    let mut slider = Slider::new("s")
        .with_rect(0.0, 0.0, 200.0, 24.0)
        .with_size(200.0, 24.0)
        .range(0.0, 100.0)
        .value(42.0)
        .on_change(|_v| {});
    smoke_component(&mut slider);

    let mut select = Select::new("sel", "请选择")
        .with_rect(0.0, 0.0, 200.0, 36.0)
        .with_size(200.0, 36.0)
        .with_options(vec![
            SelectOption::new("a", "甲"),
            SelectOption::new("b", "乙"),
        ])
        .with_selected(1)
        .on_change(|_v| {});
    smoke_component(&mut select);

    let mut container = Container::new("ct")
        .with_rect(0.0, 0.0, 300.0, 200.0)
        .with_style(Style::default().background(Rgba::from_hex("#FFFFFF")))
        .with_layout(Layout::flex_col().gap(8.0).align(Align::Center))
        .on_click(|| {});
    smoke_component(&mut container);

    let mut scroll = ScrollContainer::new("sc")
        .with_rect(0.0, 0.0, 200.0, 100.0)
        .with_size(200.0, 100.0);
    smoke_component(&mut scroll);

    let mut table = Table::new("t", vec!["A", "B"])
        .with_rect(0.0, 0.0, 300.0, 150.0)
        .with_size(300.0, 150.0)
        .with_rows(vec![vec!["1", "2"], vec!["3", "4"]])
        .with_row_height(30.0)
        .with_cell_foreground(Rgba::from_hex("#333333"))
        .on_select(|_idx| {});
    smoke_component(&mut table);

    let mut tabs = Tabs::new("tabs")
        .with_rect(0.0, 0.0, 400.0, 300.0)
        .with_size(400.0, 300.0)
        .with_tabs(vec![TabItem::new("t1", "一"), TabItem::new("t2", "二")])
        .with_type(TabsType::Line)
        .with_position(TabsPosition::Top)
        .with_active(1)
        .on_change(|_i, _id| {});
    smoke_component(&mut tabs);

    let mut badge = Badge::new("bd", "新")
        .with_variant(BadgeVariant::Error)
        .with_shape(BadgeShape::Pill);
    smoke_component(&mut badge);

    let mut editor = TextEditor::new("ed", "文本")
        .with_size(400.0, 200.0)
        .with_rect(0.0, 0.0, 400.0, 200.0)
        .on_change(|_v| {});
    smoke_component(&mut editor);

    let mut toast =
        Toast::new("ts", "提示", qingcheng_gui::ui::widgets::ToastType::Success).with_duration(3);
    smoke_component(&mut toast);

    let mut list = ListView::new("lv").with_row_height(40.0);
    smoke_component(&mut list);

    let mut nav = NavigationView::new("nv");
    smoke_component(&mut nav);
}

#[test]
fn component_tree_dispatch_all_events_and_focus_ops() {
    let mut root = Container::new("root").with_rect(0.0, 0.0, 500.0, 400.0);
    root.add_child(Box::new(
        Button::new("b1", "按钮")
            .with_rect(10.0, 10.0, 100.0, 32.0)
            .on_click(|| {}),
    ));
    root.add_child(Box::new(
        Input::new("i1", "输入").with_rect(10.0, 50.0, 200.0, 36.0),
    ));
    root.add_child(Box::new(
        Checkbox::new("c1", "复选").with_rect(10.0, 100.0, 120.0, 32.0),
    ));
    root.add_child(Box::new(
        Slider::new("s1")
            .with_rect(10.0, 140.0, 200.0, 24.0)
            .range(0.0, 10.0),
    ));
    let mut tree = ComponentTree::new();
    tree.set_root(Box::new(root));

    // 事件全变体走一遍真实分发
    for event in battery() {
        let _ = tree.dispatch_event(&event);
    }

    // 焦点操作
    assert!(tree.focus("b1"));
    tree.focus_next();
    tree.focus_prev();
    assert!(tree.clear_focus());
    assert!(!tree.clear_focus(), "无焦点时返回 false");
    tree.focus_next();

    // 查找
    assert!(tree.find_component("i1").is_some());
    assert!(tree.find_component_mut("c1").is_some());
    assert!(tree.find_component("nope").is_none());

    // 布局与主题
    tree.resize_root(600.0, 450.0);
    tree.refresh_layout();
    tree.propagate_theme(qingcheng_gui::framework::qingcheng::Theme::Dark);
    tree.perform_layout();
    tree.rebuild_focus_order();
}

#[test]
fn dialog_manager_and_toast_manager_smoke() {
    let mut dialogs = DialogManager::new();
    dialogs.show_info("信息", "内容");
    dialogs.show_success("成功", "内容");
    dialogs.show_warning("警告", "内容");
    dialogs.show_error("错误", "内容");
    dialogs.show_confirm("确认", "内容", || {});
    dialogs.show(
        Dialog::new("custom", "自定义", "内容")
            .with_type(DialogType::Custom)
            .with_buttons(vec![
                DialogButton::new("取消", "cancel"),
                DialogButton::new("确定", "ok").primary(),
            ])
            .with_modal(true)
            .with_close_on_click_outside(true)
            .with_show_close_button(true)
            .with_window_size(500.0, 300.0)
            .on_action(|_a| {})
            .on_close(|| {}),
    );

    // 事件电池喂给对话框管理器（模态闸门、按钮焦点、键盘导航）
    for event in battery() {
        let _ = dialogs.update(0.016, &[event]);
    }

    // Toast
    let mut toasts = ToastManager::new();
    toasts.show("提示一", qingcheng_gui::ui::widgets::ToastType::Info);
    toasts.show("提示二", qingcheng_gui::ui::widgets::ToastType::Error);
    toasts.layout(500.0, 20.0, 10.0);
    for event in battery() {
        toasts.update(0.016, &[event]);
    }
}

#[test]
#[allow(clippy::field_reassign_with_default)] // 冒烟测试：字段逐个赋值与整体初始化等价，后者可读性更差
fn framework_types_smoke() {
    // Layout 全部变体
    let _ = Layout::flex_row()
        .gap(4.0)
        .align(Align::End)
        .justify(Justify::Center);
    let _ = Layout::flex_col().gap_xy(4.0, 6.0).align(Align::Stretch);
    let _ = Layout::absolute(0.0, 0.0, 100.0, 100.0);
    let _ = Layout::grid(2, 2).gap(8.0);
    let _ = Layout::stack(Align::Center);

    // Rgba
    let c = Rgba::from_hex("#FFAA00FF");
    let a: &[f32] = &c.to_array();
    assert_eq!(a.len(), 4);
    let _ = c.lighten(0.1);
    let _ = c.darken(0.1);
    let _ = c.with_alpha(0.5);
    let _ = Rgba::WHITE;
    let _ = Rgba::default();

    // Animation
    let mut anim = Animation::new(0.0);
    anim.duration = 0.5;
    anim.easing = qingcheng_gui::framework::Easing::EaseOutQuad;
    anim.set_target(1.0);
    for _ in 0..60 {
        anim.update(0.016);
    }
    assert!(anim.value() > 0.9);

    // Style / Padding / Margin / Border / Shadow
    let mut style = Style::default();
    style.background = Rgba::from_hex("#FFFFFF");
    style.padding = Padding::all(8.0);
    style.margin = qingcheng_gui::framework::Margin::all(4.0);
    style.border = qingcheng_gui::framework::Border::new(1.0, Rgba::BLACK);
    style.shadow = qingcheng_gui::framework::Shadow::new(2.0, 4.0, 8.0, Rgba::BLACK);
    let _ = style.background_for_state(false, false, true, false);
    let _ = style.border_for_state(false, true);
    let _ = style.shadow_for_state(true);

    // Event 辅助方法
    let move_ev = Event::MouseMove { x: 1.0, y: 2.0 };
    assert_eq!(move_ev.position(), Some((1.0, 2.0)));
    assert!(move_ev.is_mouse_event());
    assert!(move_ev.is_move_event());
    assert!(!move_ev.is_keyboard_event());
    assert!(
        Event::KeyDown {
            key: Key::A,
            modifiers: Modifiers::default()
        }
        .is_keyboard_event()
    );
    assert!(
        Event::MouseUp {
            x: 0.0,
            y: 0.0,
            button: MouseButton::Left
        }
        .is_release_event()
    );

    // Action 变体构造
    let _ = Action::Clicked {
        component_id: "x".into(),
    };
    let _ = Action::Toggled {
        component_id: "x".into(),
        state: true,
    };
    let _ = Action::ValueChanged {
        component_id: "x".into(),
        value: 1.0,
    };
    let _ = Action::TextChanged {
        component_id: "x".into(),
        text: "y".into(),
    };
    let _ = Action::SelectionChanged {
        component_id: "x".into(),
        index: 1,
    };
    let _ = Action::OpenModal {
        component_id: "x".into(),
    };
    let _ = Action::CloseModal;
    let _ = Action::ShowToast {
        text: "t".into(),
        color: Rgba::WHITE,
    };
    let _ = Action::RequestFocus {
        component_id: "x".into(),
    };
    let _ = Action::Custom {
        name: "c".into(),
        data: vec![1],
    };
}

#[test]
fn new_apis_smoke() {
    // Label::new 接受 String
    let _ = Label::new("l1", "hello".to_string());
    let _ = Label::new("l2", format!("动态 {}", 42));

    // ScrollContainer::with_layout builder
    let scroll = ScrollContainer::new("sc")
        .with_rect(0.0, 0.0, 200.0, 100.0)
        .with_layout(Layout::flex_col().gap(8.0));
    assert_eq!(scroll.id(), "sc");

    // Style::auto_theme
    let themed = Style::default().auto_theme();
    assert!(themed.use_theme_colors);

    // resolve_colors：use_theme_colors=true 时从主题解析
    let resolved = qingcheng_gui::framework::qingcheng::resolve_colors(&themed, Theme::Dark);
    assert_eq!(
        resolved.background,
        qingcheng_gui::framework::qingcheng::bg_primary(Theme::Dark)
    );
    assert_eq!(
        resolved.foreground,
        qingcheng_gui::framework::qingcheng::text_primary(Theme::Dark)
    );

    // use_theme_colors=false 时原样返回
    let explicit = Style::default().background(Rgba::from_hex("#FF0000"));
    let resolved2 = qingcheng_gui::framework::qingcheng::resolve_colors(&explicit, Theme::Dark);
    assert_eq!(resolved2.background, Rgba::from_hex("#FF0000"));

    // remove_descendant：递归删除嵌套组件
    let mut root = Container::new("root").with_rect(0.0, 0.0, 400.0, 300.0);
    let mut outer = Container::new("outer");
    outer.add_child(Box::new(
        Button::new("deep", "深层按钮").with_rect(0.0, 0.0, 80.0, 32.0),
    ));
    root.add_child(Box::new(outer));
    // remove_child 找不到（不是直接子组件）
    assert!(root.remove_child("deep").is_none());
    // remove_descendant 能找到并删除
    assert!(root.remove_descendant("deep").is_some());
    let mut tree = ComponentTree::new();
    tree.set_root(Box::new(root));
    assert!(
        tree.find_component("deep").is_none(),
        "递归删除后组件应不存在"
    );
}
