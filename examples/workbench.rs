// workbench.rs — 个人工作台
// 左侧导航 + 右侧多页面：概览 / 待办 / 笔记 / 设置
// 配色严格照抄 AGENTS.md「配色方案」角色色板（light::* + flame::C500），暗色用 dark::*

use qingcheng_gui::prelude::*;
use qingcheng_gui::presets::*;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

// ===== 数据结构 =====

#[derive(Clone)]
struct Todo {
    id: String,
    text: String,
    priority: u8, // 0 低 / 1 中 / 2 高
    done: bool,
}

#[derive(Clone)]
struct Note {
    title: String,
    body: String,
}

// ===== 持久化 =====

fn todo_path() -> PathBuf {
    std::env::temp_dir().join("qingcheng_workbench_todo.txt")
}

fn note_path() -> PathBuf {
    std::env::temp_dir().join("qingcheng_workbench_note.txt")
}

fn load_todos() -> Vec<Todo> {
    let mut todos = Vec::new();
    if let Ok(content) = std::fs::read_to_string(todo_path()) {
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
    let _ = std::fs::write(todo_path(), out);
}

fn load_notes() -> Vec<Note> {
    let mut notes = Vec::new();
    if let Ok(content) = std::fs::read_to_string(note_path()) {
        let blocks: Vec<&str> = content.split("\n---\n").collect();
        for block in blocks {
            let mut lines = block.lines();
            if let Some(title) = lines.next() {
                let body = lines.collect::<Vec<_>>().join("\n");
                notes.push(Note {
                    title: title.to_string(),
                    body,
                });
            }
        }
    }
    if notes.is_empty() {
        notes.push(Note {
            title: "无标题笔记".to_string(),
            body: String::new(),
        });
    }
    notes
}

fn save_notes(notes: &[Note]) {
    let mut out = String::new();
    for (i, note) in notes.iter().enumerate() {
        if i > 0 {
            out.push_str("\n---\n");
        }
        out.push_str(&format!("{}\n{}", note.title, note.body));
    }
    let _ = std::fs::write(note_path(), out);
}

// ===== 主题色 helper =====

fn bg_primary(dark: bool) -> Rgba {
    if dark {
        qingcheng::dark::BG_PRIMARY
    } else {
        qingcheng::light::BG_PRIMARY
    }
}
fn bg_secondary(dark: bool) -> Rgba {
    if dark {
        qingcheng::dark::BG_SECONDARY
    } else {
        qingcheng::light::BG_SECONDARY
    }
}
fn text_primary(dark: bool) -> Rgba {
    if dark {
        qingcheng::dark::TEXT_PRIMARY
    } else {
        qingcheng::light::TEXT_PRIMARY
    }
}
fn text_secondary(dark: bool) -> Rgba {
    if dark {
        qingcheng::dark::TEXT_SECONDARY
    } else {
        qingcheng::light::TEXT_SECONDARY
    }
}
fn text_tertiary(dark: bool) -> Rgba {
    if dark {
        qingcheng::dark::TEXT_TERTIARY
    } else {
        qingcheng::light::TEXT_TERTIARY
    }
}
fn border_default(dark: bool) -> Rgba {
    if dark {
        qingcheng::dark::BORDER_DEFAULT
    } else {
        qingcheng::light::BORDER_DEFAULT
    }
}

// ===== 日期/问候 =====

fn date_str() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = (secs / 86400) as i32;
    let weekday = match ((days % 7) + 7) % 7 {
        0 => "星期四",
        1 => "星期五",
        2 => "星期六",
        3 => "星期日",
        4 => "星期一",
        5 => "星期二",
        _ => "星期三",
    };
    // civil_from_days 算法
    let z = days + 719468; // civil_from_days 算法
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y}年{m}月{d}日 {weekday}")
}

fn greeting_str() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let hour = (secs / 3600) % 24;
    match hour {
        5..=11 => "早上好".to_string(),
        12..=17 => "下午好".to_string(),
        18..=22 => "晚上好".to_string(),
        _ => "夜深了".to_string(),
    }
}

// ===== 优先级 helper =====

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

// ===== 空列表占位 =====

fn empty_hint() -> Box<dyn Component> {
    Box::new(
        Label::new("empty-hint", "暂无待办，先添加一条吧")
            .with_text_size(14.0)
            .with_foreground(qingcheng::light::TEXT_TERTIARY)
            .with_text_align(TextAlign::Center),
    )
}

// ===== 笔记列表项 =====

#[allow(clippy::too_many_arguments)] // 笔记列表项需要传递状态引用
fn build_note_item(
    title: String,
    index: usize,
    selected: bool,
    ui: &AppHandle,
    note_state: &Arc<Mutex<Vec<Note>>>,
    selected_note: &Arc<Mutex<usize>>,
    nt_val: &Arc<Mutex<String>>,
    nb_val: &Arc<Mutex<String>>,
) -> Box<dyn Component> {
    let item_id = format!("wb-note-item-{index}");
    let ts = note_state.clone();
    let sn = selected_note.clone();
    let nt = nt_val.clone();
    let nb = nb_val.clone();
    let ui_click = ui.clone();

    let mut item = Container::new(&item_id);
    item.base.layout = Layout::flex_row().gap(8.0).align(Align::Center);
    let bg = if selected {
        qingcheng::flame::C50
    } else {
        Rgba::TRANSPARENT
    };
    item.base.style = Style::default()
        .background(bg)
        .hover_background(qingcheng::neutral::C100)
        .corner_radius(6.0)
        .padding(Padding::symmetric(10.0, 8.0));

    let title_text = if title.is_empty() {
        "无标题".to_string()
    } else {
        title
    };
    item.add_child(Box::new(
        Label::new(&format!("{item_id}-t"), title_text.as_str())
            .with_text_size(14.0)
            .with_foreground(if selected {
                qingcheng::flame::C700
            } else {
                qingcheng::light::TEXT_PRIMARY
            }),
    ));

    item = item.clickable().on_click(move || {
        if let Ok(s) = ts.lock() {
            if index < s.len() {
                *sn.lock().unwrap() = index;
                *nt.lock().unwrap() = s[index].title.clone();
                *nb.lock().unwrap() = s[index].body.clone();
                ui_click.set_value("wb-note-title", s[index].title.as_str());
                ui_click.set_text("wb-note-body", s[index].body.clone());
            }
        }
    });

    Box::new(item)
}

// ===== 重建笔记列表 =====

fn rebuild_note_list(
    ui: &AppHandle,
    note_state: &Arc<Mutex<Vec<Note>>>,
    selected_note: &Arc<Mutex<usize>>,
    nt_val: &Arc<Mutex<String>>,
    nb_val: &Arc<Mutex<String>>,
) {
    let notes = note_state.lock().unwrap().clone();
    let sel = *selected_note.lock().unwrap();
    // 清空旧列表（递归删除，不用管在树的哪一层）
    let ids: Vec<String> = (0..notes.len())
        .map(|i| format!("wb-note-item-{i}"))
        .collect();
    for id in &ids {
        ui.remove_descendant("wb-note-list", id.clone());
    }
    // 逐条添加
    for (i, note) in notes.iter().enumerate() {
        let t = note.title.clone();
        let idx = i;
        let is_sel = i == sel;
        let ui_row = ui.clone();
        let ns = note_state.clone();
        let sn = selected_note.clone();
        let nt = nt_val.clone();
        let nb = nb_val.clone();
        ui.add_child("wb-note-list", move || {
            build_note_item(t, idx, is_sel, &ui_row, &ns, &sn, &nt, &nb)
        });
    }
}

// ===== 待办行 =====

fn build_todo_row(todo: Todo, ui: &AppHandle, state: &Arc<Mutex<Vec<Todo>>>) -> Box<dyn Component> {
    let id = todo.id.clone();
    let id_for_del = id.clone();
    let text_id = format!("{id}-text");
    let style_id = text_id.clone();
    let badge_id = format!("{id}-badge");
    let del_id = format!("{id}-del");
    let st = state.clone();
    let ui_t = ui.clone();

    let mut row =
        Container::new(&todo.id).with_layout(Layout::flex_row().gap(12.0).align(Align::Center));

    // 勾选框
    let mut check = Checkbox::new(&format!("{id}-check"), "")
        .checked(todo.done)
        .on_toggle(move |checked| {
            if let Ok(mut s) = st.lock() {
                if let Some(t) = s.iter_mut().find(|t| t.id == id) {
                    t.done = checked;
                }
            }
            save_todos(&st.lock().unwrap());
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

    // 文本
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
        ui_d.remove_child("wb-todo-scroll", id_for_del.clone());
        if became_empty {
            ui_d.add_child("wb-todo-scroll", empty_hint);
        }
        ui_d.toast("已删除", ToastType::Info);
    });
    row.add_child(Box::new(del));

    Box::new(row)
}

// ===== 概览统计更新 =====

fn update_overview_stats(ui: &AppHandle, state: &Arc<Mutex<Vec<Todo>>>) {
    let s = state.lock().unwrap();
    let total = s.len();
    let done = s.iter().filter(|t| t.done).count();
    let high = s.iter().filter(|t| t.priority == 2 && !t.done).count();
    let done_rate = if total > 0 {
        format!("{}%", (done * 100 / total))
    } else {
        "—".to_string()
    };
    drop(s);

    ui.set_text("wb-ov-card-todo-value", format!("{total}"));
    ui.set_text("wb-ov-card-done-value", format!("{done}"));
    ui.set_text("wb-ov-card-done-desc", format!("完成率 {done_rate}"));
    ui.set_text("wb-ov-card-high-value", format!("{high}"));
}

// ===== 主题应用 =====

fn apply_theme(ui: &AppHandle, dark: bool, active_page: usize) {
    let bg_p = bg_primary(dark);
    let bg_s = bg_secondary(dark);
    let txt_p = text_primary(dark);
    let txt_s = text_secondary(dark);
    let txt_t = text_tertiary(dark);
    let border_c = border_default(dark);

    // 根背景
    ui.update_style("wb-root", move |s| {
        s.background = bg_p;
    });

    // 侧边栏
    ui.update_style("wb-sidebar", move |s| {
        s.background = bg_s;
        s.border = Border::new(1.0, border_c);
    });

    // 品牌文字
    ui.update_style("wb-brand-name", move |s| {
        s.foreground = txt_p;
    });
    ui.update_style("wb-brand-sub", move |s| {
        s.foreground = txt_s;
    });

    // 导航项
    for i in 0..4 {
        let nav_id = format!("wb-nav-{i}");
        let name_id = format!("wb-nav-{i}-name");
        let is_active = i == active_page;
        let (bg, hover_bg, press_bg) = if is_active {
            (
                qingcheng::flame::C50,
                qingcheng::flame::C100,
                qingcheng::flame::C200,
            )
        } else {
            (
                Rgba::TRANSPARENT,
                qingcheng::neutral::C100,
                qingcheng::neutral::C200,
            )
        };
        let name_color = if is_active {
            qingcheng::flame::C700
        } else {
            qingcheng::neutral::C600
        };
        ui.update_style(nav_id, move |s| {
            s.background = bg;
            s.hover_background = Some(hover_bg);
            s.active_background = Some(press_bg);
        });
        ui.update_style(name_id, move |s| {
            s.foreground = name_color;
        });
    }

    // 内容区
    ui.update_style("wb-content", move |s| {
        s.background = bg_p;
    });

    // 卡片背景
    let card_ids = [
        "wb-ov-greeting",
        "wb-ov-card-todo",
        "wb-ov-card-done",
        "wb-ov-card-high",
        "wb-todo-form-card",
        "wb-todo-list-card",
        "wb-notes-card",
        "wb-settings-card-theme",
        "wb-settings-card-data",
    ];
    for id in card_ids {
        ui.update_style(id, move |s| {
            s.background = bg_s;
            s.border = Border::new(1.0, border_c);
        });
    }

    // 主文字标签
    let primary_labels = [
        "wb-ov-title",
        "wb-ov-card-todo-title",
        "wb-ov-card-done-title",
        "wb-ov-card-high-title",
        "wb-todo-title",
        "wb-notes-title",
        "wb-settings-title",
        "wb-theme-label",
        "wb-data-label",
    ];
    for id in primary_labels {
        ui.update_style(id, move |s| {
            s.foreground = txt_p;
        });
    }

    // 次要文字标签
    let secondary_labels = [
        "wb-ov-subtitle",
        "wb-ov-summary",
        "wb-todo-subtitle",
        "wb-todo-count",
        "wb-notes-subtitle",
        "wb-settings-subtitle",
    ];
    for id in secondary_labels {
        ui.update_style(id, move |s| {
            s.foreground = txt_s;
        });
    }

    // 辅助文字标签
    let tertiary_labels = ["wb-ov-card-todo-desc", "wb-ov-card-high-desc"];
    for id in tertiary_labels {
        ui.update_style(id, move |s| {
            s.foreground = txt_t;
        });
    }

    // 输入框
    ui.update_style("wb-todo-input", move |s| {
        s.background = bg_s;
        s.foreground = txt_p;
        s.border = Border::new(1.0, border_c);
    });
    ui.update_style("wb-note-title", move |s| {
        s.background = bg_s;
        s.foreground = txt_p;
        s.border = Border::new(1.0, border_c);
    });

    // 按钮（主题感知）
    let btn_bg = if dark {
        qingcheng::dark::BG_TERTIARY
    } else {
        qingcheng::light::BG_SECONDARY
    };
    let btn_fg = if dark {
        qingcheng::dark::TEXT_PRIMARY
    } else {
        qingcheng::light::TEXT_PRIMARY
    };
    for id in &["wb-todo-add", "wb-note-save", "wb-theme-dark"] {
        ui.update_style(*id, move |s| {
            s.background = qingcheng::flame::C500;
        });
    }
    for id in &["wb-data-clear", "wb-data-reset", "wb-theme-light"] {
        ui.update_style(*id, move |s| {
            s.background = btn_bg;
            s.foreground = btn_fg;
            s.border = Border::new(1.0, border_c);
        });
    }
    ui.update_style("wb-todo-priority", move |s| {
        s.background = bg_s;
        s.foreground = txt_p;
        s.border = Border::new(1.0, border_c);
    });
    ui.update_style("wb-note-title", move |s| {
        s.background = bg_s;
        s.foreground = txt_p;
        s.border = Border::new(1.0, border_c);
    });
    ui.update_style("wb-note-body", move |s| {
        s.background = bg_s;
        s.foreground = txt_p;
    });
}

// ===== 主函数 =====

fn main() {
    let todos = load_todos();
    let notes = load_notes();

    let next_id = Arc::new(Mutex::new(todos.len() as u64));
    let todo_state: Arc<Mutex<Vec<Todo>>> = Arc::new(Mutex::new(todos));
    let initial_title = notes.first().map(|n| n.title.clone()).unwrap_or_default();
    let initial_body = notes.first().map(|n| n.body.clone()).unwrap_or_default();
    let note_state: Arc<Mutex<Vec<Note>>> = Arc::new(Mutex::new(notes));
    let selected_note: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    let current_page: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    let is_dark: Arc<Mutex<bool>> = Arc::new(Mutex::new(false));

    let new_todo_text: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let new_todo_priority: Arc<Mutex<u8>> = Arc::new(Mutex::new(1));
    let note_title_val: Arc<Mutex<String>> = Arc::new(Mutex::new(initial_title));
    let note_body_val: Arc<Mutex<String>> = Arc::new(Mutex::new(initial_body));

    let app = App::new("个人工作台", 960, 720);
    let ui = app.handle();

    app.run(
        move |root: &mut Container,
              _toast: &mut ToastManager,
              _dialog: &mut DialogManager,
              _toast_req| {
            // ===== 背景层 + 根布局 =====
            root.base.style = Style::default()
                .background(bg_primary(false))
                .padding(Padding::all(0.0));
            root.base.layout = Layout::flex_row().gap(0.0).align(Align::Stretch);

            // ===== 侧边栏 =====
            let mut sidebar = Container::new("wb-sidebar");
            sidebar.base.size = Size::new(200.0, 0.0);
            sidebar.base.layout = Layout::flex_col().gap(4.0).align(Align::Stretch);
            sidebar.base.style = Style::default()
                .background(bg_secondary(false))
                .border(Border::new(1.0, border_default(false)))
                .padding(Padding::new(20.0, 16.0, 24.0, 24.0))
                .corner_radius(0.0);

            // 品牌区
            let mut brand = Container::new("wb-brand");
            brand.base.layout = Layout::flex_row().gap(10.0).align(Align::Center);
            brand.base.style = Style::default()
                .background(Rgba::TRANSPARENT)
                .padding(Padding::new(0.0, 0.0, 0.0, 24.0))
                .corner_radius(0.0);

            let mut logo = Container::new("wb-logo");
            logo.base.size = Size::new(36.0, 36.0);
            logo.base.layout = Layout::flex_row().align(Align::Center);
            logo.base.style = Style::default()
                .background(qingcheng::flame::C500)
                .corner_radius(8.0);
            logo.add_child(Box::new(
                Label::new("wb-logo-text", "工")
                    .with_text_size(18.0)
                    .with_foreground(Rgba::WHITE),
            ));
            brand.add_child(Box::new(logo));

            let mut brand_text = Container::new("wb-brand-text");
            brand_text.base.layout = Layout::flex_col().gap(2.0).align(Align::Stretch);
            brand_text.base.style = Style::default()
                .background(Rgba::TRANSPARENT)
                .padding(Padding::all(0.0))
                .corner_radius(0.0);
            brand_text.add_child(Box::new(
                Label::new("wb-brand-name", "个人工作台")
                    .with_text_size(16.0)
                    .with_foreground(text_primary(false)),
            ));
            brand_text.add_child(Box::new(
                Label::new("wb-brand-sub", "Personal Workbench")
                    .with_text_size(12.0)
                    .with_foreground(text_secondary(false)),
            ));
            brand.add_child(Box::new(brand_text));
            sidebar.add_child(Box::new(brand));

            // 导航项
            let nav_names = ["概览", "待办", "笔记", "设置"];
            for (i, name) in nav_names.iter().enumerate() {
                let nav_id = format!("wb-nav-{i}");
                let active = i == 0;
                let mut item = Container::new(&nav_id);
                item.base.layout = Layout::flex_row().gap(12.0).align(Align::Center);
                let (bg, hover_bg, press_bg) = if active {
                    (
                        qingcheng::flame::C50,
                        qingcheng::flame::C100,
                        qingcheng::flame::C200,
                    )
                } else {
                    (
                        Rgba::TRANSPARENT,
                        qingcheng::neutral::C100,
                        qingcheng::neutral::C200,
                    )
                };
                let name_color = if active {
                    qingcheng::flame::C700
                } else {
                    qingcheng::neutral::C600
                };
                item.base.style = Style::default()
                    .background(bg)
                    .hover_background(hover_bg)
                    .active_background(press_bg)
                    .corner_radius(8.0)
                    .padding(Padding::symmetric(12.0, 10.0));

                let mut nav_text = Container::new(&format!("{nav_id}-text"));
                nav_text.base.layout = Layout::flex_col().gap(2.0).align(Align::Stretch);
                nav_text.base.style = Style::default()
                    .background(Rgba::TRANSPARENT)
                    .padding(Padding::all(0.0))
                    .corner_radius(0.0);
                nav_text.add_child(Box::new(
                    Label::new(&format!("{nav_id}-name"), *name)
                        .with_text_size(14.0)
                        .with_foreground(name_color),
                ));
                item.add_child(Box::new(nav_text));

                // 点击切换页面
                let ui_click = ui.clone();
                let page_idx = i;
                let cp = current_page.clone();
                let id_dark_clone = is_dark.clone();
                let ts_clone = todo_state.clone();
                item = item.clickable().on_click(move || {
                    *cp.lock().unwrap() = page_idx;
                    ui_click.set_visible("wb-page-overview", page_idx == 0);
                    ui_click.set_visible("wb-page-todo", page_idx == 1);
                    ui_click.set_visible("wb-page-notes", page_idx == 2);
                    ui_click.set_visible("wb-page-settings", page_idx == 3);
                    apply_theme(&ui_click, *id_dark_clone.lock().unwrap(), page_idx);
                    if page_idx == 0 {
                        update_overview_stats(&ui_click, &ts_clone);
                    }
                });

                sidebar.add_child(Box::new(item));
            }

            root.add_child(Box::new(sidebar));

            // ===== 内容区 =====
            let mut content = Container::new("wb-content");
            content.base.size = Size::new(1.0, 0.0);
            content.base.layout = Layout::stack(Align::Stretch);
            content.base.style = Style::default()
                .background(bg_primary(false))
                .padding(Padding::all(24.0))
                .corner_radius(0.0);

            // ===== 页面 1：概览 =====
            let mut page_overview = Container::new("wb-page-overview");
            page_overview.base.layout = Layout::flex_col().gap(16.0).align(Align::Stretch);
            page_overview.base.style = Style::default()
                .background(Rgba::TRANSPARENT)
                .padding(Padding::all(0.0))
                .corner_radius(0.0);

            // 问候卡片
            let mut greeting_card = Container::new("wb-ov-greeting");
            greeting_card.base.layout = Layout::flex_col().gap(8.0).align(Align::Stretch);
            greeting_card.base.style = qingcheng_card().padding(Padding::all(24.0));
            let greet = greeting_str();
            let date = date_str();
            greeting_card.add_child(Box::new(
                Label::new("wb-ov-title", &greet)
                    .with_text_size(28.0)
                    .with_foreground(text_primary(false)),
            ));
            greeting_card.add_child(Box::new(
                Label::new("wb-ov-subtitle", &date)
                    .with_text_size(14.0)
                    .with_foreground(text_secondary(false)),
            ));
            page_overview.add_child(Box::new(greeting_card));

            // 统计卡片网格
            let mut stats_grid =
                Container::new("wb-ov-stats").with_layout(Layout::flex_row().gap(16.0));
            stats_grid.base.style = Style::default()
                .background(Rgba::TRANSPARENT)
                .padding(Padding::all(0.0))
                .corner_radius(0.0);

            // 卡片 1：待办总数
            let mut card_todo = Container::new("wb-ov-card-todo");
            card_todo.base.layout = Layout::flex_col().gap(8.0).align(Align::Stretch);
            card_todo.base.style = qingcheng_card().padding(Padding::all(20.0));
            card_todo.add_child(Box::new(
                Label::new("wb-ov-card-todo-title", "待办总数")
                    .with_text_size(13.0)
                    .with_foreground(text_secondary(false)),
            ));
            let todo_count = format!("{}", todo_state.lock().unwrap().len());
            card_todo.add_child(Box::new(
                Label::new("wb-ov-card-todo-value", &todo_count)
                    .with_text_size(32.0)
                    .with_foreground(qingcheng::flame::C500),
            ));
            card_todo.add_child(Box::new(
                Label::new("wb-ov-card-todo-desc", "今日待办")
                    .with_text_size(12.0)
                    .with_foreground(text_tertiary(false)),
            ));
            stats_grid.add_child(Box::new(card_todo));

            // 卡片 2：已完成
            let mut card_done = Container::new("wb-ov-card-done");
            card_done.base.layout = Layout::flex_col().gap(8.0).align(Align::Stretch);
            card_done.base.style = qingcheng_card().padding(Padding::all(20.0));
            card_done.add_child(Box::new(
                Label::new("wb-ov-card-done-title", "已完成")
                    .with_text_size(13.0)
                    .with_foreground(text_secondary(false)),
            ));
            let done_count = format!(
                "{}",
                todo_state.lock().unwrap().iter().filter(|t| t.done).count()
            );
            card_done.add_child(Box::new(
                Label::new("wb-ov-card-done-value", &done_count)
                    .with_text_size(32.0)
                    .with_foreground(qingcheng::flame::C500),
            ));
            card_done.add_child(Box::new(
                Label::new("wb-ov-card-done-desc", "完成率 0%")
                    .with_text_size(12.0)
                    .with_foreground(text_tertiary(false)),
            ));
            stats_grid.add_child(Box::new(card_done));

            // 卡片 3：高优先级
            let mut card_high = Container::new("wb-ov-card-high");
            card_high.base.layout = Layout::flex_col().gap(8.0).align(Align::Stretch);
            card_high.base.style = qingcheng_card().padding(Padding::all(20.0));
            card_high.add_child(Box::new(
                Label::new("wb-ov-card-high-title", "高优先级")
                    .with_text_size(13.0)
                    .with_foreground(text_secondary(false)),
            ));
            let high_count = format!(
                "{}",
                todo_state
                    .lock()
                    .unwrap()
                    .iter()
                    .filter(|t| t.priority == 2 && !t.done)
                    .count()
            );
            card_high.add_child(Box::new(
                Label::new("wb-ov-card-high-value", &high_count)
                    .with_text_size(32.0)
                    .with_foreground(qingcheng::flame::C500),
            ));
            card_high.add_child(Box::new(
                Label::new("wb-ov-card-high-desc", "需优先处理")
                    .with_text_size(12.0)
                    .with_foreground(text_tertiary(false)),
            ));
            stats_grid.add_child(Box::new(card_high));

            page_overview.add_child(Box::new(stats_grid));
            content.add_child(Box::new(page_overview));

            // ===== 页面 2：待办 =====
            let mut page_todo = Container::new("wb-page-todo");
            page_todo.base.layout = Layout::flex_col().gap(16.0).align(Align::Stretch);
            page_todo.base.style = Style::default()
                .background(Rgba::TRANSPARENT)
                .padding(Padding::all(0.0))
                .corner_radius(0.0);
            page_todo.set_visible(false);

            // 标题栏
            let mut todo_header = Container::new("wb-todo-header").with_layout(
                Layout::flex_row()
                    .justify(Justify::SpaceBetween)
                    .align(Align::Center),
            );
            let mut todo_header_left = Container::new("wb-todo-header-left")
                .with_layout(Layout::flex_col().gap(4.0).align(Align::Start));
            todo_header_left.add_child(Box::new(
                Label::new("wb-todo-title", "待办清单")
                    .with_text_size(24.0)
                    .with_foreground(text_primary(false)),
            ));
            todo_header_left.add_child(Box::new(
                Label::new("wb-todo-subtitle", "记录要做的事，按优先级管理")
                    .with_text_size(13.0)
                    .with_foreground(text_secondary(false)),
            ));
            todo_header.add_child(Box::new(todo_header_left));
            let todo_count_text = format!("共 {} 项", todo_state.lock().unwrap().len());
            todo_header.add_child(Box::new(
                Label::new("wb-todo-count", &todo_count_text)
                    .with_text_size(13.0)
                    .with_foreground(text_secondary(false)),
            ));
            page_todo.add_child(Box::new(todo_header));

            // 添加表单卡片
            let mut form_card = Container::new("wb-todo-form-card")
                .with_layout(Layout::flex_col().gap(12.0).align(Align::Stretch));
            form_card.base.style = qingcheng_card().padding(Padding::all(20.0));

            let mut form_row = Container::new("wb-todo-form-row")
                .with_layout(Layout::flex_row().gap(12.0).align(Align::Center));

            let nt = new_todo_text.clone();
            let mut input = Input::new("wb-todo-input", "输入待办内容，回车或点击添加…")
                .with_rect(0.0, 0.0, 0.0, 40.0)
                .on_change(move |v| *nt.lock().unwrap() = v.to_string());
            input.base.style = qingcheng_input();
            form_row.add_child(Box::new(input));

            let np = new_todo_priority.clone();
            let select = Select::new("wb-todo-priority", "优先级")
                .with_options(vec![
                    SelectOption::new("0", "低"),
                    SelectOption::new("1", "中"),
                    SelectOption::new("2", "高"),
                ])
                .with_selected(1)
                .with_rect(0.0, 0.0, 120.0, 40.0)
                .on_change(move |v| *np.lock().unwrap() = v.parse::<u8>().unwrap_or(1));
            form_row.add_child(Box::new(select));

            let st = todo_state.clone();
            let nt2 = new_todo_text.clone();
            let np2 = new_todo_priority.clone();
            let nid = next_id.clone();
            let ui_add = ui.clone();
            let ts_add = todo_state.clone();
            let mut add_btn = Button::new("wb-todo-add", "添加").with_rect(0.0, 0.0, 90.0, 40.0);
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
                    ui_add.remove_child("wb-todo-scroll", "wb-empty-hint");
                }
                let todo = Todo {
                    id: id.clone(),
                    text,
                    priority,
                    done: false,
                };
                let ui_row = ui_add.clone();
                let st_row = st.clone();
                ui_add.add_child("wb-todo-scroll", move || {
                    build_todo_row(todo, &ui_row, &st_row)
                });
                ui_add.set_value("wb-todo-input", "");
                ui_add.scroll_to_child("wb-todo-scroll", id);
                ui_add.set_text(
                    "wb-todo-count",
                    format!("共 {} 项", st.lock().unwrap().len()),
                );
                update_overview_stats(&ui_add, &ts_add);
                ui_add.toast("已添加", ToastType::Success);
            });
            form_row.add_child(Box::new(add_btn));
            form_card.add_child(Box::new(form_row));
            page_todo.add_child(Box::new(form_card));

            // 列表卡片
            let mut list_card = Container::new("wb-todo-list-card")
                .with_layout(Layout::flex_col().gap(12.0).align(Align::Stretch));
            list_card.base.style = qingcheng_card().padding(Padding::all(20.0));

            let mut scroll = ScrollContainer::new("wb-todo-scroll").with_rect(0.0, 0.0, 0.0, 400.0);
            scroll.base.layout = Layout::flex_col().gap(10.0).align(Align::Stretch);
            list_card.add_child(Box::new(scroll));

            // 初始内容
            let st_init = todo_state.clone();
            let ui_init = ui.clone();
            if st_init.lock().unwrap().is_empty() {
                ui_init.add_child("wb-todo-scroll", empty_hint);
            } else {
                let initial: Vec<Todo> = st_init.lock().unwrap().clone();
                for todo in initial {
                    let t = todo.clone();
                    let ui_row = ui_init.clone();
                    let st_row = st_init.clone();
                    ui_init.add_child("wb-todo-scroll", move || {
                        build_todo_row(t, &ui_row, &st_row)
                    });
                }
            }

            page_todo.add_child(Box::new(list_card));
            content.add_child(Box::new(page_todo));

            // ===== 页面 3：笔记 =====
            let mut page_notes = Container::new("wb-page-notes");
            page_notes.base.layout = Layout::flex_col().gap(16.0).align(Align::Stretch);
            page_notes.base.style = Style::default()
                .background(Rgba::TRANSPARENT)
                .padding(Padding::all(0.0))
                .corner_radius(0.0);
            page_notes.set_visible(false);

            // 标题栏
            let mut notes_header = Container::new("wb-notes-header").with_layout(
                Layout::flex_row()
                    .justify(Justify::SpaceBetween)
                    .align(Align::Center),
            );
            let mut notes_header_left = Container::new("wb-notes-header-left")
                .with_layout(Layout::flex_col().gap(4.0).align(Align::Start));
            notes_header_left.add_child(Box::new(
                Label::new("wb-notes-title", "笔记")
                    .with_text_size(24.0)
                    .with_foreground(text_primary(false)),
            ));
            notes_header_left.add_child(Box::new(
                Label::new("wb-notes-subtitle", "记录灵感与想法")
                    .with_text_size(13.0)
                    .with_foreground(text_secondary(false)),
            ));
            notes_header.add_child(Box::new(notes_header_left));
            page_notes.add_child(Box::new(notes_header));

            // 笔记卡片
            let mut notes_card = Container::new("wb-notes-card")
                .with_layout(Layout::flex_col().gap(12.0).align(Align::Stretch));
            notes_card.base.style = qingcheng_card().padding(Padding::all(20.0));

            // 标题输入框
            let nt_val = note_title_val.clone();
            let mut title_input = Input::new("wb-note-title", "笔记标题")
                .with_rect(0.0, 0.0, 0.0, 40.0)
                .with_value(note_title_val.lock().unwrap().as_str())
                .on_change(move |v| *nt_val.lock().unwrap() = v.to_string());
            title_input.base.style = qingcheng_input();
            notes_card.add_child(Box::new(title_input));

            // 正文编辑器
            let nb_val = note_body_val.clone();
            let mut editor =
                TextEditor::new("wb-note-body", note_body_val.lock().unwrap().as_str())
                    .with_size(0.0, 300.0)
                    .on_change(move |v| {
                        *nb_val.lock().unwrap() = v.clone();
                    });
            editor.base.style = Style::default()
                .background(bg_secondary(false))
                .foreground(text_primary(false))
                .corner_radius(8.0)
                .border(Border::new(1.0, border_default(false)))
                .padding(Padding::all(12.0));
            notes_card.add_child(Box::new(editor));

            // 保存按钮
            let ns = note_state.clone();
            let nt2 = note_title_val.clone();
            let nb2 = note_body_val.clone();
            let ui_save = ui.clone();
            let sn_save = selected_note.clone();
            let mut save_btn =
                Button::new("wb-note-save", "保存笔记").with_rect(0.0, 0.0, 120.0, 40.0);
            save_btn.base.style = qingcheng_flame();
            save_btn = save_btn.on_click(move || {
                let title = nt2.lock().unwrap().clone();
                let body = nb2.lock().unwrap().clone();
                if let Ok(mut s) = ns.lock() {
                    // 保存永远新建
                    s.push(Note {
                        title: title.clone(),
                        body: body.clone(),
                    });
                    save_notes(&s);
                }
                // 直接追加一条到列表，不删旧条目（只增不减）
                let count = ns.lock().unwrap().len();
                let t = title.clone();
                let ui_row = ui_save.clone();
                let ns2 = ns.clone();
                let sn2 = sn_save.clone();
                let nt3 = nt2.clone();
                let nb3 = nb2.clone();
                ui_save.add_child("wb-note-list", move || {
                    build_note_item(t, count - 1, false, &ui_row, &ns2, &sn2, &nt3, &nb3)
                });
                // 清空编辑器
                *nt2.lock().unwrap() = String::new();
                *nb2.lock().unwrap() = String::new();
                ui_save.set_value("wb-note-title", "");
                ui_save.set_text("wb-note-body", "");
                ui_save.toast("笔记已保存", ToastType::Success);
            });
            notes_card.add_child(Box::new(save_btn));

            page_notes.add_child(Box::new(notes_card));

            // 已保存笔记列表
            let mut list_header = Container::new("wb-note-list-header");
            list_header.base.layout = Layout::flex_col().gap(4.0).align(Align::Start);
            list_header.base.style = Style::default()
                .background(Rgba::TRANSPARENT)
                .padding(Padding::all(0.0));
            list_header.add_child(Box::new(
                Label::new("wb-note-list-title", "已保存笔记")
                    .with_text_size(14.0)
                    .with_foreground(text_secondary(false)),
            ));
            page_notes.add_child(Box::new(list_header));

            let note_list_scroll = ScrollContainer::new("wb-note-list")
                .with_layout(Layout::flex_col().gap(4.0).align(Align::Stretch))
                .with_size(0.0, 160.0);
            page_notes.add_child(Box::new(note_list_scroll));

            // 初始笔记列表
            rebuild_note_list(
                &ui,
                &note_state,
                &selected_note,
                &note_title_val,
                &note_body_val,
            );

            content.add_child(Box::new(page_notes));

            // ===== 页面 4：设置 =====
            let mut page_settings = Container::new("wb-page-settings");
            page_settings.base.layout = Layout::flex_col().gap(16.0).align(Align::Stretch);
            page_settings.base.style = Style::default()
                .background(Rgba::TRANSPARENT)
                .padding(Padding::all(0.0))
                .corner_radius(0.0);
            page_settings.set_visible(false);

            // 标题栏
            let mut settings_header = Container::new("wb-settings-header").with_layout(
                Layout::flex_row()
                    .justify(Justify::SpaceBetween)
                    .align(Align::Center),
            );
            let mut settings_header_left = Container::new("wb-settings-header-left")
                .with_layout(Layout::flex_col().gap(4.0).align(Align::Start));
            settings_header_left.add_child(Box::new(
                Label::new("wb-settings-title", "设置")
                    .with_text_size(24.0)
                    .with_foreground(text_primary(false)),
            ));
            settings_header_left.add_child(Box::new(
                Label::new("wb-settings-subtitle", "主题与数据管理")
                    .with_text_size(13.0)
                    .with_foreground(text_secondary(false)),
            ));
            settings_header.add_child(Box::new(settings_header_left));
            page_settings.add_child(Box::new(settings_header));

            // 主题切换卡片
            let mut theme_card = Container::new("wb-settings-card-theme")
                .with_layout(Layout::flex_col().gap(16.0).align(Align::Stretch));
            theme_card.base.style = qingcheng_card().padding(Padding::all(20.0));

            let mut theme_head = Container::new("wb-theme-head")
                .with_layout(Layout::flex_row().gap(12.0).align(Align::Center));
            theme_head.add_child(Box::new(
                Label::new("wb-theme-label", "主题模式")
                    .with_text_size(16.0)
                    .with_foreground(text_primary(false)),
            ));
            theme_card.add_child(Box::new(theme_head));

            let mut theme_btns = Container::new("wb-theme-btns")
                .with_layout(Layout::flex_row().gap(12.0).align(Align::Center));

            // 浅色按钮
            let ui_t = ui.clone();
            let id_dark = is_dark.clone();
            let cp = current_page.clone();
            let mut light_btn =
                Button::new("wb-theme-light", "浅色").with_rect(0.0, 0.0, 100.0, 40.0);
            light_btn.base.style = qingcheng_ghost();
            light_btn = light_btn.on_click(move || {
                *id_dark.lock().unwrap() = false;
                ui_t.set_theme(Theme::Light);
                let page = *cp.lock().unwrap();
                apply_theme(&ui_t, false, page);
                ui_t.toast("已切换到浅色主题", ToastType::Info);
            });
            theme_btns.add_child(Box::new(light_btn));

            // 暗色按钮
            let ui_t2 = ui.clone();
            let id_dark2 = is_dark.clone();
            let cp2 = current_page.clone();
            let mut dark_btn =
                Button::new("wb-theme-dark", "暗色").with_rect(0.0, 0.0, 100.0, 40.0);
            dark_btn.base.style = qingcheng_flame();
            dark_btn = dark_btn.on_click(move || {
                *id_dark2.lock().unwrap() = true;
                ui_t2.set_theme(Theme::Dark);
                let page = *cp2.lock().unwrap();
                apply_theme(&ui_t2, true, page);
                ui_t2.toast("已切换到暗色主题", ToastType::Info);
            });
            theme_btns.add_child(Box::new(dark_btn));

            theme_card.add_child(Box::new(theme_btns));
            page_settings.add_child(Box::new(theme_card));

            // 数据管理卡片
            let mut data_card = Container::new("wb-settings-card-data")
                .with_layout(Layout::flex_col().gap(16.0).align(Align::Stretch));
            data_card.base.style = qingcheng_card().padding(Padding::all(20.0));

            let mut data_head = Container::new("wb-data-head")
                .with_layout(Layout::flex_row().gap(12.0).align(Align::Center));
            data_head.add_child(Box::new(
                Label::new("wb-data-label", "数据管理")
                    .with_text_size(16.0)
                    .with_foreground(text_primary(false)),
            ));
            data_card.add_child(Box::new(data_head));

            let mut data_btns = Container::new("wb-data-btns")
                .with_layout(Layout::flex_row().gap(12.0).align(Align::Center));

            // 清空待办
            let ts = todo_state.clone();
            let ui_clear = ui.clone();
            let mut clear_btn =
                Button::new("wb-data-clear", "清空待办").with_rect(0.0, 0.0, 120.0, 40.0);
            clear_btn.base.style = qingcheng_ghost();
            clear_btn = clear_btn.on_click(move || {
                if let Ok(mut s) = ts.lock() {
                    let ids: Vec<String> = s.iter().map(|t| t.id.clone()).collect();
                    s.clear();
                    save_todos(&s);
                    for id in &ids {
                        ui_clear.remove_descendant("wb-todo-scroll", id.clone());
                    }
                }
                ui_clear.add_child("wb-todo-scroll", empty_hint);
                ui_clear.set_text("wb-todo-count", "共 0 项".to_string());
                update_overview_stats(&ui_clear, &ts);
                ui_clear.toast("待办已清空", ToastType::Info);
            });
            data_btns.add_child(Box::new(clear_btn));

            // 重置笔记
            let ns = note_state.clone();
            let nt_val = note_title_val.clone();
            let nb_val = note_body_val.clone();
            let ui_reset = ui.clone();
            let sn_reset = selected_note.clone();
            let mut reset_btn =
                Button::new("wb-data-reset", "重置笔记").with_rect(0.0, 0.0, 120.0, 40.0);
            reset_btn.base.style = qingcheng_ghost();
            reset_btn = reset_btn.on_click(move || {
                if let Ok(mut s) = ns.lock() {
                    s.clear();
                    s.push(Note {
                        title: "无标题笔记".to_string(),
                        body: String::new(),
                    });
                    save_notes(&s);
                }
                *nt_val.lock().unwrap() = "无标题笔记".to_string();
                *nb_val.lock().unwrap() = String::new();
                *sn_reset.lock().unwrap() = 0;
                ui_reset.set_value("wb-note-title", "无标题笔记");
                ui_reset.set_text("wb-note-body", "");
                rebuild_note_list(&ui_reset, &ns, &sn_reset, &nt_val, &nb_val);
                ui_reset.toast("笔记已重置", ToastType::Info);
            });
            data_btns.add_child(Box::new(reset_btn));

            data_card.add_child(Box::new(data_btns));
            page_settings.add_child(Box::new(data_card));
            content.add_child(Box::new(page_settings));

            root.add_child(Box::new(content));
        },
    );
}
