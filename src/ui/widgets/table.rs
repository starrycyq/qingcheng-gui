use crate::framework::{Action, ComponentBase, Event, Padding, Rect, Rgba, Style};
use crate::impl_component_base;
use crate::renderer::Renderer;

/// 简单表格组件：表头 + 斑马纹数据行，列宽均分。支持点击选中行。
/// 大量行时由外层 ScrollContainer 承载滚动。
pub struct Table {
    pub base: ComponentBase,
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
    header_bg: Rgba,
    header_fg: Rgba,
    row_bg_alt: Rgba,
    cell_fg: Rgba,
    row_height: f32,
    header_height: f32,
    /// 当前选中行（None = 未选中）
    selected: Option<usize>,
    /// 选中回调
    on_select: Option<Box<dyn Fn(Option<usize>) + 'static>>,
}

impl Table {
    pub fn new(id: &str, headers: Vec<&str>) -> Self {
        use crate::framework::qingcheng;
        let mut base = ComponentBase::new(id).with_size(400.0, 0.0);
        base.style = Style::default()
            .background(qingcheng::light::BG_PRIMARY)
            .padding(Padding::all(0.0));

        Self {
            headers: headers.iter().map(|s| s.to_string()).collect(),
            rows: Vec::new(),
            header_bg: qingcheng::light::BG_SECONDARY,
            header_fg: qingcheng::light::TEXT_PRIMARY,
            row_bg_alt: qingcheng::light::BG_TERTIARY,
            cell_fg: qingcheng::light::TEXT_SECONDARY,
            row_height: 32.0,
            header_height: 36.0,
            selected: None,
            on_select: None,
            base,
        }
    }

    #[allow(dead_code)]
    pub fn with_rect(mut self, x: f32, y: f32, w: f32, h: f32) -> Self {
        self.base.rect = Rect::new(x, y, w, h);
        self.base.relative_rect = Rect::new(x, y, w, h);
        if w > 0.0 || h > 0.0 {
            self.base.size = crate::framework::Size::new(w, h);
        }
        self
    }

    /// 链式设置尺寸（flex 下 0 表示 auto 拉伸）
    pub fn with_size(mut self, w: f32, h: f32) -> Self {
        self.base.size = crate::framework::Size::new(w, h);
        self
    }

    /// 设置数据行（每行单元格数量应与表头一致）
    pub fn with_rows(mut self, rows: Vec<Vec<&str>>) -> Self {
        self.rows = rows
            .iter()
            .map(|row| row.iter().map(|c| c.to_string()).collect())
            .collect();
        self
    }

    /// 设置行高（默认 32）
    pub fn with_row_height(mut self, h: f32) -> Self {
        self.row_height = h.max(16.0);
        self
    }

    /// 单元格文字颜色
    pub fn with_cell_foreground(mut self, color: Rgba) -> Self {
        self.cell_fg = color;
        self
    }

    /// 选中行回调（点击行时触发，参数为选中行索引）
    pub fn on_select<F>(mut self, callback: F) -> Self
    where
        F: Fn(Option<usize>) + 'static,
    {
        self.on_select = Some(Box::new(callback));
        self
    }

    /// 当前选中行
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// 设置选中行
    pub fn set_selected(&mut self, index: Option<usize>) {
        self.selected = index;
    }

    /// 点击命中行号（给定窗口坐标）
    fn row_at(&self, x: f32, y: f32) -> Option<usize> {
        let rect = self.base.rect;
        let padding = self.base.style.padding;
        let content_x = rect.x + padding.left;
        let content_y = rect.y + padding.top;
        let usable_w = (rect.w - padding.left - padding.right).max(0.0);
        if x < content_x || x > content_x + usable_w {
            return None;
        }
        let local_y = y - content_y - self.header_height;
        if local_y < 0.0 {
            return None; // 表头区域
        }
        let n = self.rows.len();
        if n == 0 {
            return None;
        }
        Some((local_y / self.row_height).floor() as usize).filter(|r| *r < n)
    }

    /// 内容总高度（表头 + 所有行），供 ScrollContainer 内容尺寸
    pub fn content_height(&self) -> f32 {
        self.header_height + self.rows.len() as f32 * self.row_height
    }

    /// 列 x 起点（相对组件左上角，已扣 padding）
    fn column_x(&self, col: usize, usable_w: f32) -> f32 {
        let n = self.headers.len().max(1) as f32;
        let col_w = usable_w / n;
        col as f32 * col_w
    }

    /// 单元格文字绘制：垂直居中在单元格内
    fn draw_cell(&self, renderer: &mut Renderer, text: &str, x: f32, y: f32, h: f32, color: Rgba) {
        if text.is_empty() {
            return;
        }
        let font_size = self.base.style.text_style.size;
        // 文字垂直居中：单元格中心 - 文字高度的一半（估算 1.2em）
        let text_h = font_size * 1.2;
        let ty = y + (h - text_h) / 2.0;
        renderer.draw_text(
            text,
            x + 8.0,
            ty,
            &crate::text::TextStyle {
                size: font_size,
                color: [
                    color.r,
                    color.g,
                    color.b,
                    color.a * self.base.effective_opacity(),
                ],
                font_style: crate::text::FontStyle::Regular,
                letter_spacing: 0.0,
                line_height: 1.2,
                shadow: None,
                outline: None,
                glow: None,
                gradient: None,
                underline: false,
                underline_color: [0.0, 0.0, 0.0, 0.0],
            },
        );
    }
}

impl_component_base!(Table {
    fn size_hint(&self) -> crate::framework::Size {
        // auto 布局：宽度未设返回 0（让父容器 distribute_grow 拉伸填满），
        // 高度返回内容总高（表头+行）——单独用时 distribute fixed 给高度，
        // 在 ScrollContainer 内时高度由 ScrollContainer apply_layout 用 Table rect 计算。
        let h = if self.base.size.height > 0.0 {
            self.base.size.height
        } else {
            self.content_height()
        };
        let w = if self.base.size.width > 0.0 {
            self.base.size.width
        } else {
            0.0
        };
        crate::framework::Size::new(w, h)
    }

    fn update(&mut self, _dt: f32, events: &[Event]) -> Vec<crate::framework::Action> {
        let mut actions = Vec::new();
        for event in events {
            if let Event::MouseDown { x, y, .. } = event {
                if let Some(row) = self.row_at(*x, *y) {
                    self.selected = Some(row);
                    if let Some(ref cb) = self.on_select {
                        cb(Some(row));
                    }
                    actions.push(Action::Custom {
                        name: "table_row_selected".into(),
                        data: row.to_le_bytes().to_vec(),
                    });
                } else {
                    // 点到表头或空白处：取消选中
                    self.selected = None;
                    if let Some(ref cb) = self.on_select {
                        cb(None);
                    }
                }
            }
        }
        actions
    }

    fn render(&self, renderer: &mut Renderer) {
        if !self.base.visible || self.headers.is_empty() {
            return;
        }

        let rect = self.base.effective_rect();
        let padding = self.base.style.padding;
        let usable_w = (rect.w - padding.left - padding.right).max(0.0);
        let alpha = self.base.effective_opacity();

        // ===== 表头背景 =====
        let header_rect = Rect::new(
            rect.x + padding.left,
            rect.y + padding.top,
            usable_w,
            self.header_height,
        );
        renderer.draw_rounded_rect(
            header_rect.x,
            header_rect.y,
            header_rect.w,
            header_rect.h,
            6.0,
            [
                self.header_bg.r,
                self.header_bg.g,
                self.header_bg.b,
                self.header_bg.a * alpha,
            ],
        );

        // ===== 表头文字 =====
        for (i, h) in self.headers.iter().enumerate() {
            let cx = rect.x + padding.left + self.column_x(i, usable_w);
            self.draw_cell(
                renderer,
                h,
                cx,
                header_rect.y,
                self.header_height,
                self.header_fg,
            );
        }

        // ===== 数据行（斑马纹 + 选中高亮）=====
        for (r, row) in self.rows.iter().enumerate() {
            let y = header_rect.y + self.header_height + r as f32 * self.row_height;
            if r % 2 == 1 {
                renderer.draw_rounded_rect(
                    rect.x + padding.left,
                    y,
                    usable_w,
                    self.row_height,
                    4.0,
                    [
                        self.row_bg_alt.r,
                        self.row_bg_alt.g,
                        self.row_bg_alt.b,
                        self.row_bg_alt.a * alpha,
                    ],
                );
            }
            // 选中行高亮（覆盖斑马纹）
            if self.selected == Some(r) {
                renderer.draw_rounded_rect(
                    rect.x + padding.left,
                    y,
                    usable_w,
                    self.row_height,
                    4.0,
                    crate::framework::qingcheng::flame::C500.with_alpha(0.12 * alpha).to_array(),
                );
            }
            // 单元格文字（行数据不足表头时补空）
            for (c, _col) in self.headers.iter().enumerate() {
                let cx = rect.x + padding.left + self.column_x(c, usable_w);
                let text = row.get(c).map(|s| s.as_str()).unwrap_or("");
                self.draw_cell(
                    renderer,
                    text,
                    cx,
                    y,
                    self.row_height,
                    self.cell_fg,
                );
            }
        }
    }
});

#[cfg(test)]
mod tests {
    use super::*;
    use crate::framework::Component;

    #[test]
    fn test_table_creation() {
        let t = Table::new("tbl", vec!["姓名", "年龄"]);
        assert_eq!(t.id(), "tbl");
        assert_eq!(t.headers.len(), 2);
    }

    #[test]
    fn test_table_with_rows() {
        let t = Table::new("tbl", vec!["A", "B"]).with_rows(vec![vec!["1", "2"], vec!["3", "4"]]);
        assert_eq!(t.rows.len(), 2);
        assert_eq!(t.rows[0][0], "1");
        assert_eq!(t.rows[1][1], "4");
    }

    #[test]
    fn test_table_content_height() {
        let t = Table::new("tbl", vec!["A", "B"])
            .with_rows(vec![vec!["1", "2"], vec!["3", "4"], vec!["5", "6"]])
            .with_row_height(40.0);
        // 36 header + 3*40 rows
        assert_eq!(t.content_height(), 36.0 + 120.0);
    }

    #[test]
    fn test_table_column_x() {
        let t = Table::new("tbl", vec!["A", "B", "C"]);
        // usable_w=300，三列均分：x = 0, 100, 200
        assert!((t.column_x(0, 300.0) - 0.0).abs() < 0.001);
        assert!((t.column_x(1, 300.0) - 100.0).abs() < 0.001);
        assert!((t.column_x(2, 300.0) - 200.0).abs() < 0.001);
    }

    #[test]
    fn test_table_size_hint() {
        let mut t = Table::new("tbl", vec!["A"]).with_rows(vec![vec!["1"]]);
        t.base.size = crate::framework::Size::new(0.0, 0.0); // 清默认 size，让 size_hint 按内容估算
        let hint = t.size_hint();
        // auto 宽度 0（grow），高度 = 表头 36 + 1 行 32
        assert!((hint.width - 0.0).abs() < 0.001);
        assert!((hint.height - 68.0).abs() < 0.001);
    }

    // ==================== 点击选中 ====================

    #[test]
    fn test_table_click_selects_row() {
        use crate::framework::{Component, MouseButton};
        let mut t = Table::new("tbl", vec!["A", "B"])
            .with_rect(0.0, 0.0, 300.0, 200.0)
            .with_rows(vec![vec!["1", "2"], vec!["3", "4"], vec!["5", "6"]]);
        assert_eq!(t.selected(), None);

        // 点第二行（header 36 + row_height 32 = y 68..100）
        t.update(
            0.0,
            &[Event::MouseDown {
                x: 50.0,
                y: 80.0,
                button: MouseButton::Left,
            }],
        );
        assert_eq!(t.selected(), Some(1), "点击第二行应选中索引 1");

        // 点表头：取消选中
        t.update(
            0.0,
            &[Event::MouseDown {
                x: 50.0,
                y: 10.0,
                button: MouseButton::Left,
            }],
        );
        assert_eq!(t.selected(), None, "点表头应取消选中");
    }

    #[test]
    fn test_table_on_select_callback() {
        use std::sync::{Arc, Mutex};
        let selected = Arc::new(Mutex::new(Vec::<Option<usize>>::new()));
        let sink = selected.clone();
        let mut t = Table::new("tbl", vec!["A"])
            .with_rect(0.0, 0.0, 300.0, 200.0)
            .with_rows(vec![vec!["1"], vec!["2"]])
            .on_select(move |idx| sink.lock().unwrap().push(idx));

        t.update(
            0.0,
            &[Event::MouseDown {
                x: 10.0,
                y: 50.0,
                button: crate::framework::MouseButton::Left,
            }],
        );
        // y=50：local_y = 50 - 36 = 14，在第一行内 → 选中行 0
        assert_eq!(*selected.lock().unwrap(), vec![Some(0)]);

        // 点表头
        t.update(
            0.0,
            &[Event::MouseDown {
                x: 10.0,
                y: 10.0,
                button: crate::framework::MouseButton::Left,
            }],
        );
        assert_eq!(*selected.lock().unwrap(), vec![Some(0), None]);
    }

    #[test]
    fn test_table_set_selected() {
        let mut t = Table::new("tbl", vec!["A"]).with_rows(vec![vec!["1"], vec!["2"]]);
        t.set_selected(Some(1));
        assert_eq!(t.selected(), Some(1));
        t.set_selected(None);
        assert_eq!(t.selected(), None);
    }
}
