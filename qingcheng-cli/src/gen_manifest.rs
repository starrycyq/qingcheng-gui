// gen-manifest — 从源码自动生成 api-manifest.json 的 components 和 styles.presets
//
// 用法：cargo run -p qingcheng-cli --bin gen-manifest
//
// 策略：
//   - 扫描 src/ui/widgets/*.rs，正则解析每个组件的 pub fn new(...) 签名、
//     builder 方法（with_*/on_*/range/value/with_options 等）、pub enum 变体
//   - 扫描 src/framework/style.rs，解析 pub fn qingcheng_* 预设
//   - 与现有 manifest merge：自动生成的 components/styles 覆盖，人工维护的
//     recipes/examples/design_principles/pitfalls 保留不动
//   - 人工字段（note/example/default_size/category）从源码注释和现有 manifest 合并

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

// ---------------------------------------------------------------------------
// 源码扫描
// ---------------------------------------------------------------------------

/// 识别文件里的主组件名。
///
/// 主组件的判定标志是 `impl_component_base!(<Name>` 或 `impl Component for <Name>`，
/// 这两种写法都表明 <Name> 是一个组件（辅助类型如 DialogManager/ToastManager
/// 不会有这两种 impl）。返回第一个匹配到的组件名。
fn extract_component_name(src: &str) -> Option<String> {
    // impl_component_base!(Button {
    for line in src.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("impl_component_base!(") {
            let name: String = rest
                .trim_start()
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() {
                return Some(name);
            }
        }
    }
    // impl Component for Button {
    for line in src.lines() {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("impl Component for ") {
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() {
                return Some(name);
            }
        }
    }
    None
}

/// 提取 `impl <TypeName> {` 块的完整内容（到匹配的 `}`）
/// 也会合并 `impl Component for <TypeName>` 和 `impl Interactive for <TypeName>` 块
fn extract_impl_body(src: &str, type_name: &str) -> String {
    let mut bodies = Vec::new();

    for needle in &[
        format!("impl {} {{", type_name),
        format!("impl Component for {} {{", type_name),
        format!("impl Interactive for {} {{", type_name),
    ] {
        let mut search_from = 0;
        while let Some(start) = src[search_from..].find(&needle.as_str()) {
            let abs_start = search_from + start + needle.len();
            if let Some(body) = extract_braced_block(&src[abs_start..]) {
                let body_len = body.len();
                bodies.push(body);
                search_from = abs_start + body_len;
            } else {
                break;
            }
        }
    }

    bodies.join("\n")
}

/// 从 ` {` 之后提取到匹配的 `}` 的内容（处理嵌套）
///
/// 调用约定：传入的字符串起点位于某个 `{` **之后**（即已经进入块内部），
/// 因此 depth 从 1 开始，遇到配对的 `}` 归零时返回块内全部内容。
///
/// 注意：只跟踪字符串字面量 `"`，不跟踪字符字面量 `'`。
/// 原因：Rust 里生命周期（`'static`、`'a`）远多于含花括号的字符字面量，
/// 把 `'` 当字符字面量起止会让 `'static` 之后的 `{}` 全部被忽略。
fn extract_braced_block(s: &str) -> Option<String> {
    let mut depth = 1i32;
    let mut in_str = false;
    let mut prev = '\0';
    let mut content = String::new();

    for ch in s.chars() {
        match ch {
            '"' if prev != '\\' => in_str = !in_str,
            '{' if !in_str => depth += 1,
            '}' if !in_str => {
                depth -= 1;
                if depth == 0 {
                    return Some(content);
                }
            }
            _ => {}
        }
        content.push(ch);
        prev = ch;
    }
    None
}

/// 从源码文件提取所有 `pub fn <name>(<args>)` 的签名
/// 返回 Vec<(fn_name, full_signature_without_pub)>
///
/// 会跳过泛型参数 `<...>`（如 `on_click<F: Fn() + 'static>(...)`），
/// 正确定位到参数列表的 `(`。
fn extract_pub_fns(src: &str) -> Vec<(String, String)> {
    let mut fns = Vec::new();
    for (i, line) in src.lines().enumerate() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("pub fn ") {
            // 函数名 = 前导标识符（遇到 `<` 或 `(` 或空格停止）
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if name.is_empty() {
                continue;
            }
            // 定位参数列表的 `(`：第一个处于 `<>` 深度 0 的 `(`
            let paren_offset = match find_params_paren_offset(rest) {
                Some(p) => p,
                None => continue,
            };
            // 签名可能跨行，收集到遇到 ) 为止
            let mut sig = String::new();
            let after_paren = &rest[paren_offset..];
            if let Some(close) = find_closing_paren(after_paren) {
                sig = format!("{}{}", &rest[..paren_offset], &after_paren[..=close]);
            } else {
                // 跨行：从当前行开始往下找
                let mut buf = rest.to_string();
                let mut found = false;
                for next_line in src.lines().skip(i + 1) {
                    buf.push(' ');
                    buf.push_str(next_line.trim());
                    if let Some(close) = find_closing_paren(&buf[paren_offset..]) {
                        sig = buf[..paren_offset + close + 1].to_string();
                        found = true;
                        break;
                    }
                }
                if !found {
                    sig = rest.trim_end_matches('{').trim().to_string();
                }
            }
            // 去掉可能的 { 和返回类型中的多余空格
            sig = sig.trim().to_string();
            fns.push((name, sig));
        }
    }
    fns
}

/// 在 `rest`（`pub fn ` 之后的内容）里定位参数列表的 `(`。
/// 跳过泛型 `<...>` 块，返回第一个处于 `<>` 深度 0 的 `(` 的字节偏移。
fn find_params_paren_offset(rest: &str) -> Option<usize> {
    let mut angle_depth = 0i32;
    let mut in_str = false;
    let mut prev = '\0';
    for (idx, ch) in rest.char_indices() {
        match ch {
            '"' if prev != '\\' => in_str = !in_str,
            '<' if !in_str => angle_depth += 1,
            '>' if !in_str => angle_depth -= 1,
            '(' if !in_str && angle_depth == 0 => return Some(idx),
            _ => {}
        }
        prev = ch;
    }
    None
}

/// 在 `...( ...` 里找到第一个匹配的闭合括号位置（处理嵌套）
fn find_closing_paren(s: &str) -> Option<usize> {
    let mut depth = 0i32;
    let mut in_str = false;
    let mut prev = '\0';
    for (idx, ch) in s.char_indices() {
        match ch {
            '"' if prev != '\\' => in_str = !in_str,
            '(' if !in_str => depth += 1,
            ')' if !in_str => {
                depth -= 1;
                if depth == 0 {
                    return Some(idx);
                }
            }
            _ => {}
        }
        prev = ch;
    }
    None
}

/// 提取 `pub enum Name { ... }` 的所有变体名
fn extract_enum_variants(src: &str, enum_name: &str) -> Vec<String> {
    let mut variants = Vec::new();
    let needle = format!("pub enum {} {{", enum_name);
    if let Some(start) = src.find(&needle) {
        let body_start = start + needle.len();
        if let Some(end) = src[body_start..].find('}') {
            let body = &src[body_start..body_start + end];
            for line in body.lines() {
                let l = line.trim();
                if l.is_empty() {
                    continue;
                }
                // 去掉注释和 #[allow] 属性
                let l = if let Some(c) = l.find("//") {
                    &l[..c]
                } else {
                    l
                };
                let l = l.trim();
                if l.starts_with('#') {
                    continue;
                }
                // 变体名：取第一个标识符
                let name: String = l
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                if !name.is_empty() {
                    variants.push(name);
                }
            }
        }
    }
    variants
}

/// 判断一个文件里的 struct 是否是组件（有 impl Component 或 impl_component_base! 宏）
fn is_component_file(src: &str) -> bool {
    src.contains("impl_component_base!")
        || src.contains("impl Component for")
        || src.contains("impl Interactive for")
}

// ---------------------------------------------------------------------------
// 组件元信息（人工补充，源码无法推断的部分）
// ---------------------------------------------------------------------------

/// 组件的分类、默认尺寸、备注、示例 —— 这些无法从源码自动推断，
/// 由本表提供。new 签名和 builders 自动从源码解析。
fn component_meta(name: &str) -> Value {
    match name {
        "Button" => json!({
            "category": "基础",
            "default_size": "120x40",
            "note": "默认用 qingcheng_flame() 预设样式，自带涟漪动画",
            "example": "let btn = Button::new(\"btn\", \"点我\").with_rect(0.0, 0.0, 120.0, 40.0).on_click(|| println!(\"hi\"));"
        }),
        "Label" => json!({
            "category": "基础",
            "default_size": "自适应文本",
            "note": "支持多行、省略号、对齐。文本测量自动缓存",
            "example": "let label = Label::new(\"title\", \"标题\").with_text_size(24.0).with_foreground(Rgba::WHITE);"
        }),
        "Input" => json!({
            "category": "基础",
            "default_size": "200x36",
            "note": "支持 IME 中文输入法、光标闪烁、占位符动画。回调参数是 &str",
            "example": "let input = Input::new(\"email\", \"邮箱\").with_rect(0.0, 0.0, 240.0, 36.0).on_change(|v| println!(\"{}\", v));"
        }),
        "Checkbox" => json!({
            "category": "基础",
            "default_size": "自适应",
            "note": "回调参数是 bool 表示是否勾选",
            "example": "let cb = Checkbox::new(\"agree\", \"同意条款\").on_toggle(|c| println!(\"{}\", c));"
        }),
        "Slider" => json!({
            "category": "基础",
            "default_size": "200x36",
            "note": "回调参数是 f32 当前值。range 设范围，value 设初始值，自动钳制到 [min, max]",
            "example": "let slider = Slider::new(\"vol\").range(0.0, 100.0).value(50.0).with_rect(0.0, 0.0, 0.0, 36.0).on_change(|v| println!(\"{}\", v));"
        }),
        "Select" => json!({
            "category": "基础",
            "default_size": "200x36",
            "note": "回调参数是选中项的 value(&str)。SelectOption::new(value, label) 注意 value 在前",
            "example": "let sel = Select::new(\"city\", \"请选择\").with_options(vec![SelectOption::new(\"bj\", \"北京\")]).on_change(|v| println!(\"{}\", v));"
        }),
        "Container" => json!({
            "category": "容器",
            "default_size": "0x0（由子组件撑开）",
            "note": "布局父容器。flex_col 为默认布局。子组件必须 Box::new() 后 add_child",
            "example": "let mut row = Container::new(\"row\").with_layout(Layout::flex_row().gap(12.0)); row.add_child(Box::new(btn));"
        }),
        "ScrollContainer" => json!({
            "category": "容器",
            "default_size": "需显式 with_rect",
            "note": "支持鼠标滚轮 + 拖拽滚动条。内容超出视口时自动出现滚动条",
            "example": "let mut sc = ScrollContainer::new(\"list\").with_rect(0.0, 0.0, 300.0, 400.0);"
        }),
        "Tabs" => json!({
            "category": "容器",
            "default_size": "自适应",
            "note": "with_tabs 定义标签栏（TabItem 只有 id + label），内容面板通过 add_child 按顺序挂载（与 TabItem 顺序一一对应）。TabsPosition: Top/Left/Right/Bottom。TabsType: Line/Card/Pill/Button",
            "example": "let mut tabs = Tabs::new(\"nav\").with_tabs(vec![TabItem::new(\"tab-home\", \"首页\")]).with_position(TabsPosition::Top); tabs.add_child(Box::new(home_content));"
        }),
        "Dialog" => json!({
            "category": "反馈",
            "default_size": "模态居中",
            "note": "通过 DialogManager 管理，不直接 add_child。DialogType: Info/Warning/Error/Success。DialogButton::new(label, action)",
            "example": "let d = Dialog::new(\"confirm\", \"确认\", \"删除吗？\").with_type(DialogType::Warning);"
        }),
        "Toast" => json!({
            "category": "反馈",
            "default_size": "自适应",
            "note": "通过 ToastManager 管理：toast_manager.show(Toast::new(...))。ToastType: Info/Success/Warning/Error",
            "example": "toast_manager.show(Toast::new(\"t1\", \"保存成功\", ToastType::Success));"
        }),
        "Badge" => json!({
            "category": "反馈",
            "default_size": "自适应",
            "note": "BadgeVariant: Default/Primary/Success/Warning/Error/Info。BadgeShape: Rounded/Pill/Square/Dot",
            "example": "let badge = Badge::new(\"new\", \"NEW\").with_variant(BadgeVariant::Error);"
        }),
        "Image" => json!({
            "category": "媒体",
            "default_size": "需显式 with_rect",
            "note": "支持 PNG/JPEG/BMP。注意：没有 new，用 from_file(path) 或 from_bytes(data, name) 构造，id 自动取自 path/name。ImageFit: Fill/Contain/Cover/None",
            "example": "let img = Image::from_file(\"./logo.png\").with_rect(0.0, 0.0, 100.0, 100.0).with_fit(ImageFit::Contain);"
        }),
        _ => json!({
            "category": "其他",
            "default_size": "自适应",
            "note": "",
            "example": ""
        }),
    }
}

/// 组件对应的枚举类名 → 需要扫描的 enum 名列表
fn component_enums(name: &str) -> Vec<&'static str> {
    match name {
        "Badge" => vec!["BadgeVariant", "BadgeShape"],
        "Tabs" => vec!["TabsType", "TabsPosition"],
        "Dialog" => vec!["DialogType"],
        "Toast" => vec!["ToastType"],
        "Image" => vec!["ImageFit"],
        _ => vec![],
    }
}

/// 被认为是 builder 方法的前缀/名称
fn is_builder_method(name: &str) -> bool {
    name.starts_with("with_")
        || name.starts_with("on_")
        || matches!(
            name,
            "range" | "value" | "checked" | "clickable" | "add_child"
                | "remove_child" | "add_button" | "with_tabs" | "with_options"
        )
}

/// 被认为是构造方法的名称（new 之外，SelectOption 等辅助类型也有 new）
fn is_constructor(name: &str) -> bool {
    name == "new"
}

// ---------------------------------------------------------------------------
// 主逻辑
// ---------------------------------------------------------------------------

fn find_project_root() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut p = cwd.as_path();
    loop {
        if p.join("docs").join("api-manifest.json").exists() {
            return p.to_path_buf();
        }
        if let Some(parent) = p.parent() {
            p = parent;
        } else {
            break;
        }
    }
    cwd
}

fn generate_components(root: &Path) -> Vec<Value> {
    let widgets_dir = root.join("src").join("ui").join("widgets");
    let mut entries: Vec<_> = fs::read_dir(&widgets_dir)
        .unwrap_or_else(|e| panic!("read widgets dir failed: {}", e))
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().map(|e| e == "rs").unwrap_or(false))
        .collect();
    entries.sort();

    let mut components = Vec::new();

    for file in entries {
        let src = match fs::read_to_string(&file) {
            Ok(s) => s,
            Err(_) => continue,
        };
        if !is_component_file(&src) {
            continue;
        }

        // 识别主组件名：有 impl_component_base! 或 impl Component for 的那个
        let main_struct = extract_component_name(&src);
        let component_name = match main_struct {
            Some(name) => name,
            None => continue,
        };

        // 在 `impl <ComponentName> {` 块内找 new 和 builder
        let impl_body = extract_impl_body(&src, &component_name);
        if impl_body.is_empty() {
            continue;
        }
        let fns = extract_pub_fns(&impl_body);

        // 找构造函数：优先 new，否则回退到第一个非 builder 的 pub fn
        // （如 Image 没有 new，主构造是 from_file(path)）
        let new_fn = fns
            .iter()
            .find(|(n, _)| is_constructor(n))
            .or_else(|| fns.iter().find(|(n, _)| !is_builder_method(n)));
        let (new_name, new_sig) = match new_fn {
            Some((n, s)) => (n.clone(), s.clone()),
            None => continue,
        };

        // 收集 builder 方法
        // 用已解析好的方法名 n（干净标识符，不含泛型），只从 sig 里取参数列表。
        let mut builders: Vec<String> = fns
            .iter()
            .filter(|(n, _)| is_builder_method(n) && n != &new_name)
            .map(|(n, s)| {
                let paren_offset = find_params_paren_offset(s).unwrap_or_else(|| s.len());
                let args = s.get(paren_offset..).unwrap_or("()");
                format!("{}{}", n, simplify_args(args))
            })
            .collect();
        builders.sort();
        builders.dedup();

        // 扫描枚举变体（如果组件有关联枚举）
        let mut enum_notes = Vec::new();
        for enum_name in component_enums(&component_name) {
            let variants = extract_enum_variants(&src, enum_name);
            if !variants.is_empty() {
                enum_notes.push(format!("{}: {}", enum_name, variants.join("/")));
            }
        }

        // 合并人工元信息
        let mut meta = component_meta(&component_name);
        let meta_obj = meta.as_object_mut().unwrap();

        // 构造 new_signature
        let new_signature = format!("{}::{}", component_name, new_sig);

        // events: 从 builder 里推断（on_* 方法），取方法名（`<` 或 `(` 之前的部分）
        let events: Vec<String> = builders
            .iter()
            .filter(|b| b.starts_with("on_"))
            .map(|b| {
                b.split(|c| c == '<' || c == '(')
                    .next()
                    .unwrap_or("")
                    .to_string()
            })
            .collect();

        let mut comp = Map::new();
        comp.insert("name".to_string(), json!(component_name));
        comp.insert("category".to_string(), meta_obj.remove("category").unwrap());
        comp.insert(
            "new_signature".to_string(),
            json!(new_signature),
        );
        comp.insert(
            "default_size".to_string(),
            meta_obj.remove("default_size").unwrap(),
        );
        comp.insert("builders".to_string(), json!(builders));
        comp.insert("events".to_string(), json!(events));
        comp.insert("note".to_string(), meta_obj.remove("note").unwrap());
        comp.insert(
            "example".to_string(),
            meta_obj.remove("example").unwrap(),
        );

        components.push(Value::Object(comp));
    }

    components
}

/// 简化参数列表：去掉类型里的生命周期和泛型约束，保留可读形式
fn simplify_args(args: &str) -> String {
    // 去掉 outer ( )
    let inner = &args[1..args.len().saturating_sub(1)];
    // 按逗号分割（顶层）
    let mut parts = Vec::new();
    let mut depth = 0;
    let mut buf = String::new();
    for ch in inner.chars() {
        match ch {
            '(' | '<' | '[' => {
                depth += 1;
                buf.push(ch);
            }
            ')' | '>' | ']' => {
                depth -= 1;
                buf.push(ch);
            }
            ',' if depth == 0 => {
                parts.push(buf.trim().to_string());
                buf.clear();
            }
            _ => buf.push(ch),
        }
    }
    if !buf.trim().is_empty() {
        parts.push(buf.trim().to_string());
    }
    // 每个 part: 取 "名: 类型" 形式，去掉 where 子句等
    let simplified: Vec<String> = parts
        .iter()
        .map(|p| {
            // 去掉 mut
            let p = p.trim_start_matches("mut ");
            // 如果是 `self` 或 `&self`，跳过
            if p == "self" || p == "&self" || p == "&mut self" {
                return String::new();
            }
            p.to_string()
        })
        .filter(|p| !p.is_empty())
        .collect();
    format!("({})", simplified.join(", "))
}

fn generate_presets(root: &Path) -> Vec<Value> {
    let style_path = root.join("src").join("framework").join("style.rs");
    let src = fs::read_to_string(&style_path).unwrap_or_default();
    let fns = extract_pub_fns(&src);

    let descs: BTreeMap<&str, &str> = [
        ("qingcheng_flame", "火焰主色按钮（橙）"),
        ("qingcheng_growth", "生长绿色按钮"),
        ("qingcheng_brand", "品牌蓝色按钮"),
        ("qingcheng_ghost", "幽灵描边按钮（透明底）"),
        ("qingcheng_card", "卡片容器（圆角+阴影+边框）"),
        ("qingcheng_input", "输入框样式"),
    ]
    .into_iter()
    .collect();

    fns.iter()
        .filter(|(n, _)| n.starts_with("qingcheng_"))
        .map(|(n, _)| {
            let desc = descs.get(n.as_str()).copied().unwrap_or("");
            let usage = if n == "qingcheng_card" {
                format!("container.base.style = {}();", n)
            } else if n == "qingcheng_input" {
                format!("input.base.style = {}();", n)
            } else {
                format!("btn.base.style = {}();", n)
            };
            json!({
                "name": n,
                "usage": usage,
                "desc": desc,
            })
        })
        .collect()
}

fn main() {
    let root = find_project_root();
    let manifest_path = root.join("docs").join("api-manifest.json");

    eprintln!("project root: {}", root.display());
    eprintln!("scanning src/ui/widgets/*.rs ...");

    let components = generate_components(&root);
    eprintln!("  found {} components", components.len());

    eprintln!("scanning src/framework/style.rs for presets ...");
    let presets = generate_presets(&root);
    eprintln!("  found {} presets", presets.len());

    // 读取现有 manifest，保留人工部分
    let existing = fs::read_to_string(&manifest_path)
        .expect("read existing manifest failed");
    let mut manifest: Value =
        serde_json::from_str(&existing).expect("parse existing manifest failed");

    let obj = manifest.as_object_mut().unwrap();
    obj.insert("components".to_string(), Value::Array(components));

    // 更新 styles.presets（保留 construction 和 colors）
    if let Some(styles) = obj.get_mut("styles").and_then(|v| v.as_object_mut()) {
        styles.insert("presets".to_string(), Value::Array(presets));
    }

    // 写回
    let output = serde_json::to_string_pretty(&manifest).unwrap();
    fs::write(&manifest_path, output + "\n").expect("write manifest failed");

    eprintln!("manifest updated: {}", manifest_path.display());
    eprintln!("note: components and styles.presets are auto-generated.");
    eprintln!("      recipes/examples/design_principles/pitfalls are preserved.");
}
