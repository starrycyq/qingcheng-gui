// 待办清单 Todo 应用示例
// 功能：增删改查 + 优先级标签 + 勾选完成 + 本地持久化 + 滚动列表。
// 交互闭环：输入内容 → 选优先级 → 添加 → 列表展示 → 勾选/删除 → 落盘。
// 配色严格照抄 AGENTS.md「配色方案」角色色板（light::* + flame::C500）。

use qingcheng_gui::prelude::*;
use qingcheng_gui::presets::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
struct Todo {
    id: String,
    text: String,
    priority: u8, // 0 低 / 1 中 / 2 高
    done: bool,
}

/// 数据文件放在系统临时目录，避免污染项目目录（仍是本地持久化）。
fn data_path() -> PathBuf {
    std::env::temp_dir().join("qingcheng_todo.txt")
}

/// 行格式：`优先级|是否完成|内容`，内容里不会出现换行。
fn load_todos() -> Vec<Todo> {
    let mut todos = Vec::new();
    if let Ok(content) = std::fs::read_to_string(data_path()) {
        for line in content.lines() {
            if line.is_empty() {
                continue;
            }
            let mut parts = line.splitn(3, '|');
            let priority = parts.next().and_then(|s| s.parse::<u8>().ok()).unwrap_or(1);
            let done = parts.next().and_then(|s| s.parse::<u8>().ok()).unwrap_or(0) != 0;
            let text = parts.next().unwrap_or("").to_string();
            if !text.is_empty() {
                todos.push(Todo {
                    id: format!("row-{}", todos.len()),
                    text,
                    priority,
                    done,
                });
            }
        }
    }
    todos
}

fn save_todos(todos: &[Todo]) {
    let mut out = String::new();
    for t in todos {
        out.push_str(&format!("{}|{}|{}\n", t.priority, t.done as u8, t.text));
    }
    let _ = std::fs::write(data_path(), out);
}

fn priority_label(p: u8) -> &'static str {
    match p {
        0 => "低",
        1 => "中",
        _ => "高",
    }
}

fn priority_variant(p: u8) -> BadgeVariant {
    match p {
        0 => BadgeVariant::Info,
        1 => BadgeVariant::Warning,
        _ => BadgeVariant::Error,
    }
}

/// 空列表占位提示（作为 ScrollContainer 的子组件，列表非空时移除）。
fn empty_hint() -> Box<dyn Component> {
    Box::new(
        Label::new("empty-hint", "暂无待办，先添加一条吧")
            .with_text_size(14.0)
            .with_foreground(qingcheng::light::TEXT_TERTIARY)
            .with_text_align(TextAlign::Center),
    )
}

/// 构造一条待办行：勾选框 + 文本 + 优先级徽章 + 删除按钮。
fn build_todo_row(todo: Todo, ui: &AppHandle, state: &Arc<Mutex<Vec<Todo>>>) -> Box<dyn Component> {
    let id = todo.id.clone();
    let id_for_del = id.clone(); // 删除按钮闭包用（id 已被 checkbox 闭包 move）
    let text_id = format!("{id}-text");
    let style_id = text_id.clone(); // 闭包会 move它，text_id 本身留给 Label
    let badge_id = format!("{id}-badge");
    let del_id = format!("{id}-del");
    let st = state.clone();
    let ui_t = ui.clone();

    let mut row =
        Container::new(&todo.id).with_layout(Layout::flex_row().gap(12.0).align(Align::Center));

    // 勾选框（空 label，只画方框）；勾选时更新状态并把文本调灰
    let mut check = Checkbox::new(&format!("{id}-check"), "")
        .checked(todo.done)
        .on_toggle(move |checked| {
            if let Ok(mut s) = st.lock() {
                if let Some(t) = s.iter_mut().find(|t| t.id == id) {
                    t.done = checked;
                }
            }
            let fg = if checked {
                qingcheng::light::TEXT_TERTIARY
            } else {
                qingcheng::light::TEXT_PRIMARY
            };
            ui_t.update_style(style_id.clone(), move |style| {
                style.foreground = fg;
            });
        });
    check.base.style = Style::default().foreground(qingcheng::light::TEXT_SECONDARY);
    row.add_child(Box::new(check));

    // 文本（完成后变灰）
    let fg = if todo.done {
        qingcheng::light::TEXT_TERTIARY
    } else {
        qingcheng::light::TEXT_PRIMARY
    };
    row.add_child(Box::new(
        Label::new(&text_id, todo.text.as_str())
            .with_text_size(14.0)
            .with_foreground(fg),
    ));

    // 优先级徽章
    row.add_child(Box::new(
        Badge::new(&badge_id, priority_label(todo.priority))
            .with_variant(priority_variant(todo.priority))
            .with_shape(BadgeShape::Pill),
    ));

    // 删除按钮
    let st2 = state.clone();
    let ui_d = ui.clone();
    let mut del = Button::new(&del_id, "删除").with_rect(0.0, 0.0, 64.0, 32.0);
    del.base.style = qingcheng_ghost();
    del = del.on_click(move || {
        let became_empty = {
            if let Ok(mut s) = st2.lock() {
                s.retain(|t| t.id != id_for_del);
                let remaining = s.clone();
                save_todos(&remaining);
                remaining.is_empty()
            } else {
                false
            }
        };
        ui_d.remove_child("todo-scroll", id_for_del.clone());
        if became_empty {
            ui_d.add_child("todo-scroll", empty_hint);
        }
        ui_d.toast("已删除", ToastType::Info);
    });
    row.add_child(Box::new(del));

    Box::new(row)
}

fn main() {
    let todos = load_todos();
    let next_id = Arc::new(Mutex::new(todos.len() as u64));
    let state: Arc<Mutex<Vec<Todo>>> = Arc::new(Mutex::new(todos));
    // 输入框/下拉的当前值：闭包是 'static，用 Arc<Mutex> 跨帧共享（AGENTS.md 坑3）。
    let new_text: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let new_priority: Arc<Mutex<u8>> = Arc::new(Mutex::new(1));

    let app = App::new("待办清单", 760, 780);
    let ui = app.handle();

    app.run(
        move |root: &mut Container,
              _toast: &mut ToastManager,
              _dialog: &mut DialogManager,
              _toast_req| {
            // ===== 背景层 + 页面布局 =====
            root.base.style = Style::default()
                .background(qingcheng::light::BG_PRIMARY)
                .padding(Padding::all(24.0));
            root.base.layout = Layout::flex_col().gap(16.0).align(Align::Stretch);

            // ===== 顶部标题：左标题组 / 右统计 =====
            let mut header = Container::new("header").with_layout(
                Layout::flex_row()
                    .justify(Justify::SpaceBetween)
                    .align(Align::Center),
            );
            let mut header_left = Container::new("header-left")
                .with_layout(Layout::flex_col().gap(4.0).align(Align::Start));
            header_left.add_child(Box::new(
                Label::new("title", "待办清单")
                    .with_text_size(24.0)
                    .with_foreground(qingcheng::light::TEXT_PRIMARY),
            ));
            header_left.add_child(Box::new(
                Label::new("subtitle", "记录要做的事，按优先级管理")
                    .with_text_size(13.0)
                    .with_foreground(qingcheng::light::TEXT_SECONDARY),
            ));
            header.add_child(Box::new(header_left));
            let count_text = format!("共 {} 项", state.lock().unwrap().len());
            header.add_child(Box::new(
                Label::new("count-label", &count_text)
                    .with_text_size(13.0)
                    .with_foreground(qingcheng::light::TEXT_SECONDARY),
            ));
            root.add_child(Box::new(header));

            // ===== 添加表单卡片 =====
            let mut form = Container::new("form-card")
                .with_layout(Layout::flex_col().gap(12.0).align(Align::Stretch));
            form.base.style = qingcheng_card().padding(Padding::all(20.0));

            // 表单行：输入框(拉伸) + 优先级下拉 + 添加按钮
            let mut form_row = Container::new("form-row")
                .with_layout(Layout::flex_row().gap(12.0).align(Align::Center));

            let nt = new_text.clone();
            let mut input = Input::new("todo-input", "输入待办内容，回车或点击添加…")
                .with_rect(0.0, 0.0, 0.0, 40.0)
                .on_change(move |v| *nt.lock().unwrap() = v.to_string());
            input.base.style = qingcheng_input();
            form_row.add_child(Box::new(input));

            let np = new_priority.clone();
            let select = Select::new("todo-priority", "优先级")
                .with_options(vec![
                    SelectOption::new("0", "低"),
                    SelectOption::new("1", "中"),
                    SelectOption::new("2", "高"),
                ])
                .with_selected(1)
                .with_rect(0.0, 0.0, 120.0, 40.0)
                .on_change(move |v| *np.lock().unwrap() = v.parse::<u8>().unwrap_or(1));
            form_row.add_child(Box::new(select));

            let st = state.clone();
            let nt2 = new_text.clone();
            let np2 = new_priority.clone();
            let nid = next_id.clone();
            let ui_add = ui.clone();
            let mut add_btn = Button::new("add-btn", "添加").with_rect(0.0, 0.0, 90.0, 40.0);
            add_btn.base.style = qingcheng_flame();
            add_btn = add_btn.on_click(move || {
                let text = nt2.lock().unwrap().trim().to_string();
                if text.is_empty() {
                    ui_add.toast("请输入待办内容", ToastType::Warning);
                    return;
                }
                let priority = *np2.lock().unwrap();
                let was_empty = st.lock().unwrap().is_empty();
                let id = {
                    let mut n = nid.lock().unwrap();
                    let id = format!("row-{n}");
                    *n += 1;
                    id
                };
                if let Ok(mut s) = st.lock() {
                    s.push(Todo {
                        id: id.clone(),
                        text: text.clone(),
                        priority,
                        done: false,
                    });
                    save_todos(&s);
                }
                if was_empty {
                    ui_add.remove_child("todo-scroll", "empty-hint");
                }
                let todo = Todo {
                    id: id.clone(),
                    text,
                    priority,
                    done: false,
                };
                let ui_row = ui_add.clone();
                let st_row = st.clone();
                ui_add.add_child("todo-scroll", move || {
                    build_todo_row(todo, &ui_row, &st_row)
                });
                ui_add.set_value("todo-input", "");
                ui_add.scroll_to_child("todo-scroll", id);
                ui_add.set_text("count-label", format!("共 {} 项", st.lock().unwrap().len()));
                ui_add.toast("已添加", ToastType::Success);
            });
            form_row.add_child(Box::new(add_btn));
            form.add_child(Box::new(form_row));
            root.add_child(Box::new(form));

            // ===== 列表卡片（ScrollContainer 滚动）=====
            let mut list_card = Container::new("list-card")
                .with_layout(Layout::flex_col().gap(12.0).align(Align::Stretch));
            list_card.base.style = qingcheng_card().padding(Padding::all(20.0));

            let mut scroll = ScrollContainer::new("todo-scroll").with_rect(0.0, 0.0, 0.0, 400.0);
            scroll.base.layout = Layout::flex_col().gap(10.0).align(Align::Stretch);
            list_card.add_child(Box::new(scroll));

            // 初始内容：空则显示占位，否则逐行添加
            let st_init = state.clone();
            let ui_init = ui.clone();
            if st_init.lock().unwrap().is_empty() {
                ui_init.add_child("todo-scroll", empty_hint);
            } else {
                let initial: Vec<Todo> = st_init.lock().unwrap().clone();
                for todo in initial {
                    let t = todo.clone();
                    let ui_row = ui_init.clone();
                    let st_row = st_init.clone();
                    ui_init.add_child("todo-scroll", move || build_todo_row(t, &ui_row, &st_row));
                }
            }

            root.add_child(Box::new(list_card));
        },
    );
}
