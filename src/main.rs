//! 清诚 GUI 集成演示程序（翻页式布局）

#![allow(clippy::uninlined_format_args)]

use qingcheng_gui::prelude::*;
use qingcheng_gui::presets;
use qingcheng_gui::prelude::qingcheng::{self, flame, growth};

fn main() {
    App::new("清诚 AI · Rust GUI Framework", 960, 720)
        .background(qingcheng::neutral::C50.to_array())
        .run(|root, toast, dialog, _toast_req| {
            build_ui(root, toast, dialog);
        });
}

fn build_ui(root: &mut Container, toast: &mut ToastManager, _dialog: &mut DialogManager) {
    root.set_layout(Layout::flex_col().gap(0.0).align(Align::Stretch));
    root.base.style = Style::default().padding(Padding::all(0.0));

    // ============================================================
    // 1. 顶部标题栏
    // ============================================================
    let mut header = Container::new("header");
    header.base.size = Size::new(0.0, 56.0);
    header.set_layout(Layout::flex_row().gap(16.0).align(Align::Center));
    header.base.style = Style::default()
        .background(flame::C500)
        .foreground(qingcheng::neutral::C50)
        .padding(Padding::new(16.0, 24.0, 12.0, 24.0))
        .corner_radius(0.0);

    let mut title = Label::new("title", "清诚 AI 设计系统")
        .with_foreground(qingcheng::neutral::C50)
        .with_text_size(20.0);
    title.base.size = Size::new(0.0, 32.0);
    header.add_child(Box::new(title));
    root.add_child(Box::new(header));

    // ============================================================
    // 2. 主导航 Tabs（翻页）
    // ============================================================
    let mut nav_tabs = Tabs::new("nav_tabs")
        .with_active(0)
        .with_type(TabsType::Line)
        .with_tabs(vec![
            TabItem::new("nav_basic", "基础组件"),
            TabItem::new("nav_form", "表单控件"),
            TabItem::new("nav_data", "数据展示").with_badge("新"),
            TabItem::new("nav_feedback", "反馈组件"),
        ])
        .on_change(|idx, label| {
            println!("[Tabs] 切换到: {} ({})", label, idx);
        });
    nav_tabs.base.size = Size::new(0.0, 0.0);
    nav_tabs.base.style = Style::default()
        .background(qingcheng::neutral::C100)
        .padding(Padding::new(8.0, 24.0, 0.0, 24.0));

    // ==================== 页面 1: 基础组件 ====================
    let mut page1 = ScrollContainer::new("page_basic");
    page1.base.size = Size::new(0.0, 0.0);
    page1.set_layout(Layout::flex_col().gap(20.0).align(Align::Stretch));
    page1.base.style.padding = Padding::new(24.0, 24.0, 16.0, 24.0);

    // --- 按钮区域 ---
    add_section(&mut page1, "按钮 Button", flame::C700);

    let mut btn_row = create_flex_row("btn_row");
    for (id, text, style) in [
        ("b1", "火焰", presets::qingcheng_flame()),
        ("b2", "生长", presets::qingcheng_growth()),
        ("b3", "主要", presets::light_button_primary()),
        ("b4", "幽灵", presets::light_button_ghost()),
        ("b5", "次要", presets::light_button_secondary()),
    ] {
        add_button(&mut btn_row, id, text, style, 80.0, 36.0);
    }
    page1.add_child(Box::new(btn_row));

    // --- Badge 徽标 ---
    add_section(&mut page1, "徽标 Badge", growth::C700);
    let mut badge_row = create_flex_row("badge_row");
    badge_row.base.style = presets::light_surface();
    badge_row.add_child(Box::new(
        Badge::new("bd1", "主要").with_variant(BadgeVariant::Primary),
    ));
    badge_row.add_child(Box::new(
        Badge::new("bd2", "成功").with_variant(BadgeVariant::Success),
    ));
    badge_row.add_child(Box::new(
        Badge::new("bd3", "警告").with_variant(BadgeVariant::Warning),
    ));
    badge_row.add_child(Box::new(
        Badge::new("bd4", "错误").with_variant(BadgeVariant::Error),
    ));
    badge_row.add_child(Box::new(
        Badge::new("bd5", "")
            .with_variant(BadgeVariant::Primary)
            .with_shape(BadgeShape::Dot),
    ));
    page1.add_child(Box::new(badge_row));

    page1.auto_content_size();
    nav_tabs.add_child(Box::new(page1));

    // ==================== 页面 2: 表单控件 ====================
    let mut page2 = ScrollContainer::new("page_form");
    page2.base.size = Size::new(0.0, 0.0);
    page2.set_layout(Layout::flex_col().gap(20.0).align(Align::Stretch));
    page2.base.style.padding = Padding::new(24.0, 24.0, 16.0, 24.0);

    // --- Input ---
    add_section(&mut page2, "输入框 Input", flame::C700);
    let mut input = Input::new("input_demo", "请输入内容...")
        .with_value("清诚 GUI 框架")
        .on_change(|v| println!("Input: {}", v))
        .on_submit(|v| println!("Submit: {}", v));
    input.base.style = presets::light_input();
    page2.add_child(Box::new(input));

    // --- Checkbox ---
    add_section(&mut page2, "复选框 Checkbox", growth::C700);

    let mut cb_row = create_flex_row("cb_row");
    cb_row.base.style = cb_row
        .base
        .style
        .padding(Padding::new(8.0, 16.0, 8.0, 16.0));
    cb_row.add_child(Box::new(
        Checkbox::new("cb1", "同意用户协议")
            .checked(true)
            .on_toggle(|v| {
                println!("Checkbox 同意: {}", v);
            }),
    ));
    cb_row.add_child(Box::new(Checkbox::new("cb2", "接收推送通知").on_toggle(
        |v| {
            println!("Checkbox 通知: {}", v);
        },
    )));
    page2.add_child(Box::new(cb_row));

    // --- Slider ---
    add_section(&mut page2, "滑块 Slider", growth::C700);
    let slider = Slider::new("slider_demo")
        .range(0.0, 100.0)
        .step(1.0)
        .value(65.0)
        .on_change(|v| println!("Slider: {:.0}", v));
    page2.add_child(Box::new(slider));

    // --- Select ---
    add_section(&mut page2, "选择器 Select", growth::C700);
    let select = Select::new("select_demo", "请选择城市...")
        .with_options(vec![
            SelectOption::new("bj", "北京"),
            SelectOption::new("sh", "上海"),
            SelectOption::new("gz", "广州"),
            SelectOption::new("sz", "深圳"),
            SelectOption::new("cd", "成都").disabled(),
            SelectOption::new("hz", "杭州"),
        ])
        .with_selected(0)
        .on_change(|v| println!("Select: {}", v));
    page2.add_child(Box::new(select));

    page2.auto_content_size();
    nav_tabs.add_child(Box::new(page2));

    // ==================== 页面 3: 数据展示 ====================
    let mut page3 = ScrollContainer::new("page_data");
    page3.base.size = Size::new(0.0, 0.0);
    page3.set_layout(Layout::flex_col().gap(20.0).align(Align::Stretch));
    page3.base.style.padding = Padding::new(24.0, 24.0, 16.0, 24.0);

    // --- Grid 卡片 ---
    add_section(&mut page3, "网格布局 Grid (3列)", flame::C700);

    let mut grid = Container::new("grid_demo");
    grid.base.size = Size::new(0.0, 120.0);
    grid.set_layout(Layout::Grid {
        columns: 3,
        rows: 1,
        gap_x: 16.0,
        gap_y: 0.0,
    });
    grid.base.style = presets::light_surface_secondary();

    for (id, title, desc, color) in [
        ("g1", "快速入门", "5分钟上手", flame::C600),
        ("g2", "组件文档", "完整API参考", growth::C600),
        ("g3", "设计规范", "清诚设计语言", qingcheng::neutral::C700),
    ] {
        let mut card = Container::new(id);
        card.base.size = Size::new(0.0, 88.0);
        card.set_layout(Layout::flex_col().gap(6.0).align(Align::Center));
        card.base.style = presets::light_card();

        let mut lbl_title = Label::new(&format!("{}_t", id), title)
            .with_foreground(color)
            .with_text_size(14.0)
            .with_text_align(TextAlign::Center);
        lbl_title.base.size = Size::new(0.0, 20.0);

        let mut lbl_desc = Label::new(&format!("{}_d", id), desc)
            .with_foreground(qingcheng::neutral::C500)
            .with_text_size(12.0)
            .with_text_align(TextAlign::Center);
        lbl_desc.base.size = Size::new(0.0, 18.0);

        card.add_child(Box::new(lbl_title));
        card.add_child(Box::new(lbl_desc));
        grid.add_child(Box::new(card));
    }
    page3.add_child(Box::new(grid));

    // --- Stack 层叠 ---
    add_section(&mut page3, "层叠布局 Stack", growth::C700);

    let mut stack = Container::new("stack_demo");
    stack.base.size = Size::new(0.0, 80.0);
    stack.set_layout(Layout::Stack {
        align: Align::Center,
    });
    stack.base.style = Style::default()
        .background(qingcheng::neutral::C100)
        .corner_radius(10.0)
        .padding(Padding::all(12.0));

    let mut sbg = Label::new("s_bg", "═══════ 层叠容器背景 ═══════")
        .with_foreground(qingcheng::neutral::C300)
        .with_text_size(16.0);
    sbg.base.size = Size::new(360.0, 28.0);
    stack.add_child(Box::new(sbg));

    let mut sfg = Label::new("s_fg", "居中叠加文字")
        .with_foreground(flame::C600)
        .with_text_size(15.0);
    sfg.base.size = Size::new(160.0, 26.0);
    stack.add_child(Box::new(sfg));
    page3.add_child(Box::new(stack));

    // --- List 列表 ---
    add_section(&mut page3, "列表 List", growth::C700);

    let mut list_container = Container::new("list_container");
    list_container.base.size = Size::new(0.0, 0.0);
    list_container.set_layout(Layout::flex_col().gap(0.0));
    list_container.base.style = Style::default()
        .background(qingcheng::neutral::C50)
        .corner_radius(8.0)
        .border(Border {
            width: 1.0,
            color: qingcheng::neutral::C200,
        });

    for i in 1..=5 {
        let is_last = i == 5;
        let mut item = Container::new(&format!("list_item_{}", i));
        item.base.size = Size::new(0.0, 44.0);
        item.set_layout(Layout::flex_row().gap(12.0).align(Align::Center));
        item.base.style = Style::default()
            .padding(Padding::new(0.0, 16.0, 0.0, 16.0))
            .border(if !is_last {
                Border {
                    width: 1.0,
                    color: qingcheng::neutral::C100,
                }
            } else {
                Border {
                    width: 0.0,
                    color: qingcheng::neutral::C100,
                }
            });

        let mut num = Label::new(&format!("num_{}", i), &format!("#{:02}", i))
            .with_foreground(qingcheng::neutral::C400)
            .with_text_size(13.0);
        num.base.size = Size::new(30.0, 20.0);

        let mut text = Label::new(
            &format!("text_{}", i),
            &format!("列表项示例内容 —— 第 {} 条数据", i),
        )
        .with_foreground(qingcheng::neutral::C800)
        .with_text_size(14.0);
        text.base.size = Size::new(0.0, 22.0);

        item.add_child(Box::new(num));
        item.add_child(Box::new(text));
        list_container.add_child(Box::new(item));
    }
    page3.add_child(Box::new(list_container));

    page3.auto_content_size();
    nav_tabs.add_child(Box::new(page3));

    // ==================== 页面 4: 反馈组件 ====================
    let mut page4 = ScrollContainer::new("page_feedback");
    page4.base.size = Size::new(0.0, 0.0);
    page4.set_layout(Layout::flex_col().gap(20.0).align(Align::Stretch));
    page4.base.style.padding = Padding::new(24.0, 24.0, 16.0, 24.0);

    // --- Dialog 对话框 ---
    add_section(&mut page4, "对话框 Dialog", flame::C700);

    let mut drow = create_flex_row("drow");
    for (id, text, style) in [
        ("d1", "信息", presets::primary()),
        ("d2", "成功", presets::success()),
        ("d3", "警告", presets::warning()),
        ("d4", "错误", presets::danger()),
    ] {
        let t = text.to_string();
        add_action_btn(&mut drow, id, text, style, 90.0, 36.0, move || {
            println!("[Dialog] {} clicked", t);
        });
    }
    page4.add_child(Box::new(drow));

    // --- Toast 轻提示 ---
    add_section(&mut page4, "轻提示 Toast", growth::C700);

    let mut trow = create_flex_row("trow");
    for (id, text, style) in [
        ("t1", "提示", presets::primary()),
        ("t2", "成功", presets::success()),
        ("t3", "警告", presets::warning()),
        ("t4", "错误", presets::danger()),
    ] {
        let t = id.to_string();
        add_action_btn(&mut trow, id, text, style, 90.0, 36.0, move || {
            println!("[Toast] {} clicked", t);
        });
    }

    let mut btn_clear = Button::new("t_clear", "清除").on_click(|| {
        println!("[Toast] cleared");
    });
    btn_clear.base.style = presets::qingcheng_ghost();
    btn_clear.base.size = Size::new(90.0, 36.0);
    trow.add_child(Box::new(btn_clear));
    page4.add_child(Box::new(trow));

    page4.auto_content_size();
    nav_tabs.add_child(Box::new(page4));

    root.add_child(Box::new(nav_tabs));

    // 初始提示
    toast.show_info("欢迎体验清诚 GUI 框架！按 Ctrl+T 开启调试模式");
    println!("✅ UI 构建完成！");
}

// ==================== 辅助函数 ====================

/// 添加分区标题
fn add_section(parent: &mut ScrollContainer, text: &str, color: Rgba) {
    let mut label = Label::new(&format!("sec_{}", text.replace(' ', "_")), text)
        .with_foreground(color)
        .with_text_size(15.0);
    label.base.size = Size::new(0.0, 26.0);
    parent.add_child(Box::new(label));
}

/// 创建标准 flex 行容器
fn create_flex_row(id: &str) -> Container {
    let mut row = Container::new(id);
    row.base.size = Size::new(0.0, 48.0);
    row.set_layout(Layout::flex_row().gap(10.0).wrap(true).align(Align::Center));
    row.base.style = Style::default()
        .background(qingcheng::neutral::C50)
        .corner_radius(8.0)
        .padding(Padding::new(10.0, 14.0, 10.0, 14.0))
        .border(Border {
            width: 1.0,
            color: qingcheng::neutral::C200,
        });
    row
}

/// 添加普通按钮
fn add_button(parent: &mut Container, id: &str, text: &str, style: Style, w: f32, h: f32) {
    let id_owned = id.to_string();
    let mut btn = Button::new(id, text).on_click(move || {
        println!("[Button] '{}' clicked", id_owned);
    });
    btn.base.style = style;
    btn.base.size = Size::new(w, h);
    parent.add_child(Box::new(btn));
}

/// 添加带回调的动作按钮
fn add_action_btn<F: Fn() + 'static>(
    parent: &mut Container,
    id: &str,
    text: &str,
    style: Style,
    w: f32,
    h: f32,
    on_click: F,
) {
    let mut btn = Button::new(id, text).on_click(on_click);
    btn.base.style = style;
    btn.base.size = Size::new(w, h);
    parent.add_child(Box::new(btn));
}
