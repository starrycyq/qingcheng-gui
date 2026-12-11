//! 清诚 GUI 功能测试 Demo — 手动验证本轮修复与补齐的能力
//!
//! 覆盖：Input 编辑（方向键/Home/End/Delete/点击定位/选区/Ctrl+A/C/V/X）、
//!       TextEditor 撤销/重做、IME 预编辑、Dialog 模态与键盘导航、
//!       焦点管理（点空白失焦）、IME 候选窗跟随光标。
//!
//! 运行：cargo run --example feature_test

use qingcheng_gui::prelude::*;
use std::sync::{Arc, Mutex};

fn main() {
    let app = App::new("清诚功能测试", 900, 700).background(qingcheng::neutral::C50.to_array());
    let handle = app.handle();
    let log = Arc::new(Mutex::new(Vec::<String>::new()));
    // Enter 提交的反馈走 toast：回调是 'static 闭包，不能捕获 &mut ToastManager
    let toast_request: Arc<Mutex<Option<(String, qingcheng_gui::ui::widgets::ToastType)>>> =
        Arc::new(Mutex::new(None));

    app.run(move |root, _toast, _dialog, _toast_req| {
        root.set_layout(Layout::flex_col().gap(12.0).align(Align::Stretch));
        root.base.style = Style::default().background(qingcheng::neutral::C50);

        // ==================== 1. Input 编辑能力 ====================
        let mut sec1 = Container::new("sec1");
        sec1.base.size = Size::new(860.0, 0.0);
        sec1.set_layout(Layout::flex_col().gap(8.0).align(Align::Stretch));
        sec1.base.style = Style::default().background(qingcheng::light::BG_PRIMARY);
        sec1.add_child(Box::new(
            Label::new("sec1_title", "1. Input 编辑能力 — 方向键 / Home / End / Delete / 点击定位 / Shift+方向键选字 / Ctrl+A 全选 / Ctrl+C/V/X")
                .with_text_size(14.0),
        ));
        sec1.add_child(Box::new(
            Label::new("sec1_hint", "提示：点击输入框定位光标；Shift+方向键选字；Ctrl+A 全选；Ctrl+C 复制 / Ctrl+X 剪切 / Ctrl+V 粘贴；Enter 提交")
                .with_text_size(12.0)
                .with_foreground(qingcheng::neutral::C500),
        ));
        // 可编辑输入框 1：长文本，测试横向滚动与光标跟随
        let log1 = log.clone();
        let tr1 = toast_request.clone();
        sec1.add_child(Box::new(
            Input::new("in1", "点击这里试试")
                .with_rect(20.0, 0.0, 820.0, 40.0)
                .with_value("清诚 GUI 输入框：方向键移动，Shift+方向键选字，Ctrl+A 全选，Ctrl+C/V/X 复制粘贴剪切")
                .on_change(move |v| log1.lock().unwrap().push(format!("in1 changed: {v}")))
                .on_submit(move |v| {
                    request_toast(tr1.clone(), format!("in1 已提交: {v}"), qingcheng_gui::ui::widgets::ToastType::Success);
                }),
        ));
        // 可编辑输入框 2：短文本，测试中间编辑
        let log2 = log.clone();
        let tr2 = toast_request.clone();
        sec1.add_child(Box::new(
            Input::new("in2", "第二个输入框")
                .with_rect(20.0, 0.0, 820.0, 40.0)
                .with_value("hello world")
                .on_change(move |v| log2.lock().unwrap().push(format!("in2 changed: {v}")))
                .on_submit(move |v| {
                    request_toast(tr2.clone(), format!("in2 已提交: {v}"), qingcheng_gui::ui::widgets::ToastType::Success);
                }),
        ));
        root.add_child(Box::new(sec1));

        // ==================== 2. TextEditor 撤销/重做 + IME ====================
        let mut sec2 = Container::new("sec2");
        sec2.base.size = Size::new(860.0, 0.0);
        sec2.set_layout(Layout::flex_col().gap(8.0).align(Align::Stretch));
        sec2.base.style = Style::default().background(qingcheng::light::BG_PRIMARY);
        sec2.add_child(Box::new(
            Label::new("sec2_title", "2. TextEditor — 撤销(Ctrl+Z) / 重做(Ctrl+Shift+Z 或 Ctrl+Y) / IME 预编辑")
                .with_text_size(14.0),
        ));
        sec2.add_child(Box::new(
            Label::new("sec2_hint", "提示：输入中文时观察预编辑高亮（下划线+淡底）；Ctrl+Z 撤销、Ctrl+Shift+Z 重做")
                .with_text_size(12.0)
                .with_foreground(qingcheng::neutral::C500),
        ));
        let log3 = log.clone();
        sec2.add_child(Box::new(
            TextEditor::new("ed1", "第一行：试试撤销和重做\n第二行：输入中文观察预编辑")
                .with_size(820.0, 140.0)
                .on_change(move |v| log3.lock().unwrap().push(format!("ed1 changed: {v}"))),
        ));
        root.add_child(Box::new(sec2));

        // ==================== 3. Dialog 模态 + 键盘导航 ====================
        let mut sec3 = Container::new("sec3");
        sec3.base.size = Size::new(860.0, 0.0);
        sec3.set_layout(Layout::flex_col().gap(8.0).align(Align::Stretch));
        sec3.base.style = Style::default().background(qingcheng::light::BG_PRIMARY);
        sec3.add_child(Box::new(
            Label::new("sec3_title", "3. Dialog 模态 + 键盘导航 — Tab 切换按钮 / Enter 触发 / Esc 关闭")
                .with_text_size(14.0),
        ));
        sec3.add_child(Box::new(
            Label::new("sec3_hint", "提示：点「弹出对话框」后，Tab 在按钮间循环，Enter 触发当前按钮，Esc 关闭")
                .with_text_size(12.0)
                .with_foreground(qingcheng::neutral::C500),
        ));
        sec3.add_child(Box::new(
            Button::new("open_dialog", "弹出对话框")
                .with_rect(20.0, 0.0, 160.0, 40.0)
                .on_click(move || {
                    handle.show_dialog(
                        "确认操作",
                        "这是模态对话框。Tab 切换按钮，Enter 触发，Esc 关闭。",
                        qingcheng_gui::ui::widgets::DialogType::Confirm,
                    );
                }),
        ));
        root.add_child(Box::new(sec3));

        // ==================== 4. 焦点管理 + IME 跟随 ====================
        let mut sec4 = Container::new("sec4");
        sec4.base.size = Size::new(860.0, 0.0);
        sec4.set_layout(Layout::flex_col().gap(8.0).align(Align::Stretch));
        sec4.base.style = Style::default().background(qingcheng::light::BG_PRIMARY);
        sec4.add_child(Box::new(
            Label::new("sec4_title", "4. 焦点管理 + IME 候选窗跟随光标")
                .with_text_size(14.0),
        ));
        sec4.add_child(Box::new(
            Label::new("sec4_hint", "提示：点空白处应失焦（光标消失）；切换输入框时候选窗应跟随光标移动")
                .with_text_size(12.0)
                .with_foreground(qingcheng::neutral::C500),
        ));
        let tr3 = toast_request.clone();
        sec4.add_child(Box::new(
            Input::new("in3", "第三个输入框")
                .with_rect(20.0, 0.0, 820.0, 40.0)
                .with_value("试试点击空白处失焦，再点这里重新聚焦")
                .on_submit(move |v| {
                    request_toast(tr3.clone(), format!("in3 已提交: {v}"), qingcheng_gui::ui::widgets::ToastType::Success);
                }),
        ));
        root.add_child(Box::new(sec4));
    });
}
