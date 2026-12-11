// 清诚仪表盘 Dashboard 演示页（亮色主题）
// 仅通过 qc CLI + AGENTS.md 学会框架后编写。
// 配色严格照抄 AGENTS.md「配色方案」表的角色色板（light::* + flame::C500），不挑零散灰阶。
// 设计原则：三层分层（背景/卡片/控件）、间距节奏、内容分组、Stretch 模式、两端对齐。

use qingcheng_gui::prelude::*;
use qingcheng_gui::presets::*;
use std::sync::{Arc, Mutex};

fn main() {
    // 跨帧共享的系统负载值：在 app.run 闭包外持有（参考 AGENTS.md「跨帧状态保持」+「坑3」）。
    // Slider 的 on_change 写入它，同时用 AppHandle 把新值写回 Label。
    let load_value: Arc<Mutex<f32>> = Arc::new(Mutex::new(42.0));

    let app = App::new("清诚仪表盘", 960, 640);
    let ui = app.handle();
    let lv = load_value.clone();
    app.run(
        move |root: &mut Container,
              _toast: &mut ToastManager,
              _dialog: &mut DialogManager,
              _toast_req| {
            // ===== 背景层 + 页面布局（flex_col + Stretch 让子区块横向填满）=====
            // 角色：页面背景 light::BG_PRIMARY（暖白 #FAF9F8）
            root.base.style = Style::default()
                .background(qingcheng::light::BG_PRIMARY)
                .padding(Padding::all(24.0));
            root.base.layout = Layout::flex_col().gap(16.0).align(Align::Stretch);

            // ===== 顶部标题栏：左标题组 / 右操作组，两端对齐 =====
            let mut header = Container::new("header").with_layout(
                Layout::flex_row()
                    .justify(Justify::SpaceBetween)
                    .align(Align::Center),
            );

            // 左侧视觉单元：大标题 + 副标题，gap(4) 形成紧凑单元
            let mut header_left = Container::new("header-left")
                .with_layout(Layout::flex_col().gap(4.0).align(Align::Start));
            // 角色：主文字 light::TEXT_PRIMARY（深炭 #232323）
            header_left.add_child(Box::new(
                Label::new("header-title", "清诚仪表盘")
                    .with_text_size(24.0)
                    .with_foreground(qingcheng::light::TEXT_PRIMARY),
            ));
            // 角色：次要文字 light::TEXT_SECONDARY（#585858）
            header_left.add_child(Box::new(
                Label::new("header-subtitle", "实时业务数据 · 2026 年 7 月")
                    .with_text_size(13.0)
                    .with_foreground(qingcheng::light::TEXT_SECONDARY),
            ));
            header.add_child(Box::new(header_left));

            // 右侧操作组：刷新按钮（火焰主色）+ 在线徽章
            let mut header_right = Container::new("header-right")
                .with_layout(Layout::flex_row().gap(12.0).align(Align::Center));
            let mut refresh = Button::new("refresh-btn", "刷新")
                .with_rect(0.0, 0.0, 88.0, 36.0)
                .on_click(|| println!("刷新已触发"));
            refresh.base.style = qingcheng_flame();
            header_right.add_child(Box::new(refresh));
            header_right.add_child(Box::new(
                Badge::new("status-badge", "在线")
                    .with_variant(BadgeVariant::Success)
                    .with_shape(BadgeShape::Pill),
            ));
            header.add_child(Box::new(header_right));
            root.add_child(Box::new(header));

            // ===== 指标卡片网格：flex_row + wrap，4 张卡片 =====
            let mut grid =
                Container::new("kpi-grid").with_layout(Layout::flex_row().gap(16.0).wrap(true));
            let metrics: [(&str, &str, &str, &str); 4] = [
                ("kpi-users", "总用户", "12,847", "较上月 +8.2%"),
                ("kpi-active", "今日活跃", "3,294", "较上月 +5.1%"),
                ("kpi-revenue", "收入", "¥48.2k", "较上月 +12.5%"),
                ("kpi-conv", "转化率", "6.8%", "较上月 +0.4%"),
            ];
            for (id, title, value, desc) in metrics {
                // 卡片层：qingcheng_card() 自带白底圆角+阴影+边框；内边距 20，组内 gap(8)
                let mut card = Container::new(id)
                    .with_rect(0.0, 0.0, 210.0, 140.0)
                    .with_layout(Layout::flex_col().gap(8.0));
                card.base.style = qingcheng_card().padding(Padding::all(20.0));
                // 信息层级（按角色）：标题(次要) → 数值(火焰强调) → 描述(辅助)
                card.add_child(Box::new(
                    Label::new(&format!("{id}-title"), title)
                        .with_text_size(13.0)
                        .with_foreground(qingcheng::light::TEXT_SECONDARY),
                ));
                card.add_child(Box::new(
                    Label::new(&format!("{id}-value"), value)
                        .with_text_size(28.0)
                        .with_foreground(qingcheng::flame::C500),
                ));
                card.add_child(Box::new(
                    Label::new(&format!("{id}-desc"), desc)
                        .with_text_size(12.0)
                        .with_foreground(qingcheng::light::TEXT_TERTIARY),
                ));
                grid.add_child(Box::new(card));
            }
            root.add_child(Box::new(grid));

            // ===== Tabs：系统负载 / 最近活动 两个标签页（Top/Line，高 280）=====
            let mut tabs = Tabs::new("main-tabs")
                .with_tabs(vec![
                    TabItem::new("tab-load", "系统负载"),
                    TabItem::new("tab-activity", "最近活动"),
                ])
                .with_position(TabsPosition::Top)
                .with_type(TabsType::Line)
                .with_rect(0.0, 0.0, 0.0, 280.0);

            // ----- 面板 1：系统负载（qingcheng_card + padding 20，flex_col gap(16) Stretch）-----
            let cur_load = *lv.lock().unwrap();
            let mut load_panel = Container::new("load-panel")
                .with_layout(Layout::flex_col().gap(16.0).align(Align::Stretch));
            load_panel.base.style = qingcheng_card().padding(Padding::all(20.0));

            // 标题行：左标题 / 右当前值，两端对齐
            let mut load_head = Container::new("load-head").with_layout(
                Layout::flex_row()
                    .justify(Justify::SpaceBetween)
                    .align(Align::Center),
            );
            // 角色：主文字 light::TEXT_PRIMARY（面板标题）
            load_head.add_child(Box::new(
                Label::new("load-title", "系统负载")
                    .with_text_size(16.0)
                    .with_foreground(qingcheng::light::TEXT_PRIMARY),
            ));
            // 角色：数值/强调 flame::C500（当前值）
            load_head.add_child(Box::new(
                Label::new("load-value", format!("当前负载 {cur_load:.0}%"))
                    .with_text_size(15.0)
                    .with_foreground(qingcheng::flame::C500),
            ));
            load_panel.add_child(Box::new(load_head));

            // 角色：辅助文字 light::TEXT_TERTIARY（时间戳/辅助说明）
            load_panel.add_child(Box::new(
                Label::new("load-desc", "拖动滑块模拟实时系统负载变化")
                    .with_text_size(12.0)
                    .with_foreground(qingcheng::light::TEXT_TERTIARY),
            ));

            // Slider：宽 0 + 父容器 Stretch = 横向填满卡片。
            // on_change 里用 AppHandle 把新值写回 Label（闭包是 'static，拿不到 &mut 组件树）
            let lv2 = lv.clone();
            let ui_slider = ui.clone();
            let slider = Slider::new("load-slider")
                .range(0.0, 100.0)
                .value(cur_load)
                .with_rect(0.0, 0.0, 0.0, 36.0)
                .on_change(move |v: f32| {
                    *lv2.lock().unwrap() = v;
                    ui_slider.set_text("load-value", format!("当前负载 {v:.0}%"));
                });
            load_panel.add_child(Box::new(slider));
            tabs.add_child(Box::new(load_panel));

            // ----- 面板 2：最近活动（qingcheng_card + padding 20，flex_col gap(12) Stretch）-----
            // 4 行 flex_row justify(SpaceBetween)，左描述 + 右时间 Badge(Pill)
            let mut act_panel = Container::new("activity-panel")
                .with_layout(Layout::flex_col().gap(12.0).align(Align::Stretch));
            act_panel.base.style = qingcheng_card().padding(Padding::all(20.0));

            let activities: [(&str, &str, &str, BadgeVariant); 4] = [
                (
                    "act-1",
                    "张伟完成了账号注册",
                    "2 分钟前",
                    BadgeVariant::Success,
                ),
                (
                    "act-2",
                    "订单 #1024 已支付并发货",
                    "15 分钟前",
                    BadgeVariant::Info,
                ),
                (
                    "act-3",
                    "系统每日自动备份完成",
                    "1 小时前",
                    BadgeVariant::Warning,
                ),
                (
                    "act-4",
                    "7 月收入报告已生成",
                    "3 小时前",
                    BadgeVariant::Default,
                ),
            ];
            for (id, desc, time, variant) in activities {
                let mut row = Container::new(id)
                    .with_rect(0.0, 0.0, 0.0, 36.0)
                    .with_layout(
                        Layout::flex_row()
                            .justify(Justify::SpaceBetween)
                            .align(Align::Center),
                    );
                // 角色：主文字 light::TEXT_PRIMARY（活动描述）
                row.add_child(Box::new(
                    Label::new(&format!("{id}-desc"), desc)
                        .with_text_size(14.0)
                        .with_foreground(qingcheng::light::TEXT_PRIMARY),
                ));
                row.add_child(Box::new(
                    Badge::new(&format!("{id}-time"), time)
                        .with_variant(variant)
                        .with_shape(BadgeShape::Pill),
                ));
                act_panel.add_child(Box::new(row));
            }
            tabs.add_child(Box::new(act_panel));

            root.add_child(Box::new(tabs));
        },
    );
}
