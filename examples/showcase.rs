//! 清诚 GUI 综合展示 — 设计系统全景 Demo (v2)
//!
//! 9 大板块完整对齐 design-system.html 设计样稿：
//! 概览 / 设计原则 / 色彩系统 / 亮暗模式 / 字体系统 /
//! 间距圆角 / 阴影动效 / 组件库 / 预设样式

use qingcheng_gui::prelude::*;
use qingcheng_gui::presets;
use qingcheng_gui::text::FontStyle;

fn main() {
    let app = App::new("清诚设计系统 · Showcase", 1200, 800)
        .background(qingcheng::neutral::C50.to_array());
    // 侧边栏导航靠句柄驱动（框架不再内置任何业务 id 逻辑）
    let ui = app.handle();

    app.run(move |root, toast, _dialog, _toast_req| {
        root.set_layout(Layout::flex_row().gap(0.0).align(Align::Stretch));
        root.base.style = Style::default()
            .background(qingcheng::neutral::C50)
            .padding(Padding::all(0.0));

        root.add_child(Box::new(build_sidebar(&ui)));

        let mut main = ScrollContainer::new("main");
        // width=1.0 作为 flex 比例因子，让 main 填满侧边栏之外的剩余宽度
        // (size (0,0) 会被 size_hint 当作默认 400px 固定值，导致内容区过窄)
        main.base.size = Size::new(1.0, 0.0);
        main.set_layout(Layout::flex_col().gap(0.0).align(Align::Stretch));
        main.base.style = Style::default()
            .background(qingcheng::neutral::C50)
            .padding(Padding::new(56.0, 56.0, 64.0, 64.0));

        main.add_child(Box::new(build_hero()));
        main.add_child(Box::new(separator()));
        main.add_child(Box::new(build_principles()));
        main.add_child(Box::new(separator()));
        main.add_child(Box::new(build_colors()));
        main.add_child(Box::new(separator()));
        main.add_child(Box::new(build_themes()));
        main.add_child(Box::new(separator()));
        main.add_child(Box::new(build_typography()));
        main.add_child(Box::new(separator()));
        main.add_child(Box::new(build_spacing_radius()));
        main.add_child(Box::new(separator()));
        main.add_child(Box::new(build_shadow_motion()));
        main.add_child(Box::new(separator()));
        main.add_child(Box::new(build_components()));
        main.add_child(Box::new(separator()));
        main.add_child(Box::new(build_presets()));

        main.auto_content_size();
        root.add_child(Box::new(main));

        toast.show_info("清诚设计系统 v2 — 9 大板块全景展示，滚动查看");
    });
}

// ==================== 基础辅助函数 ====================

/// 侧边栏高亮：只改颜色，保留原有字号/内边距
fn highlight_nav(ui: &AppHandle, active: usize) {
    for i in 0..9 {
        let num = format!("{:02}", i + 1);
        let is_active = i == active;
        let (bg, hover, press) = if is_active {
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
        ui.update_style(format!("nav_{num}"), move |s| {
            s.background = bg;
            s.hover_background = Some(hover);
            s.active_background = Some(press);
        });

        let num_color = if is_active {
            qingcheng::flame::C500
        } else {
            qingcheng::neutral::C400
        };
        ui.update_style(format!("nav_{num}_n"), move |s| s.foreground = num_color);

        let name_color = if is_active {
            qingcheng::flame::C700
        } else {
            qingcheng::neutral::C600
        };
        ui.update_style(format!("nav_{num}_l"), move |s| s.foreground = name_color);
    }
}

/// 粗体 Label
fn bold_label(id: &str, text: &str, color: Rgba, size: f32) -> Label {
    let mut l = Label::new(id, text)
        .with_foreground(color)
        .with_text_size(size);
    l.base.style.text_style.font_style = FontStyle::Bold;
    l.base.size = Size::new(0.0, 0.0);
    l
}

/// 普通 Label（自动尺寸）
fn label(id: &str, text: &str, color: Rgba, size: f32) -> Label {
    let mut l = Label::new(id, text)
        .with_foreground(color)
        .with_text_size(size);
    l.base.size = Size::new(0.0, 0.0);
    l
}

/// 垂直间距（flex 列布局中使用）
fn spacer(height: f32) -> Container {
    let mut s = Container::new(&format!("spacer_{}", unique_id()));
    s.base.size = Size::new(0.0, height);
    s.set_layout(Layout::flex_row());
    s.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    s
}

/// section 间分隔线
fn separator() -> Container {
    let mut s = Container::new(&format!("sep_{}", unique_id()));
    s.base.size = Size::new(0.0, 1.0);
    s.set_layout(Layout::flex_row());
    s.base.style = Style::default()
        .background(qingcheng::neutral::C200)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    s
}

static mut ID_COUNTER: u64 = 0;

fn unique_id() -> u64 {
    unsafe {
        ID_COUNTER += 1;
        ID_COUNTER
    }
}

/// section 外层包装（带上下 padding，对齐设计 py-16 的呼吸感）
fn section_wrap(id: &str) -> Container {
    let mut s = Container::new(id);
    s.set_layout(Layout::flex_col().gap(0.0).align(Align::Stretch));
    s.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::new(0.0, 0.0, 64.0, 64.0))
        .corner_radius(0.0);
    s
}

/// section 标题区
fn section_header(id: &str, title: &str, subtitle: &str) -> Container {
    let mut h = Container::new(id);
    h.set_layout(Layout::flex_col().gap(8.0).align(Align::Stretch));
    h.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::new(0.0, 0.0, 0.0, 32.0))
        .corner_radius(0.0);
    h.add_child(Box::new(bold_label(
        &format!("{id}_title"),
        title,
        qingcheng::neutral::C900,
        30.0,
    )));
    h.add_child(Box::new(label(
        &format!("{id}_sub"),
        subtitle,
        qingcheng::neutral::C500,
        14.0,
    )));
    h
}

/// 基础白色卡片
fn card(id: &str) -> Container {
    let mut c = Container::new(id);
    c.set_layout(Layout::flex_col().gap(16.0).align(Align::Stretch));
    c.base.style = Style::default()
        .background(Rgba::WHITE)
        .foreground(qingcheng::neutral::C900)
        .corner_radius(qingcheng::RADIUS_XL)
        .border(Border::new(1.0, qingcheng::neutral::C200))
        .shadow(qingcheng::shadow_soft())
        .padding(Padding::all(24.0));
    c
}

/// 带标题的卡片
fn titled_card(id: &str, title: &str) -> Container {
    let mut c = card(id);
    c.add_child(Box::new(bold_label(
        &format!("{id}_h"),
        title,
        qingcheng::neutral::C900,
        14.0,
    )));
    c
}

/// 图标占位方块
fn icon_box(id: &str, bg: Rgba, size: f32) -> Container {
    let mut b = Container::new(id);
    b.base.size = Size::new(size, size);
    b.set_layout(Layout::flex_row().align(Align::Center));
    b.base.style = Style::default()
        .background(bg)
        .corner_radius(qingcheng::RADIUS_SM)
        .padding(Padding::all(0.0));
    b
}

/// 胶囊标签
fn pill(id: &str, text: &str, bg: Rgba, fg: Rgba, border: Option<Rgba>) -> Container {
    let mut p = Container::new(id);
    p.set_layout(Layout::flex_row().gap(6.0).align(Align::Center));
    let mut style = Style::default()
        .background(bg)
        .foreground(fg)
        .corner_radius(qingcheng::RADIUS_FULL)
        .padding(Padding::symmetric(12.0, 5.0));
    if let Some(bc) = border {
        style = style.border(Border::new(1.0, bc));
    }
    p.base.style = style;
    p.add_child(Box::new(label(&format!("{id}_t"), text, fg, 12.0)));
    p
}

/// flex_row justify SpaceBetween
fn row_between(gap: f32) -> Layout {
    Layout::Flex {
        direction: Direction::Horizontal,
        align: Align::Center,
        justify: Justify::SpaceBetween,
        gap,
        wrap: false,
    }
}

/// flex_col justify SpaceBetween
fn col_between(gap: f32) -> Layout {
    Layout::Flex {
        direction: Direction::Vertical,
        align: Align::Stretch,
        justify: Justify::SpaceBetween,
        gap,
        wrap: false,
    }
}

// ==================== 侧边栏 ====================

fn build_sidebar(ui: &AppHandle) -> Container {
    let mut sidebar = Container::new("sidebar");
    sidebar.base.size = Size::new(240.0, 0.0);
    sidebar.set_layout(Layout::flex_col().gap(4.0).align(Align::Stretch));
    sidebar.base.style = Style::default()
        .background(qingcheng::neutral::C0)
        .border(Border::new(1.0, qingcheng::neutral::C200))
        .padding(Padding::new(20.0, 20.0, 32.0, 32.0))
        .corner_radius(0.0);

    // 品牌 Logo
    let mut brand = Container::new("brand");
    brand.set_layout(Layout::flex_row().gap(10.0).align(Align::Center));
    brand.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::new(0.0, 0.0, 0.0, 32.0))
        .corner_radius(0.0);

    let mut logo = icon_box("logo", qingcheng::flame::C500, 36.0);
    logo.base.style.corner_radius = qingcheng::RADIUS_LG;
    brand.add_child(Box::new(logo));

    let mut brand_text = Container::new("brand_text");
    brand_text.set_layout(Layout::flex_col().gap(2.0).align(Align::Stretch));
    brand_text.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    brand_text.add_child(Box::new(bold_label(
        "brand_name",
        "清诚设计系统",
        qingcheng::neutral::C900,
        14.0,
    )));
    brand_text.add_child(Box::new(label(
        "brand_ver",
        "v2 升级版",
        qingcheng::neutral::C500,
        12.0,
    )));
    brand.add_child(Box::new(brand_text));
    sidebar.add_child(Box::new(brand));

    // 导航项：(编号, 名称, 目标区块 id)
    let nav_items = [
        ("01", "概览", "sec_hero"),
        ("02", "设计原则", "sec_principles"),
        ("03", "色彩系统", "sec_colors"),
        ("04", "亮暗模式", "sec_themes"),
        ("05", "字体系统", "sec_typo"),
        ("06", "间距圆角", "sec_spacing"),
        ("07", "阴影动效", "sec_shadow"),
        ("08", "组件库", "sec_components"),
        ("09", "预设样式", "sec_presets"),
    ];
    for (i, (num, name, section)) in nav_items.iter().enumerate() {
        let active = i == 0;
        let mut item = Container::new(&format!("nav_{num}"));
        item.set_layout(Layout::flex_row().gap(12.0).align(Align::Center));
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
        let num_color = if active {
            qingcheng::flame::C500
        } else {
            qingcheng::neutral::C400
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
            .corner_radius(qingcheng::RADIUS_LG)
            .padding(Padding::symmetric(12.0, 10.0));
        // 点击 → 滚动到区块 + 高亮当前项（由应用自己实现，框架不含业务逻辑）
        let ui_click = ui.clone();
        let target = section.to_string();
        item = item.clickable().on_click(move || {
            ui_click.scroll_to_child("main", target.clone());
            highlight_nav(&ui_click, i);
        });
        item.add_child(Box::new(label(
            &format!("nav_{num}_n"),
            num,
            num_color,
            12.0,
        )));
        item.add_child(Box::new(label(
            &format!("nav_{num}_l"),
            name,
            name_color,
            13.0,
        )));
        sidebar.add_child(Box::new(item));
    }

    // spacer
    let mut spacer = Container::new("nav_spacer");
    spacer.base.size = Size::new(0.0, 0.0);
    spacer.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    sidebar.add_child(Box::new(spacer));

    // footer
    let mut footer = Container::new("sidebar_footer");
    footer.set_layout(Layout::flex_col().gap(2.0).align(Align::Stretch));
    footer.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::new(0.0, 0.0, 0.0, 16.0))
        .border(Border::new(1.0, qingcheng::neutral::C200))
        .corner_radius(0.0);
    footer.add_child(Box::new(bold_label(
        "footer_1",
        "QingCheng GUI",
        qingcheng::neutral::C500,
        12.0,
    )));
    footer.add_child(Box::new(label(
        "footer_2",
        "创造，无限可能",
        qingcheng::neutral::C400,
        11.0,
    )));
    sidebar.add_child(Box::new(footer));

    sidebar
}

// ==================== Section 1: Hero 概览 ====================

fn build_hero() -> Container {
    let mut s = section_wrap("sec_hero");
    // 首屏无顶部留白（设计 hero 仅 pb-16）
    s.base.style.padding = Padding::new(0.0, 0.0, 0.0, 64.0);

    // badge 行
    let mut badges = Container::new("hero_badges");
    badges.set_layout(Layout::flex_row().gap(10.0).align(Align::Center));
    badges.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    badges.add_child(Box::new(pill(
        "hero_b1",
        "v2 升级版",
        qingcheng::flame::C50,
        qingcheng::flame::C700,
        None,
    )));
    badges.add_child(Box::new(pill(
        "hero_b2",
        "QingCheng Design System",
        qingcheng::neutral::C0,
        qingcheng::neutral::C500,
        Some(qingcheng::neutral::C200),
    )));
    s.add_child(Box::new(badges));

    // 标题（mt-5 = 20px）
    s.add_child(Box::new(spacer(20.0)));
    s.add_child(Box::new(bold_label(
        "hero_title",
        "清诚设计系统",
        qingcheng::neutral::C900,
        48.0,
    )));
    // 副标题1（mt-3 = 12px）
    s.add_child(Box::new(spacer(12.0)));
    s.add_child(Box::new(label(
        "hero_sub1",
        "把创造力还给所有人",
        qingcheng::neutral::C500,
        18.0,
    )));
    // 副标题2（mt-1 = 4px）
    s.add_child(Box::new(spacer(4.0)));
    s.add_child(Box::new(label(
        "hero_sub2",
        "QingCheng Design System · 升级版全景展示",
        qingcheng::neutral::C400,
        13.0,
    )));

    // 品牌 DNA 卡片行（mt-10 = 40px）
    s.add_child(Box::new(spacer(40.0)));
    let mut dna_row = Container::new("dna_row");
    dna_row.set_layout(Layout::flex_row().gap(20.0).align(Align::Stretch));
    dna_row.base.size = Size::new(0.0, 200.0);
    dna_row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);

    dna_row.add_child(Box::new(brand_dna_card(
        "flame_card",
        "火焰 Flame",
        "热情 · 真诚 · 精神 · 自由",
        "品牌主色，承载清诚的热情与创造力，用于核心交互与视觉强调。",
        qingcheng::flame::C50,
        qingcheng::flame::C500,
        qingcheng::flame::C700,
    )));
    dna_row.add_child(Box::new(brand_dna_card(
        "growth_card",
        "生长 Growth",
        "活力 · 向上 · 力量 · 正直",
        "品牌辅色，象征生长的力量，用于次级强调与正向反馈。",
        qingcheng::growth::C50,
        qingcheng::growth::C700,
        qingcheng::growth::C700,
    )));
    s.add_child(Box::new(dna_row));

    // 特性胶囊行（mt-8 = 32px）
    s.add_child(Box::new(spacer(32.0)));
    let mut features = Container::new("hero_features");
    features.set_layout(Layout::flex_row().gap(10.0).align(Align::Center));
    features.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    for (id, text) in [
        ("feat_1", "精致色阶"),
        ("feat_2", "亮暗双模"),
        ("feat_3", "组件升级"),
        ("feat_4", "动效体系"),
    ] {
        features.add_child(Box::new(pill(
            id,
            text,
            qingcheng::neutral::C0,
            qingcheng::neutral::C700,
            Some(qingcheng::neutral::C200),
        )));
    }
    s.add_child(Box::new(features));

    s
}

fn brand_dna_card(
    id: &str,
    title: &str,
    tagline: &str,
    desc: &str,
    bg: Rgba,
    icon_bg: Rgba,
    tagline_color: Rgba,
) -> Container {
    let mut c = Container::new(id);
    c.set_layout(Layout::flex_col().gap(8.0).align(Align::Stretch));
    c.base.style = Style::default()
        .background(bg)
        .corner_radius(16.0)
        .border(Border::new(1.0, qingcheng::neutral::C200))
        .padding(Padding::all(28.0));

    // 图标方块
    let mut icon = icon_box(&format!("{id}_icon"), icon_bg, 48.0);
    icon.base.style.corner_radius = qingcheng::RADIUS_XL;
    c.add_child(Box::new(icon));

    c.add_child(Box::new(bold_label(
        &format!("{id}_t"),
        title,
        qingcheng::neutral::C900,
        20.0,
    )));
    c.add_child(Box::new(bold_label(
        &format!("{id}_tag"),
        tagline,
        tagline_color,
        14.0,
    )));
    c.add_child(Box::new(label(
        &format!("{id}_d"),
        desc,
        qingcheng::neutral::C600,
        13.0,
    )));
    c
}

// ==================== Section 2: 设计原则 ====================

fn build_principles() -> Container {
    let mut s = section_wrap("sec_principles");
    s.add_child(Box::new(section_header(
        "hdr_principles",
        "设计原则",
        "四条核心原则贯穿整个设计系统",
    )));

    let mut row = Container::new("principles_row");
    row.set_layout(Layout::flex_row().gap(20.0).align(Align::Stretch));
    row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);

    let principles = [
        (
            "热情真诚",
            "色彩传递温度，交互回馈真诚",
            qingcheng::flame::C50,
            qingcheng::flame::C500,
        ),
        (
            "活力向上",
            "层次递进清晰，信息向上生长",
            qingcheng::growth::C50,
            qingcheng::growth::C700,
        ),
        (
            "清晰克制",
            "留白呼吸充分，层级一目了然",
            qingcheng::neutral::C100,
            qingcheng::neutral::C700,
        ),
        (
            "一致可控",
            "Token 驱动设计，全局统一可控",
            qingcheng::flame::C50,
            qingcheng::flame::C500,
        ),
    ];
    for (i, (title, desc, icon_bg, icon_color)) in principles.iter().enumerate() {
        let id = format!("principle_{i}");
        let mut c = card(&id);
        c.base.size = Size::new(0.0, 160.0);
        // 图标方块
        let mut icon = icon_box(&format!("{id}_icon"), *icon_bg, 44.0);
        icon.base.style.corner_radius = qingcheng::RADIUS_LG;
        // 内圆点表示图标
        let mut dot = Container::new(&format!("{id}_dot"));
        dot.base.size = Size::new(16.0, 16.0);
        dot.base.style = Style::default()
            .background(*icon_color)
            .corner_radius(qingcheng::RADIUS_FULL)
            .padding(Padding::all(0.0));
        icon.add_child(Box::new(dot));
        c.add_child(Box::new(icon));
        c.add_child(Box::new(bold_label(
            &format!("{id}_t"),
            title,
            qingcheng::neutral::C900,
            16.0,
        )));
        c.add_child(Box::new(label(
            &format!("{id}_d"),
            desc,
            qingcheng::neutral::C500,
            13.0,
        )));
        row.add_child(Box::new(c));
    }
    s.add_child(Box::new(row));
    s
}

// ==================== Section 3: 色彩系统 ====================

fn build_colors() -> Container {
    let mut s = section_wrap("sec_colors");
    s.add_child(Box::new(section_header(
        "hdr_colors",
        "色彩系统",
        "品牌色阶 · 中性色 · 功能色",
    )));

    // 火焰色系
    let flame_colors: &[(&str, Rgba, &str, bool)] = &[
        ("C50", qingcheng::flame::C50, "#FFF5F2", true),
        ("C100", qingcheng::flame::C100, "#FFE8E0", true),
        ("C200", qingcheng::flame::C200, "#FFD0C0", true),
        ("C300", qingcheng::flame::C300, "#FFA988", true),
        ("C400", qingcheng::flame::C400, "#FF7A58", false),
        ("C500", qingcheng::flame::C500, "#F05A28", false),
        ("C600", qingcheng::flame::C600, "#E04415", false),
        ("C700", qingcheng::flame::C700, "#C0350F", false),
        ("C800", qingcheng::flame::C800, "#9A2D0F", false),
        ("C900", qingcheng::flame::C900, "#7A260F", false),
        ("C950", qingcheng::flame::C950, "#5A1D0A", false),
    ];
    s.add_child(Box::new(palette_block(
        "flame",
        qingcheng::flame::C500,
        "火焰 Flame",
        "主色 C500 · #F05A28",
        flame_colors,
    )));

    s.add_child(Box::new(spacer(40.0)));

    // 生长色系
    let growth_colors: &[(&str, Rgba, &str, bool)] = &[
        ("C50", qingcheng::growth::C50, "#F4F9F4", true),
        ("C100", qingcheng::growth::C100, "#E5F0E5", true),
        ("C200", qingcheng::growth::C200, "#CCE0CD", true),
        ("C300", qingcheng::growth::C300, "#A3C4A5", true),
        ("C400", qingcheng::growth::C400, "#7CB342", false),
        ("C500", qingcheng::growth::C500, "#5D9436", false),
        ("C600", qingcheng::growth::C600, "#457A2E", false),
        ("C700", qingcheng::growth::C700, "#2D5F4C", false),
        ("C800", qingcheng::growth::C800, "#234B3D", false),
        ("C900", qingcheng::growth::C900, "#1D3D32", false),
        ("C950", qingcheng::growth::C950, "#0F291E", false),
    ];
    s.add_child(Box::new(palette_block(
        "growth",
        qingcheng::growth::C700,
        "生长 Growth",
        "主色 C700 · #2D5F4C",
        growth_colors,
    )));

    s.add_child(Box::new(spacer(40.0)));

    // 中性色
    let neutral_colors: &[(&str, Rgba, &str, bool)] = &[
        ("C0", qingcheng::neutral::C0, "#FFFFFF", true),
        ("C50", qingcheng::neutral::C50, "#FAFAFA", true),
        ("C100", qingcheng::neutral::C100, "#F5F5F5", true),
        ("C200", qingcheng::neutral::C200, "#E5E5E5", true),
        ("C300", qingcheng::neutral::C300, "#D4D4D4", true),
        ("C400", qingcheng::neutral::C400, "#A3A3A3", true),
        ("C500", qingcheng::neutral::C500, "#737373", false),
        ("C600", qingcheng::neutral::C600, "#525252", false),
        ("C700", qingcheng::neutral::C700, "#404040", false),
        ("C800", qingcheng::neutral::C800, "#262626", false),
        ("C900", qingcheng::neutral::C900, "#171717", false),
        ("C950", qingcheng::neutral::C950, "#0A0A0A", false),
    ];
    s.add_child(Box::new(palette_block(
        "neutral",
        qingcheng::neutral::C400,
        "中性 Neutral",
        "12 阶灰度",
        neutral_colors,
    )));

    s.add_child(Box::new(spacer(40.0)));

    // 功能色
    let mut func_header = Container::new("func_header");
    func_header.set_layout(Layout::flex_row().gap(8.0).align(Align::Center));
    func_header.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::new(0.0, 0.0, 0.0, 12.0))
        .corner_radius(0.0);
    func_header.add_child(Box::new(bold_label(
        "func_h",
        "功能色 Semantic",
        qingcheng::neutral::C900,
        16.0,
    )));
    s.add_child(Box::new(func_header));

    let mut func_row = Container::new("func_row");
    func_row.set_layout(Layout::flex_row().gap(12.0).align(Align::Stretch));
    func_row.base.size = Size::new(0.0, 100.0);
    func_row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);

    for (id, name, hex, desc, color) in [
        (
            "success",
            "Success",
            "#22C55E",
            "成功状态",
            qingcheng::semantic::SUCCESS,
        ),
        (
            "warning",
            "Warning",
            "#F59E0B",
            "警告提示",
            qingcheng::semantic::WARNING,
        ),
        (
            "error",
            "Error",
            "#EF4444",
            "错误危险",
            qingcheng::semantic::ERROR,
        ),
        (
            "info",
            "Info",
            "#3B82F6",
            "信息说明",
            qingcheng::semantic::INFO,
        ),
    ] {
        let mut c = Container::new(id);
        c.base.size = Size::new(0.0, 112.0);
        c.set_layout(col_between(4.0));
        c.base.style = Style::default()
            .background(color)
            .corner_radius(qingcheng::RADIUS_XL)
            .padding(Padding::all(16.0));
        c.add_child(Box::new(bold_label(
            &format!("{id}_n"),
            name,
            Rgba::WHITE,
            14.0,
        )));
        let mut bottom = Container::new(&format!("{id}_b"));
        bottom.set_layout(Layout::flex_col().gap(2.0).align(Align::Stretch));
        bottom.base.style = Style::default()
            .background(Rgba::TRANSPARENT)
            .padding(Padding::all(0.0))
            .corner_radius(0.0);
        bottom.add_child(Box::new(label(
            &format!("{id}_hex"),
            hex,
            Rgba::WHITE.with_alpha(0.8),
            11.0,
        )));
        bottom.add_child(Box::new(label(
            &format!("{id}_d"),
            desc,
            Rgba::WHITE.with_alpha(0.8),
            11.0,
        )));
        c.add_child(Box::new(bottom));
        func_row.add_child(Box::new(c));
    }
    s.add_child(Box::new(func_row));
    s
}

fn palette_block(
    prefix: &str,
    dot_color: Rgba,
    name: &str,
    main_hex: &str,
    colors: &[(&str, Rgba, &str, bool)],
) -> Container {
    let mut block = Container::new(&format!("pal_{prefix}"));
    block.set_layout(Layout::flex_col().gap(10.0).align(Align::Stretch));
    block.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);

    // 标题行
    let mut header = Container::new(&format!("pal_{prefix}_h"));
    header.set_layout(row_between(0.0));
    header.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);

    let mut left = Container::new(&format!("pal_{prefix}_hl"));
    left.set_layout(Layout::flex_row().gap(8.0).align(Align::Center));
    left.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    let mut dot = Container::new(&format!("pal_{prefix}_dot"));
    dot.base.size = Size::new(12.0, 12.0);
    dot.base.style = Style::default()
        .background(dot_color)
        .corner_radius(qingcheng::RADIUS_FULL)
        .padding(Padding::all(0.0));
    left.add_child(Box::new(dot));
    left.add_child(Box::new(bold_label(
        &format!("pal_{prefix}_n"),
        name,
        qingcheng::neutral::C900,
        16.0,
    )));
    header.add_child(Box::new(left));
    header.add_child(Box::new(label(
        &format!("pal_{prefix}_hex"),
        main_hex,
        qingcheng::neutral::C500,
        12.0,
    )));
    block.add_child(Box::new(header));

    // 色块行
    let mut row = Container::new(&format!("pal_{prefix}_row"));
    row.set_layout(Layout::flex_row().gap(8.0).align(Align::Stretch));
    row.base.size = Size::new(0.0, 80.0);
    row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);

    for (cname, color, hex, is_light) in colors {
        let sid = format!("pal_{prefix}_{cname}");
        let mut sw = Container::new(&sid);
        sw.base.size = Size::new(0.0, 80.0);
        sw.set_layout(col_between(0.0));
        sw.base.style = Style::default()
            .background(*color)
            .corner_radius(qingcheng::RADIUS_LG)
            .border(Border::new(1.0, qingcheng::neutral::C200))
            .padding(Padding::all(10.0));
        let text_color = if *is_light {
            qingcheng::neutral::C900
        } else {
            Rgba::WHITE
        };
        sw.add_child(Box::new(bold_label(
            &format!("{sid}_n"),
            cname,
            text_color,
            11.0,
        )));
        sw.add_child(Box::new(label(
            &format!("{sid}_h"),
            hex,
            text_color.with_alpha(0.7),
            10.0,
        )));
        row.add_child(Box::new(sw));
    }
    block.add_child(Box::new(row));
    block
}

// ==================== Section 4: 亮暗模式 ====================

fn build_themes() -> Container {
    let mut s = section_wrap("sec_themes");
    s.add_child(Box::new(section_header(
        "hdr_themes",
        "亮 / 暗模式",
        "语义化颜色体系 · 同一套 Token 双模适配",
    )));

    let mut row = Container::new("themes_row");
    row.set_layout(Layout::Grid {
        columns: 2,
        rows: 1,
        gap_x: 24.0,
        gap_y: 0.0,
    });
    row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);

    // 亮色模式卡片
    row.add_child(Box::new(theme_card(
        "light_card",
        "亮色模式 Light",
        qingcheng::neutral::C0,
        qingcheng::neutral::C200,
        qingcheng::neutral::C900,
        qingcheng::neutral::C600,
        qingcheng::neutral::C500,
        &[
            ("BG_PRIMARY", "#FFFFFF", qingcheng::neutral::C0),
            ("BG_SECONDARY", "#FAFAFA", qingcheng::neutral::C50),
            ("BG_TERTIARY", "#F5F5F5", qingcheng::neutral::C100),
        ],
        qingcheng::flame::C500,
    )));

    // 暗色模式卡片
    row.add_child(Box::new(theme_card(
        "dark_card",
        "暗色模式 Dark",
        qingcheng::neutral::C950,
        qingcheng::neutral::C800,
        qingcheng::neutral::C100,
        qingcheng::neutral::C400,
        qingcheng::neutral::C500,
        &[
            ("BG_PRIMARY", "#0A0A0A", qingcheng::neutral::C950),
            ("BG_SECONDARY", "#171717", qingcheng::neutral::C900),
            ("BG_TERTIARY", "#262626", qingcheng::neutral::C800),
        ],
        qingcheng::flame::C400,
    )));

    s.add_child(Box::new(row));
    s
}

#[allow(clippy::too_many_arguments)]
fn theme_card(
    id: &str,
    title: &str,
    bg: Rgba,
    border_color: Rgba,
    text_primary: Rgba,
    text_secondary: Rgba,
    text_tertiary: Rgba,
    bg_layers: &[(&str, &str, Rgba)],
    accent: Rgba,
) -> Container {
    let mut c = Container::new(id);
    c.set_layout(Layout::flex_col().gap(16.0).align(Align::Stretch));
    c.base.style = Style::default()
        .background(bg)
        .corner_radius(16.0)
        .border(Border::new(1.0, border_color))
        .padding(Padding::all(24.0));

    // 标题
    c.add_child(Box::new(bold_label(
        &format!("{id}_t"),
        title,
        text_primary,
        14.0,
    )));

    // 背景层级
    c.add_child(Box::new(label(
        &format!("{id}_bl"),
        "背景层级",
        text_tertiary,
        12.0,
    )));
    let mut layers = Container::new(&format!("{id}_layers"));
    layers.set_layout(Layout::flex_col().gap(6.0).align(Align::Stretch));
    layers.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    for (lname, lhex, lbg) in bg_layers {
        let mut layer = Container::new(&format!("{id}_{lname}"));
        layer.set_layout(row_between(0.0));
        layer.base.style = Style::default()
            .background(*lbg)
            .corner_radius(qingcheng::RADIUS_SM)
            .border(Border::new(1.0, border_color))
            .padding(Padding::symmetric(12.0, 8.0));
        layer.add_child(Box::new(label(
            &format!("{id}_{lname}_n"),
            lname,
            text_primary,
            12.0,
        )));
        layer.add_child(Box::new(label(
            &format!("{id}_{lname}_h"),
            lhex,
            text_tertiary,
            12.0,
        )));
        layers.add_child(Box::new(layer));
    }
    c.add_child(Box::new(layers));

    // 文字层级
    c.add_child(Box::new(label(
        &format!("{id}_tl"),
        "文字层级",
        text_tertiary,
        12.0,
    )));
    let mut texts = Container::new(&format!("{id}_texts"));
    texts.set_layout(Layout::flex_col().gap(4.0).align(Align::Stretch));
    texts.base.style = Style::default()
        .background(bg)
        .corner_radius(qingcheng::RADIUS_SM)
        .border(Border::new(1.0, border_color))
        .padding(Padding::all(12.0));
    texts.add_child(Box::new(label(
        &format!("{id}_tp"),
        "主文字 Text Primary",
        text_primary,
        14.0,
    )));
    texts.add_child(Box::new(label(
        &format!("{id}_ts"),
        "次文字 Text Secondary",
        text_secondary,
        14.0,
    )));
    texts.add_child(Box::new(label(
        &format!("{id}_tt"),
        "弱文字 Text Tertiary",
        text_tertiary,
        14.0,
    )));
    c.add_child(Box::new(texts));

    // 状态标签
    let mut states = Container::new(&format!("{id}_states"));
    states.set_layout(Layout::flex_row().gap(8.0).align(Align::Center));
    states.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    for (sname, sbg, sfg) in [
        ("Hover", accent, Rgba::WHITE),
        ("Pressed", accent.darken(0.15), Rgba::WHITE),
        ("Selected", accent.with_alpha(0.12), accent),
    ] {
        let mut st = Container::new(&format!("{id}_s_{sname}"));
        st.set_layout(Layout::flex_row().align(Align::Center));
        st.base.style = Style::default()
            .background(sbg)
            .foreground(sfg)
            .corner_radius(qingcheng::RADIUS_SM)
            .padding(Padding::symmetric(10.0, 4.0));
        st.add_child(Box::new(label(
            &format!("{id}_s_{sname}_t"),
            sname,
            sfg,
            12.0,
        )));
        states.add_child(Box::new(st));
    }
    c.add_child(Box::new(states));
    c
}

// ==================== Section 5: 字体系统 ====================

fn build_typography() -> Container {
    let mut s = section_wrap("sec_typo");
    s.add_child(Box::new(section_header(
        "hdr_typo",
        "字体系统",
        "字号阶梯 · 字重 · 行高",
    )));

    // 字号阶梯
    let mut scale_card = card("typo_scale");
    scale_card.base.style.corner_radius = 16.0;
    scale_card.add_child(Box::new(label(
        "typo_scale_h",
        "字号阶梯 Type Scale",
        qingcheng::neutral::C500,
        12.0,
    )));

    let sizes: &[(f32, &str)] = &[
        (12.0, "XS · 12px"),
        (14.0, "SM · 14px"),
        (16.0, "Base · 16px"),
        (18.0, "LG · 18px"),
        (20.0, "XL · 20px"),
        (24.0, "2XL · 24px"),
        (30.0, "3XL · 30px"),
        (36.0, "4XL · 36px"),
        (48.0, "5XL · 48px"),
    ];
    for (size, label_text) in sizes {
        let mut row = Container::new(&format!("typo_row_{size}"));
        row.set_layout(row_between(0.0));
        row.base.style = Style::default()
            .background(Rgba::TRANSPARENT)
            .padding(Padding::new(0.0, 0.0, 10.0, 10.0))
            .border(Border::new(1.0, qingcheng::neutral::C200))
            .corner_radius(0.0);
        row.add_child(Box::new(label(
            &format!("typo_l_{size}"),
            label_text,
            qingcheng::neutral::C400,
            12.0,
        )));
        row.add_child(Box::new(label(
            &format!("typo_s_{size}"),
            "清诚 Ag",
            qingcheng::neutral::C900,
            *size,
        )));
        scale_card.add_child(Box::new(row));
    }
    s.add_child(Box::new(scale_card));

    // 字重
    let mut weight_label = Container::new("typo_wl");
    weight_label.set_layout(Layout::flex_row().align(Align::Center));
    weight_label.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::new(0.0, 0.0, 16.0, 12.0))
        .corner_radius(0.0);
    weight_label.add_child(Box::new(label(
        "typo_wl_t",
        "字重 Font Weight",
        qingcheng::neutral::C500,
        12.0,
    )));
    s.add_child(Box::new(weight_label));

    let mut weight_row = Container::new("typo_wrow");
    weight_row.set_layout(Layout::Grid {
        columns: 4,
        rows: 1,
        gap_x: 16.0,
        gap_y: 0.0,
    });
    weight_row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);

    for (name, desc, is_bold) in [
        ("Normal", "400", false),
        ("Medium", "500", false),
        ("Semibold", "600", true),
        ("Bold", "700", true),
    ] {
        let id = format!("typo_w_{name}");
        let mut c = card(&id);
        c.set_layout(Layout::flex_col().gap(8.0).align(Align::Center));
        let mut sample = Label::new(&format!("{id}_s"), "清诚")
            .with_foreground(qingcheng::neutral::C900)
            .with_text_size(24.0);
        sample.base.size = Size::new(0.0, 0.0);
        if is_bold {
            sample.base.style.text_style.font_style = FontStyle::Bold;
        }
        c.add_child(Box::new(sample));
        c.add_child(Box::new(label(
            &format!("{id}_d"),
            desc,
            qingcheng::neutral::C500,
            12.0,
        )));
        weight_row.add_child(Box::new(c));
    }
    s.add_child(Box::new(weight_row));
    s
}

// ==================== Section 6: 间距圆角 ====================

fn build_spacing_radius() -> Container {
    let mut s = section_wrap("sec_spacing");
    s.add_child(Box::new(section_header(
        "hdr_spacing",
        "间距与圆角",
        "Spacing Scale · Radius Scale",
    )));

    // 间距阶梯
    let mut sp_card = card("spacing_card");
    sp_card.base.style.corner_radius = 16.0;
    sp_card.add_child(Box::new(label(
        "sp_h",
        "间距阶梯 Spacing",
        qingcheng::neutral::C500,
        12.0,
    )));
    let mut sp_row = Container::new("sp_row");
    sp_row.set_layout(Layout::flex_row().gap(24.0).align(Align::End));
    sp_row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    for (id, name, val, color) in [
        ("sp_xs", "XS 4", 4.0, qingcheng::flame::C400),
        ("sp_sm", "SM 8", 8.0, qingcheng::flame::C500),
        ("sp_md", "MD 16", 16.0, qingcheng::flame::C600),
        ("sp_lg", "LG 24", 24.0, qingcheng::flame::C700),
        ("sp_xl", "XL 32", 32.0, qingcheng::growth::C500),
        ("sp_2xl", "2XL 48", 48.0, qingcheng::growth::C600),
        ("sp_3xl", "3XL 64", 64.0, qingcheng::growth::C700),
    ] {
        let mut item = Container::new(id);
        item.set_layout(Layout::flex_col().gap(8.0).align(Align::Center));
        item.base.style = Style::default()
            .background(Rgba::TRANSPARENT)
            .padding(Padding::all(0.0))
            .corner_radius(0.0);
        let mut bar = Container::new(&format!("{id}_bar"));
        bar.base.size = Size::new(val, 40.0);
        bar.base.style = Style::default()
            .background(color)
            .corner_radius(qingcheng::RADIUS_SM)
            .padding(Padding::all(0.0));
        item.add_child(Box::new(bar));
        item.add_child(Box::new(label(
            &format!("{id}_l"),
            name,
            qingcheng::neutral::C500,
            12.0,
        )));
        sp_row.add_child(Box::new(item));
    }
    sp_card.add_child(Box::new(sp_row));
    s.add_child(Box::new(sp_card));

    // 圆角阶梯
    let mut r_label = Container::new("r_label");
    r_label.set_layout(Layout::flex_row().align(Align::Center));
    r_label.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::new(0.0, 0.0, 20.0, 12.0))
        .corner_radius(0.0);
    r_label.add_child(Box::new(label(
        "r_l",
        "圆角阶梯 Radius",
        qingcheng::neutral::C500,
        12.0,
    )));
    s.add_child(Box::new(r_label));

    let mut r_card = card("radius_card");
    r_card.base.style.corner_radius = 16.0;
    let mut r_row = Container::new("r_row");
    r_row.set_layout(Layout::flex_row().gap(20.0).align(Align::Center));
    r_row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    for (id, name, val, color) in [
        (
            "r_sm",
            "sm 6",
            qingcheng::RADIUS_SM,
            qingcheng::neutral::C200,
        ),
        (
            "r_md",
            "md 12",
            qingcheng::RADIUS_MD,
            qingcheng::neutral::C300,
        ),
        (
            "r_lg",
            "lg 20",
            qingcheng::RADIUS_LG,
            qingcheng::neutral::C400,
        ),
        (
            "r_xl",
            "xl 28",
            qingcheng::RADIUS_XL,
            qingcheng::flame::C300,
        ),
        (
            "r_2xl",
            "2xl 36",
            qingcheng::RADIUS_2XL,
            qingcheng::growth::C300,
        ),
        (
            "r_full",
            "full",
            qingcheng::RADIUS_FULL,
            qingcheng::flame::C500,
        ),
    ] {
        let mut item = Container::new(id);
        item.set_layout(Layout::flex_col().gap(8.0).align(Align::Center));
        item.base.style = Style::default()
            .background(Rgba::TRANSPARENT)
            .padding(Padding::all(0.0))
            .corner_radius(0.0);
        let mut sw = Container::new(&format!("{id}_sw"));
        sw.base.size = Size::new(64.0, 64.0);
        sw.base.style = Style::default()
            .background(color)
            .corner_radius(val)
            .padding(Padding::all(0.0));
        item.add_child(Box::new(sw));
        item.add_child(Box::new(label(
            &format!("{id}_l"),
            name,
            qingcheng::neutral::C500,
            12.0,
        )));
        r_row.add_child(Box::new(item));
    }
    r_card.add_child(Box::new(r_row));
    s.add_child(Box::new(r_card));
    s
}

// ==================== Section 7: 阴影动效 ====================

fn build_shadow_motion() -> Container {
    let mut s = section_wrap("sec_shadow");
    s.add_child(Box::new(section_header(
        "hdr_shadow",
        "阴影与动效",
        "Shadow Levels · Motion System",
    )));

    // 阴影层级
    s.add_child(Box::new(label(
        "shadow_l",
        "阴影层级 Shadow",
        qingcheng::neutral::C500,
        12.0,
    )));

    let mut sh_row = Container::new("sh_row");
    sh_row.set_layout(Layout::Grid {
        columns: 4,
        rows: 1,
        gap_x: 20.0,
        gap_y: 0.0,
    });
    sh_row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::new(0.0, 0.0, 20.0, 20.0))
        .corner_radius(0.0);

    for (id, name, spec, desc, shadow, inner_bg) in [
        (
            "sh_soft",
            "Soft",
            "0 2 8 · a0.08",
            "静态卡片轻阴影",
            qingcheng::shadow_soft(),
            qingcheng::growth::C100,
        ),
        (
            "sh_float",
            "Float",
            "0 8 32 · a0.15",
            "浮动层悬浮阴影",
            qingcheng::shadow_float(),
            qingcheng::flame::C100,
        ),
        (
            "sh_solid",
            "Solid",
            "0 4 16 · a0.2",
            "实体制图投影",
            qingcheng::shadow_solid(),
            qingcheng::growth::C200,
        ),
        (
            "sh_glow",
            "Glow",
            "0 0 24 · a0.3",
            "品牌发光强调",
            qingcheng::shadow_glow(),
            qingcheng::flame::C200,
        ),
    ] {
        let mut c = card(id);
        c.set_layout(Layout::flex_col().gap(10.0).align(Align::Stretch));
        c.base.style.padding = Padding::all(20.0);
        // 内部色块
        let mut inner = Container::new(&format!("{id}_inner"));
        inner.base.size = Size::new(0.0, 64.0);
        inner.base.style = Style::default()
            .background(inner_bg)
            .corner_radius(qingcheng::RADIUS_MD)
            .padding(Padding::all(0.0));
        c.add_child(Box::new(inner));
        c.add_child(Box::new(bold_label(
            &format!("{id}_n"),
            name,
            qingcheng::neutral::C900,
            14.0,
        )));
        c.add_child(Box::new(label(
            &format!("{id}_s"),
            spec,
            qingcheng::neutral::C500,
            12.0,
        )));
        c.add_child(Box::new(label(
            &format!("{id}_d"),
            desc,
            qingcheng::neutral::C400,
            12.0,
        )));
        // 给卡片本身加对应阴影
        c.base.style.shadow = shadow;
        sh_row.add_child(Box::new(c));
    }
    s.add_child(Box::new(sh_row));

    // 动效时长
    let mut mt_label = Container::new("mt_label");
    mt_label.set_layout(Layout::flex_row().align(Align::Center));
    mt_label.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::new(0.0, 0.0, 20.0, 20.0))
        .corner_radius(0.0);
    mt_label.add_child(Box::new(label(
        "mt_l",
        "动效时长 Duration",
        qingcheng::neutral::C500,
        12.0,
    )));
    s.add_child(Box::new(mt_label));

    let mut mt_row = Container::new("mt_row");
    mt_row.set_layout(Layout::Grid {
        columns: 3,
        rows: 1,
        gap_x: 20.0,
        gap_y: 0.0,
    });
    mt_row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);

    for (id, name, dur, color) in [
        ("mt_fast", "Fast", "150ms", qingcheng::flame::C500),
        ("mt_normal", "Normal", "300ms", qingcheng::flame::C500),
        ("mt_slow", "Slow", "500ms", qingcheng::flame::C500),
    ] {
        let mut c = card(id);
        c.base.style.padding = Padding::all(20.0);
        c.add_child(Box::new(bold_label(
            &format!("{id}_n"),
            name,
            qingcheng::neutral::C900,
            14.0,
        )));
        c.add_child(Box::new(label(
            &format!("{id}_d"),
            dur,
            qingcheng::neutral::C500,
            12.0,
        )));
        // 动效轨道示意
        let mut track = Container::new(&format!("{id}_track"));
        track.base.size = Size::new(0.0, 24.0);
        track.set_layout(Layout::flex_row().align(Align::Center));
        track.base.style = Style::default()
            .background(qingcheng::neutral::C100)
            .corner_radius(qingcheng::RADIUS_FULL)
            .padding(Padding::new(6.0, 0.0, 0.0, 0.0));
        let mut ball = Container::new(&format!("{id}_ball"));
        ball.base.size = Size::new(12.0, 12.0);
        ball.base.style = Style::default()
            .background(color)
            .corner_radius(qingcheng::RADIUS_FULL)
            .padding(Padding::all(0.0));
        track.add_child(Box::new(ball));
        c.add_child(Box::new(track));
        mt_row.add_child(Box::new(c));
    }
    s.add_child(Box::new(mt_row));

    s.add_child(Box::new(spacer(20.0)));

    // 缓动函数
    let mut ea_label = Container::new("ea_label");
    ea_label.set_layout(Layout::flex_row().align(Align::Center));
    ea_label.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::new(0.0, 0.0, 20.0, 20.0))
        .corner_radius(0.0);
    ea_label.add_child(Box::new(label(
        "ea_l",
        "缓动函数 Easing",
        qingcheng::neutral::C500,
        12.0,
    )));
    s.add_child(Box::new(ea_label));

    let mut ea_row = Container::new("ea_row");
    ea_row.set_layout(Layout::Grid {
        columns: 2,
        rows: 1,
        gap_x: 20.0,
        gap_y: 0.0,
    });
    ea_row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);

    for (id, name, spec, desc, color) in [
        (
            "ea_default",
            "EASE_DEFAULT",
            "cubic-bezier(0.4, 0, 0.2, 1)",
            "标准过渡",
            qingcheng::growth::C700,
        ),
        (
            "ea_grow",
            "EASE_GROW",
            "cubic-bezier(0.34, 1.56, 0.64, 1)",
            "弹性回弹",
            qingcheng::flame::C500,
        ),
    ] {
        let mut c = card(id);
        c.base.style.padding = Padding::all(20.0);
        c.add_child(Box::new(bold_label(
            &format!("{id}_n"),
            name,
            qingcheng::neutral::C900,
            14.0,
        )));
        c.add_child(Box::new(label(
            &format!("{id}_s"),
            spec,
            qingcheng::neutral::C500,
            12.0,
        )));
        c.add_child(Box::new(label(
            &format!("{id}_d"),
            desc,
            qingcheng::neutral::C400,
            12.0,
        )));
        let mut track = Container::new(&format!("{id}_track"));
        track.base.size = Size::new(0.0, 24.0);
        track.set_layout(Layout::flex_row().align(Align::Center));
        track.base.style = Style::default()
            .background(qingcheng::neutral::C100)
            .corner_radius(qingcheng::RADIUS_FULL)
            .padding(Padding::new(6.0, 0.0, 0.0, 0.0));
        let mut ball = Container::new(&format!("{id}_ball"));
        ball.base.size = Size::new(12.0, 12.0);
        ball.base.style = Style::default()
            .background(color)
            .corner_radius(qingcheng::RADIUS_FULL)
            .padding(Padding::all(0.0));
        track.add_child(Box::new(ball));
        c.add_child(Box::new(track));
        ea_row.add_child(Box::new(c));
    }
    s.add_child(Box::new(ea_row));
    s
}

// ==================== Section 8: 组件库 ====================

fn build_components() -> Container {
    let mut s = section_wrap("sec_components");
    s.add_child(Box::new(section_header(
        "hdr_components",
        "组件库",
        "13 个核心组件 · 完整状态展示",
    )));

    // Button
    let mut btn_card = titled_card("comp_btn", "Button 按钮");
    let mut btn_row = Container::new("comp_btn_row");
    btn_row.set_layout(Layout::flex_row().gap(12.0).align(Align::Center));
    btn_row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    for (id, text, style) in [
        ("cb_flame", "火焰主按钮", presets::qingcheng_flame()),
        ("cb_growth", "生长次要", presets::qingcheng_growth()),
        ("cb_ghost", "幽灵按钮", presets::qingcheng_ghost()),
        ("cb_danger", "危险按钮", presets::danger()),
    ] {
        let id_str = id.to_string();
        let mut btn = Button::new(id, text).on_click(move || println!("[Button] {id_str} clicked"));
        btn.base.style = style;
        btn.base.size = Size::new(100.0, 38.0);
        btn_row.add_child(Box::new(btn));
    }
    btn_card.add_child(Box::new(btn_row));
    s.add_child(Box::new(btn_card));
    s.add_child(Box::new(spacer(24.0)));

    // Input
    let mut input_card = titled_card("comp_input", "Input 输入框");
    let mut input_row = Container::new("comp_input_row");
    input_row.set_layout(Layout::flex_row().gap(12.0).align(Align::Stretch));
    input_row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    let input1 = Input::new("comp_in1", "请输入内容").on_change(|v| println!("Input: {v}"));
    input_row.add_child(Box::new(input1));
    let input2 = Input::new("comp_in2", "请输入内容")
        .with_value("清诚设计")
        .on_change(|v| println!("Input2: {v}"));
    input_row.add_child(Box::new(input2));
    input_card.add_child(Box::new(input_row));
    s.add_child(Box::new(input_card));
    s.add_child(Box::new(spacer(24.0)));

    // Card 展示
    let mut card_card = titled_card("comp_card", "Container Card 卡片");
    let mut inner_card = Container::new("comp_card_inner");
    inner_card.set_layout(Layout::flex_col().gap(10.0).align(Align::Stretch));
    inner_card.base.style = Style::default()
        .background(Rgba::WHITE)
        .corner_radius(qingcheng::RADIUS_LG)
        .border(Border::new(1.0, qingcheng::neutral::C200))
        .shadow(qingcheng::shadow_soft())
        .padding(Padding::all(24.0));
    inner_card.add_child(Box::new(bold_label(
        "comp_card_t",
        "卡片标题",
        qingcheng::neutral::C900,
        16.0,
    )));
    inner_card.add_child(Box::new(label(
        "comp_card_d",
        "Container Card 使用圆角 lg、边框、内边距 lg 与 soft 阴影构建内容容器，是信息分组的基础组件。",
        qingcheng::neutral::C500,
        13.0,
    )));
    let mut btns = Container::new("comp_card_btns");
    btns.set_layout(Layout::flex_row().gap(8.0).align(Align::Center));
    btns.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    let mut b1 = Button::new("comp_card_b1", "操作").on_click(|| println!("card action"));
    b1.base.style = presets::qingcheng_flame();
    b1.base.size = Size::new(72.0, 34.0);
    let mut b2 = Button::new("comp_card_b2", "取消").on_click(|| println!("card cancel"));
    b2.base.style = presets::qingcheng_ghost();
    b2.base.size = Size::new(72.0, 34.0);
    btns.add_child(Box::new(b1));
    btns.add_child(Box::new(b2));
    inner_card.add_child(Box::new(btns));
    card_card.add_child(Box::new(inner_card));
    s.add_child(Box::new(card_card));
    s.add_child(Box::new(spacer(24.0)));

    // Badge
    let mut badge_card = titled_card("comp_badge", "Badge 徽章");
    let mut badge_row = Container::new("comp_badge_row");
    badge_row.set_layout(Layout::flex_row().gap(12.0).align(Align::Center));
    badge_row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    for (id, text, variant) in [
        ("cb_b1", "主要", BadgeVariant::Primary),
        ("cb_b2", "成功", BadgeVariant::Success),
        ("cb_b3", "警告", BadgeVariant::Warning),
        ("cb_b4", "错误", BadgeVariant::Error),
        ("cb_b5", "信息", BadgeVariant::Info),
    ] {
        badge_row.add_child(Box::new(Badge::new(id, text).with_variant(variant)));
    }
    badge_card.add_child(Box::new(badge_row));
    s.add_child(Box::new(badge_card));
    s.add_child(Box::new(spacer(24.0)));

    // Tabs
    let mut tabs_card = titled_card("comp_tabs", "Tabs 标签页");
    let mut tabs_row = Container::new("comp_tabs_row");
    tabs_row.set_layout(Layout::flex_row().gap(24.0).align(Align::Stretch));
    tabs_row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);

    // 线条样式
    let mut line_col = Container::new("tabs_line_col");
    line_col.set_layout(Layout::flex_col().gap(8.0).align(Align::Stretch));
    line_col.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    line_col.add_child(Box::new(label(
        "tabs_line_l",
        "线条样式",
        qingcheng::neutral::C400,
        12.0,
    )));
    let mut line_tabs = Tabs::new("tabs_line")
        .with_tabs(vec![
            TabItem::new("tl1", "概览"),
            TabItem::new("tl2", "组件"),
            TabItem::new("tl3", "预设"),
        ])
        .with_type(TabsType::Line)
        .with_active(0);
    line_tabs.base.size = Size::new(0.0, 100.0);
    line_tabs.add_child(Box::new(label(
        "tl1_c",
        "概览内容区",
        qingcheng::neutral::C600,
        13.0,
    )));
    line_tabs.add_child(Box::new(label(
        "tl2_c",
        "组件内容区",
        qingcheng::neutral::C600,
        13.0,
    )));
    line_tabs.add_child(Box::new(label(
        "tl3_c",
        "预设内容区",
        qingcheng::neutral::C600,
        13.0,
    )));
    line_col.add_child(Box::new(line_tabs));
    tabs_row.add_child(Box::new(line_col));

    // 卡片样式
    let mut card_col = Container::new("tabs_card_col");
    card_col.set_layout(Layout::flex_col().gap(8.0).align(Align::Stretch));
    card_col.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    card_col.add_child(Box::new(label(
        "tabs_card_l",
        "卡片样式",
        qingcheng::neutral::C400,
        12.0,
    )));
    let mut card_tabs = Tabs::new("tabs_card")
        .with_tabs(vec![
            TabItem::new("tc1", "概览"),
            TabItem::new("tc2", "组件"),
            TabItem::new("tc3", "预设"),
        ])
        .with_type(TabsType::Card)
        .with_active(0);
    card_tabs.base.size = Size::new(0.0, 100.0);
    card_tabs.add_child(Box::new(label(
        "tc1_c",
        "概览内容区",
        qingcheng::neutral::C600,
        13.0,
    )));
    card_tabs.add_child(Box::new(label(
        "tc2_c",
        "组件内容区",
        qingcheng::neutral::C600,
        13.0,
    )));
    card_tabs.add_child(Box::new(label(
        "tc3_c",
        "预设内容区",
        qingcheng::neutral::C600,
        13.0,
    )));
    card_col.add_child(Box::new(card_tabs));
    tabs_row.add_child(Box::new(card_col));

    // 胶囊样式
    let mut pill_col = Container::new("tabs_pill_col");
    pill_col.set_layout(Layout::flex_col().gap(8.0).align(Align::Stretch));
    pill_col.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    pill_col.add_child(Box::new(label(
        "tabs_pill_l",
        "胶囊样式",
        qingcheng::neutral::C400,
        12.0,
    )));
    let mut pill_tabs = Tabs::new("tabs_pill")
        .with_tabs(vec![
            TabItem::new("tp1", "概览"),
            TabItem::new("tp2", "组件"),
            TabItem::new("tp3", "预设"),
        ])
        .with_type(TabsType::Pill)
        .with_active(0);
    pill_tabs.base.size = Size::new(0.0, 100.0);
    pill_tabs.add_child(Box::new(label(
        "tp1_c",
        "概览内容区",
        qingcheng::neutral::C600,
        13.0,
    )));
    pill_tabs.add_child(Box::new(label(
        "tp2_c",
        "组件内容区",
        qingcheng::neutral::C600,
        13.0,
    )));
    pill_tabs.add_child(Box::new(label(
        "tp3_c",
        "预设内容区",
        qingcheng::neutral::C600,
        13.0,
    )));
    pill_col.add_child(Box::new(pill_tabs));
    tabs_row.add_child(Box::new(pill_col));

    tabs_card.add_child(Box::new(tabs_row));
    s.add_child(Box::new(tabs_card));
    s.add_child(Box::new(spacer(24.0)));

    // Dialog / Toast 预览
    let mut dt_card = titled_card("comp_dt", "Dialog 对话框 / Toast 轻提示");
    let mut dt_row = Container::new("comp_dt_row");
    dt_row.set_layout(Layout::flex_row().gap(16.0).align(Align::Stretch));
    dt_row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);

    // Dialog 预览（静态）
    let mut dialog_preview = Container::new("dialog_preview");
    dialog_preview.base.size = Size::new(0.0, 180.0);
    dialog_preview.set_layout(Layout::flex_row().align(Align::Center));
    dialog_preview.base.style = Style::default()
        .background(qingcheng::neutral::C950.with_alpha(0.35))
        .corner_radius(qingcheng::RADIUS_MD)
        .padding(Padding::all(24.0));
    let mut dlg = Container::new("dialog_mock");
    dlg.set_layout(Layout::flex_col().gap(10.0).align(Align::Stretch));
    dlg.base.style = Style::default()
        .background(Rgba::WHITE)
        .corner_radius(qingcheng::RADIUS_LG)
        .border(Border::new(1.0, qingcheng::neutral::C200))
        .shadow(qingcheng::shadow_float())
        .padding(Padding::all(20.0));
    dlg.add_child(Box::new(bold_label(
        "dlg_t",
        "确认操作",
        qingcheng::neutral::C900,
        16.0,
    )));
    dlg.add_child(Box::new(label(
        "dlg_d",
        "确定要删除吗？此操作不可撤销。",
        qingcheng::neutral::C500,
        13.0,
    )));
    let mut dlg_btns = Container::new("dlg_btns");
    dlg_btns.set_layout(Layout::flex_row().gap(8.0).align(Align::End));
    dlg_btns.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    let mut db1 = Button::new("dlg_b1", "取消");
    db1.base.style = presets::qingcheng_ghost();
    db1.base.size = Size::new(60.0, 32.0);
    let mut db2 = Button::new("dlg_b2", "确定");
    db2.base.style = presets::danger();
    db2.base.size = Size::new(60.0, 32.0);
    dlg_btns.add_child(Box::new(db1));
    dlg_btns.add_child(Box::new(db2));
    dlg.add_child(Box::new(dlg_btns));
    dialog_preview.add_child(Box::new(dlg));
    dt_row.add_child(Box::new(dialog_preview));

    // Toast 预览（静态）
    let mut toast_preview = Container::new("toast_preview");
    toast_preview.base.size = Size::new(0.0, 180.0);
    toast_preview.set_layout(Layout::flex_row().align(Align::Center));
    toast_preview.base.style = Style::default()
        .background(qingcheng::neutral::C100)
        .corner_radius(qingcheng::RADIUS_LG)
        .padding(Padding::all(24.0));
    let mut toast_mock = Container::new("toast_mock");
    toast_mock.set_layout(Layout::flex_row().gap(10.0).align(Align::Center));
    toast_mock.base.style = Style::default()
        .background(Rgba::WHITE)
        .corner_radius(qingcheng::RADIUS_LG)
        .border(Border::new(1.0, qingcheng::neutral::C200))
        .shadow(qingcheng::shadow_float())
        .padding(Padding::symmetric(16.0, 12.0));
    let mut dot = Container::new("toast_dot");
    dot.base.size = Size::new(20.0, 20.0);
    dot.base.style = Style::default()
        .background(qingcheng::semantic::SUCCESS)
        .corner_radius(qingcheng::RADIUS_FULL)
        .padding(Padding::all(0.0));
    toast_mock.add_child(Box::new(dot));
    toast_mock.add_child(Box::new(bold_label(
        "toast_t",
        "操作成功",
        qingcheng::neutral::C900,
        14.0,
    )));
    toast_preview.add_child(Box::new(toast_mock));
    dt_row.add_child(Box::new(toast_preview));

    dt_card.add_child(Box::new(dt_row));
    s.add_child(Box::new(dt_card));
    s.add_child(Box::new(spacer(24.0)));

    // Checkbox / Slider / Select
    let mut form_card = titled_card("comp_form", "Checkbox / Slider / Select");
    let mut form_row = Container::new("comp_form_row");
    form_row.set_layout(Layout::flex_row().gap(24.0).align(Align::Stretch));
    form_row.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);

    // Checkbox 列
    let mut cb_col = Container::new("form_cb_col");
    cb_col.set_layout(Layout::flex_col().gap(10.0).align(Align::Stretch));
    cb_col.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    cb_col.add_child(Box::new(label(
        "form_cb_l",
        "Checkbox",
        qingcheng::neutral::C400,
        12.0,
    )));
    cb_col.add_child(Box::new(
        Checkbox::new("form_cb1", "已选中选项").checked(true),
    ));
    cb_col.add_child(Box::new(Checkbox::new("form_cb2", "未选中选项")));
    form_row.add_child(Box::new(cb_col));

    // Slider 列
    let mut sl_col = Container::new("form_sl_col");
    sl_col.set_layout(Layout::flex_col().gap(10.0).align(Align::Stretch));
    sl_col.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    sl_col.add_child(Box::new(label(
        "form_sl_l",
        "Slider",
        qingcheng::neutral::C400,
        12.0,
    )));
    let slider = Slider::new("form_slider")
        .range(0.0, 100.0)
        .step(1.0)
        .value(50.0)
        .on_change(|v| println!("Slider: {v:.0}"));
    sl_col.add_child(Box::new(slider));
    let mut sl_range = Container::new("form_sl_range");
    sl_range.set_layout(row_between(0.0));
    sl_range.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    sl_range.add_child(Box::new(label(
        "sl_r1",
        "0",
        qingcheng::neutral::C400,
        11.0,
    )));
    sl_range.add_child(Box::new(label(
        "sl_r2",
        "50",
        qingcheng::neutral::C400,
        11.0,
    )));
    sl_range.add_child(Box::new(label(
        "sl_r3",
        "100",
        qingcheng::neutral::C400,
        11.0,
    )));
    sl_col.add_child(Box::new(sl_range));
    form_row.add_child(Box::new(sl_col));

    // Select 列
    let mut sel_col = Container::new("form_sel_col");
    sel_col.set_layout(Layout::flex_col().gap(10.0).align(Align::Stretch));
    sel_col.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    sel_col.add_child(Box::new(label(
        "form_sel_l",
        "Select",
        qingcheng::neutral::C400,
        12.0,
    )));
    let select = Select::new("form_select", "请选择...")
        .with_options(vec![
            SelectOption::new("opt1", "清诚设计"),
            SelectOption::new("opt2", "火焰主题"),
            SelectOption::new("opt3", "生长主题"),
        ])
        .with_selected(0)
        .on_change(|v| println!("Select: {v}"));
    sel_col.add_child(Box::new(select));
    form_row.add_child(Box::new(sel_col));

    form_card.add_child(Box::new(form_row));
    s.add_child(Box::new(form_card));
    s
}

// ==================== Section 9: 预设样式 ====================

fn build_presets() -> Container {
    let mut s = section_wrap("sec_presets");
    s.add_child(Box::new(section_header(
        "hdr_presets",
        "预设样式",
        "Presets · 代码与效果对照",
    )));

    // qingcheng_flame
    s.add_child(Box::new(preset_row(
        "preset_flame",
        "qingcheng_flame()",
        qingcheng::flame::C400,
        "background(flame::C500)\nhover_background(flame::C400)\ncorner_radius(RADIUS_MD)\ntext_color(neutral::C0)",
        preset_effect_button("pe_flame", "火焰按钮", presets::qingcheng_flame()),
    )));

    // qingcheng_growth
    s.add_child(Box::new(preset_row(
        "preset_growth",
        "qingcheng_growth()",
        qingcheng::growth::C400,
        "background(growth::C700)\nhover_background(growth::C600)\ncorner_radius(RADIUS_MD)\ntext_color(neutral::C0)",
        preset_effect_button("pe_growth", "生长按钮", presets::qingcheng_growth()),
    )));

    // qingcheng_ghost
    s.add_child(Box::new(preset_row(
        "preset_ghost",
        "qingcheng_ghost()",
        qingcheng::neutral::C400,
        "background(transparent)\nhover_background(neutral::C100)\nborder(1px, neutral::C300)\ncorner_radius(RADIUS_MD)",
        preset_effect_button("pe_ghost", "幽灵按钮", presets::qingcheng_ghost()),
    )));

    // qingcheng_card
    s.add_child(Box::new(preset_row(
        "preset_card",
        "qingcheng_card()",
        qingcheng::flame::C400,
        "background(neutral::C0)\nborder(1px, neutral::C200)\ncorner_radius(RADIUS_LG)\nshadow(shadow_soft)\npadding(SPACING_LG)",
        preset_effect_card("pe_card"),
    )));

    // qingcheng_input
    s.add_child(Box::new(preset_row(
        "preset_input",
        "qingcheng_input()",
        qingcheng::flame::C400,
        "background(neutral::C0)\nborder(1px, neutral::C300)\ncorner_radius(RADIUS_MD)\npadding(SPACING_MD)\nfocus_border(flame::C500)",
        preset_effect_input("pe_input"),
    )));

    s
}

fn preset_row(id: &str, name: &str, name_color: Rgba, code: &str, effect: Container) -> Container {
    let mut row = Container::new(id);
    row.set_layout(Layout::flex_row().gap(0.0).align(Align::Stretch));
    row.base.size = Size::new(0.0, 160.0);
    row.base.style = Style::default()
        .background(Rgba::WHITE)
        .corner_radius(qingcheng::RADIUS_XL)
        .border(Border::new(1.0, qingcheng::neutral::C200))
        .padding(Padding::all(0.0))
        .shadow(qingcheng::shadow_soft());

    // 左侧代码面板 —— 占 42% 宽度
    let mut code_panel = Container::new(&format!("{id}_code"));
    code_panel.base.size = Size::new(0.42, 160.0);
    code_panel.set_layout(Layout::flex_col().gap(10.0).align(Align::Stretch));
    code_panel.base.style = Style::default()
        .background(qingcheng::neutral::C950)
        .corner_radius(0.0)
        .padding(Padding::all(20.0));
    code_panel.add_child(Box::new(bold_label(
        &format!("{id}_n"),
        name,
        name_color,
        12.0,
    )));
    let mut code_label = Label::new(&format!("{id}_c"), code)
        .with_foreground(qingcheng::neutral::C300)
        .with_text_size(11.0)
        .with_line_height(1.6);
    code_label.base.size = Size::new(0.0, 0.0);
    code_panel.add_child(Box::new(code_label));
    row.add_child(Box::new(code_panel));

    // 右侧效果面板 —— 占 58% 宽度
    let mut effect_panel = Container::new(&format!("{id}_effect"));
    effect_panel.base.size = Size::new(0.58, 120.0);
    effect_panel.set_layout(Layout::flex_row().align(Align::Center));
    effect_panel.base.style = Style::default()
        .background(qingcheng::neutral::C50)
        .corner_radius(0.0)
        .padding(Padding::all(32.0));
    effect_panel.add_child(Box::new(effect));
    row.add_child(Box::new(effect_panel));

    let mut wrapper = Container::new(&format!("{id}_wrap"));
    wrapper.set_layout(Layout::flex_col().gap(0.0).align(Align::Stretch));
    wrapper.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::new(0.0, 0.0, 0.0, 20.0))
        .corner_radius(0.0);
    wrapper.add_child(Box::new(row));
    wrapper
}

fn preset_effect_button(id: &str, text: &str, style: Style) -> Container {
    let mut btn = Button::new(id, text);
    btn.base.style = style;
    btn.base.size = Size::new(96.0, 38.0);
    let mut c = Container::new(&format!("{id}_wrap"));
    c.set_layout(Layout::flex_row().align(Align::Center));
    c.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    c.add_child(Box::new(btn));
    c
}

fn preset_effect_card(id: &str) -> Container {
    let mut inner = Container::new(id);
    inner.set_layout(Layout::flex_col().gap(6.0).align(Align::Stretch));
    inner.base.style = Style::default()
        .background(Rgba::WHITE)
        .corner_radius(qingcheng::RADIUS_LG)
        .border(Border::new(1.0, qingcheng::neutral::C200))
        .shadow(qingcheng::shadow_soft())
        .padding(Padding::all(20.0));
    inner.base.size = Size::new(200.0, 80.0);
    inner.add_child(Box::new(bold_label(
        &format!("{id}_t"),
        "卡片标题",
        qingcheng::neutral::C900,
        14.0,
    )));
    inner.add_child(Box::new(label(
        &format!("{id}_d"),
        "卡片内容示例文本",
        qingcheng::neutral::C500,
        12.0,
    )));
    let mut c = Container::new(&format!("{id}_wrap"));
    c.set_layout(Layout::flex_row().align(Align::Center));
    c.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    c.add_child(Box::new(inner));
    c
}

fn preset_effect_input(id: &str) -> Container {
    let mut input = Input::new(id, "请输入内容");
    input.base.size = Size::new(200.0, 36.0);
    let mut c = Container::new(&format!("{id}_wrap"));
    c.set_layout(Layout::flex_row().align(Align::Center));
    c.base.style = Style::default()
        .background(Rgba::TRANSPARENT)
        .padding(Padding::all(0.0))
        .corner_radius(0.0);
    c.add_child(Box::new(input));
    c
}
