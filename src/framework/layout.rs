//! Flex 布局引擎
//!
//! 支持 Flex、Stack、Grid、Absolute 四种布局模式。
//! 负责将子组件按照布局规则排列，计算每个子组件的最终位置和尺寸。

/// 矩形区域（逻辑像素）
#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn contains(&self, px: f32, py: f32) -> bool {
        // 左下边界包含，右上边界不包含——避免相邻组件共享边界时同时响应
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

/// 尺寸（宽高）
#[derive(Clone, Debug, Default)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

impl Size {
    pub fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }
}

/// 布局方向
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Direction {
    Horizontal,
    Vertical,
}

/// 交叉轴对齐方式
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Align {
    Start,
    Center,
    #[allow(dead_code)]
    End,
    Stretch,
}

/// 主轴对齐方式
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(dead_code)]
pub enum Justify {
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
}

/// 布局配置（枚举，支持多种布局模式）
#[derive(Clone, Debug)]
pub enum Layout {
    /// Flex 弹性布局
    Flex {
        direction: Direction,
        align: Align,
        justify: Justify,
        gap: f32,
        wrap: bool,
    },
    /// 绝对定位
    Absolute { x: f32, y: f32, w: f32, h: f32 },
    /// 堆叠布局（子组件层叠）
    Stack { align: Align },
    /// 网格布局
    Grid {
        columns: u32,
        rows: u32,
        gap_x: f32,
        gap_y: f32,
    },
}

impl Default for Layout {
    fn default() -> Self {
        Layout::Flex {
            direction: Direction::Vertical,
            align: Align::Start,
            justify: Justify::Start,
            gap: 0.0,
            wrap: false,
        }
    }
}

impl Layout {
    pub fn flex_row() -> Self {
        Layout::Flex {
            direction: Direction::Horizontal,
            align: Align::Stretch,
            justify: Justify::Start,
            gap: 0.0,
            wrap: false,
        }
    }

    pub fn flex_col() -> Self {
        Layout::Flex {
            direction: Direction::Vertical,
            align: Align::Stretch,
            justify: Justify::Start,
            gap: 0.0,
            wrap: false,
        }
    }

    /// 网格布局：`columns` 列 `rows` 行（`rows` 传 0 表示按子组件数量自动推算）
    pub fn grid(columns: u32, rows: u32) -> Self {
        Layout::Grid {
            columns,
            rows,
            gap_x: 0.0,
            gap_y: 0.0,
        }
    }

    /// 堆叠布局：所有子组件层叠在容器内，按 `align` 对齐
    pub fn stack(align: Align) -> Self {
        Layout::Stack { align }
    }

    /// 绝对定位布局：子组件按自身 `relative_rect` 排布
    pub fn absolute(x: f32, y: f32, w: f32, h: f32) -> Self {
        Layout::Absolute { x, y, w, h }
    }

    pub fn gap(mut self, new_gap: f32) -> Self {
        match &mut self {
            Layout::Flex { gap, .. } => *gap = new_gap,
            // Grid 的间距同样叫 gap：不处理会被静默忽略（写了 gap 却没有任何效果）
            Layout::Grid { gap_x, gap_y, .. } => {
                *gap_x = new_gap;
                *gap_y = new_gap;
            }
            _ => {}
        }
        self
    }

    /// 网格布局的水平/垂直间距（只对 `Layout::Grid` 生效）
    pub fn gap_xy(mut self, gap_x: f32, gap_y: f32) -> Self {
        if let Layout::Grid {
            gap_x: gx,
            gap_y: gy,
            ..
        } = &mut self
        {
            *gx = gap_x;
            *gy = gap_y;
        }
        self
    }

    pub fn align(mut self, new_align: Align) -> Self {
        match &mut self {
            Layout::Flex { align, .. } => *align = new_align,
            Layout::Stack { align } => *align = new_align,
            _ => {}
        }
        self
    }

    #[allow(dead_code)]
    pub fn justify(mut self, new_justify: Justify) -> Self {
        if let Layout::Flex {
            ref mut justify, ..
        } = self
        {
            *justify = new_justify;
        }
        self
    }

    pub fn wrap(mut self, new_wrap: bool) -> Self {
        if let Layout::Flex { ref mut wrap, .. } = self {
            *wrap = new_wrap;
        }
        self
    }
}

/// Flex 布局引擎
pub struct LayoutEngine;

impl LayoutEngine {
    /// 计算 Flex 布局（支持换行）
    pub fn compute_flex_layout_wrap(
        direction: Direction,
        align: Align,
        justify: Justify,
        gap: f32,
        wrap: bool,
        container: Rect,
        children: &[(f32, f32)],
    ) -> Vec<Rect> {
        if children.is_empty() {
            return Vec::new();
        }

        let is_row = direction == Direction::Horizontal;
        let container_main = if is_row { container.w } else { container.h };
        let _container_cross = if is_row { container.h } else { container.w };

        if !wrap {
            return Self::compute_flex_single_line(
                direction, align, justify, gap, container, children,
            );
        }

        // 换行模式
        let mut results = Vec::with_capacity(children.len());
        let mut current_line: Vec<usize> = Vec::new();
        let mut current_main = 0.0f32;
        let mut cross_offset = 0.0f32;

        // 第一遍：分行
        let mut lines: Vec<Vec<usize>> = Vec::new();
        for (i, child) in children.iter().enumerate() {
            let child_main = if is_row { child.0 } else { child.1 };
            let gap_for_new = if current_line.is_empty() { 0.0 } else { gap };

            if current_main + gap_for_new + child_main > container_main && !current_line.is_empty()
            {
                lines.push(std::mem::take(&mut current_line));
                current_main = 0.0;
            }

            let gap_for_add = if current_line.is_empty() { 0.0 } else { gap };
            current_main += gap_for_add + child_main;
            current_line.push(i);
        }
        if !current_line.is_empty() {
            lines.push(current_line);
        }

        // 第二遍：计算每行的位置
        for line in &lines {
            let line_sizes: Vec<(f32, f32)> = line.iter().map(|&i| children[i]).collect();

            // 用容器的交叉轴尺寸初始化 line_rect，让 compute_flex_single_line
            // 能正确处理 Stretch；换行模式下我们会手动覆盖交叉轴结果
            let line_rect = if is_row {
                Rect::new(0.0, 0.0, container.w, container.h)
            } else {
                Rect::new(0.0, 0.0, container.w, container.h)
            };

            let line_results = Self::compute_flex_single_line(
                direction,
                align,
                justify,
                gap,
                line_rect,
                &line_sizes,
            );

            // 从自然尺寸计算行高/行宽（不依赖 compute_flex_single_line 的交叉轴结果）
            let max_cross = line
                .iter()
                .map(|&i| if is_row { children[i].1 } else { children[i].0 })
                .fold(0.0f32, f32::max);

            for (j, &child_idx) in line.iter().enumerate() {
                let mut r = line_results[j];
                let child_cross = if is_row {
                    children[child_idx].1
                } else {
                    children[child_idx].0
                };

                if is_row {
                    // 重置交叉轴位置，忽略 compute_flex_single_line 的交叉轴结果
                    r.y = cross_offset;
                    // 按 align 在行内定位交叉轴
                    match align {
                        Align::Stretch => {
                            r.h = max_cross;
                        }
                        Align::Start => {
                            r.h = child_cross.max(0.0);
                        }
                        Align::Center => {
                            r.h = child_cross.max(0.0);
                            r.y += (max_cross - r.h).max(0.0) * 0.5;
                        }
                        Align::End => {
                            r.h = child_cross.max(0.0);
                            r.y += (max_cross - r.h).max(0.0);
                        }
                    }
                } else {
                    r.x = cross_offset;
                    match align {
                        Align::Stretch => {
                            r.w = max_cross;
                        }
                        Align::Start => {
                            r.w = child_cross.max(0.0);
                        }
                        Align::Center => {
                            r.w = child_cross.max(0.0);
                            r.x += (max_cross - r.w).max(0.0) * 0.5;
                        }
                        Align::End => {
                            r.w = child_cross.max(0.0);
                            r.x += (max_cross - r.w).max(0.0);
                        }
                    }
                }
                results.push((child_idx, r));
            }

            cross_offset += max_cross + gap;
        }

        results.sort_by_key(|(idx, _)| *idx);
        results.into_iter().map(|(_, r)| r).collect()
    }

    /// 单行 Flex 布局（不换行）
    fn compute_flex_single_line(
        direction: Direction,
        align: Align,
        justify: Justify,
        gap: f32,
        container: Rect,
        children: &[(f32, f32)],
    ) -> Vec<Rect> {
        let is_row = direction == Direction::Horizontal;
        let container_main = if is_row { container.w } else { container.h };
        let container_cross = if is_row { container.h } else { container.w };

        // 计算主轴总尺寸
        let total_main: f32 = children
            .iter()
            .map(|c| if is_row { c.0 } else { c.1 })
            .sum();
        let total_gap = gap * (children.len().saturating_sub(1) as f32);
        let available = (container_main - total_main - total_gap).max(0.0);

        // 主轴对齐偏移
        let (main_offset, gap_between) = match justify {
            Justify::Start => (0.0, gap),
            Justify::Center => (available * 0.5, gap),
            Justify::End => (available, gap),
            Justify::SpaceBetween => {
                if children.len() > 1 {
                    (0.0, gap + available / (children.len() - 1) as f32)
                } else {
                    (available * 0.5, gap)
                }
            }
            Justify::SpaceAround => {
                if children.len() > 0 {
                    (
                        available / (children.len() * 2) as f32,
                        gap + available / children.len() as f32,
                    )
                } else {
                    (0.0, gap)
                }
            }
        };

        let mut results = Vec::with_capacity(children.len());
        let mut current_main = main_offset;

        for child in children {
            let child_main = if is_row { child.0 } else { child.1 };
            let child_cross = if is_row { child.1 } else { child.0 };

            // Stretch 对齐时，交叉轴尺寸始终填满容器
            let cross_size = if align == Align::Stretch {
                container_cross.max(0.0)
            } else if child_cross > 0.0 {
                child_cross
            } else {
                child_cross.max(0.0)
            };

            let cross_offset = match align {
                Align::Start => 0.0,
                Align::Center => (container_cross - cross_size).max(0.0) * 0.5,
                Align::End => (container_cross - cross_size).max(0.0),
                Align::Stretch => 0.0,
            };

            let (x, y, w, h) = if is_row {
                (current_main, cross_offset, child_main, cross_size)
            } else {
                (cross_offset, current_main, cross_size, child_main)
            };

            results.push(Rect::new(x, y, w, h));
            current_main += child_main + gap_between;
        }

        results
    }

    /// 计算 Stack 堆叠布局
    pub fn compute_stack_layout(
        align: Align,
        container: Rect,
        children: &[(f32, f32)],
    ) -> Vec<Rect> {
        children
            .iter()
            .map(|(w, h)| match align {
                Align::Start => Rect::new(0.0, 0.0, *w, *h),
                Align::Center => {
                    Rect::new((container.w - w) * 0.5, (container.h - h) * 0.5, *w, *h)
                }
                Align::End => Rect::new(container.w - w, container.h - h, *w, *h),
                Align::Stretch => Rect::new(0.0, 0.0, container.w, container.h),
            })
            .collect()
    }

    /// 计算 Grid 网格布局
    pub fn compute_grid_layout(
        columns: u32,
        rows: u32,
        gap_x: f32,
        gap_y: f32,
        container: Rect,
        children: &[(f32, f32)],
    ) -> Vec<Rect> {
        let cols = columns.max(1) as f32;
        let rows = rows.max(1) as f32;
        let total_gap_x = gap_x * (cols - 1.0);
        let total_gap_y = gap_y * (rows - 1.0);
        let cell_w = ((container.w - total_gap_x) / cols).max(1.0);
        let cell_h = ((container.h - total_gap_y) / rows).max(1.0);

        children
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let col = i as f32 % cols;
                let row = (i as f32 / cols).floor();
                Rect::new(
                    col * (cell_w + gap_x),
                    row * (cell_h + gap_y),
                    cell_w,
                    cell_h,
                )
            })
            .collect()
    }

    ///
    /// 主轴尺寸语义（启发式）:
    /// - `> 1.0`  → 固定像素尺寸，不参与剩余空间分配
    /// - `0.0 < m <= 1.0` → 比例因子，按 `m / ratio_total` 分配剩余空间
    /// - `<= 0.0` → 自动撑开，所有 auto 项平分剩余空间
    ///
    /// 修改后的主轴尺寸直接写回 sizes。
    /// Flex 尺寸分配：fixed 保持，auto(grow) 拉伸填满剩余主轴空间。
    ///
    /// # size_hint 语义（重要契约，踩坑总结）
    /// 子组件 size_hint 返回的宽高有三种语义，取决于消费方：
    /// - **flex 布局（本函数）**：主轴尺寸 **> 1.0 视为 fixed 保持**；
    ///   **≤ 1.0（含 0）视为 auto-grow**，按剩余空间比例拉伸填满。
    ///   所以 auto 子组件在 flex 里应返回 0（不是固定值）。
    /// - **ScrollContainer**：子组件尺寸 = 内容自然尺寸（size_hint 原样用），
    ///   0 表示"内容宽 0"——auto 宽度的子组件必须返回内容尺寸，否则
    ///   布局出 0 宽 → hit-test 点不中、渲染宽度 0。
    /// - **hit-test**：rect 宽高 0 的组件永远点不中（rect.contains 失败）。
    ///
    /// 结论：**同一组件的 size_hint 必须同时满足三种消费方**——
    /// flex 里 0 = grow，ScrollContainer 里 0 = 内容宽 0。
    /// 解决：auto 组件在 ScrollContainer 里应返回内容尺寸（如 TodoList 返回
    /// 行数 × 行高），而不是 0。
    pub fn distribute_flex_sizes(
        direction: Direction,
        sizes: &mut [(f32, f32)],
        available_main: f32,
        gap: f32,
    ) {
        let total_gap = gap * (sizes.len().saturating_sub(1) as f32);
        let remaining = (available_main - total_gap).max(0.0);

        let get_main = |s: &(f32, f32)| {
            if direction == Direction::Horizontal {
                s.0
            } else {
                s.1
            }
        };
        let set_main = |s: &mut (f32, f32), v: f32| {
            if direction == Direction::Horizontal {
                s.0 = v;
            } else {
                s.1 = v;
            }
        };

        let total_fixed: f32 = sizes
            .iter()
            .map(|s| {
                let m = get_main(s);
                if m > 1.0 { m } else { 0.0 }
            })
            .sum();
        let available = (remaining - total_fixed).max(0.0);

        let ratio_total: f32 = sizes
            .iter()
            .filter(|s| {
                let m = get_main(s);
                m > 0.0 && m <= 1.0
            })
            .map(|s| get_main(s))
            .sum();
        let grow_count = sizes.iter().filter(|s| get_main(s) <= 0.0).count();
        let total_grow = ratio_total + grow_count as f32;

        for s in sizes.iter_mut() {
            let m = get_main(s);
            if m > 0.0 && m <= 1.0 {
                set_main(s, available * (m / total_grow.max(1e-6)));
            } else if m <= 0.0 && grow_count > 0 {
                set_main(s, available / total_grow.max(1e-6));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(w: f32, h: f32) -> (f32, f32) {
        (w, h)
    }

    #[test]
    fn test_layout_constructors() {
        // grid()/stack()/absolute() 是文档里公开的写法，必须真的能构造
        match Layout::grid(3, 2) {
            Layout::Grid {
                columns,
                rows,
                gap_x,
                gap_y,
            } => {
                assert_eq!((columns, rows), (3, 2));
                assert_eq!((gap_x, gap_y), (0.0, 0.0));
            }
            _ => panic!("grid() 必须构造 Layout::Grid"),
        }

        // gap() 对 Grid 也必须生效（此前只改 Flex，Grid 静默忽略）
        match Layout::grid(2, 0).gap(8.0) {
            Layout::Grid { gap_x, gap_y, .. } => {
                assert_eq!((gap_x, gap_y), (8.0, 8.0));
            }
            _ => panic!(),
        }

        match Layout::grid(2, 0).gap_xy(4.0, 10.0) {
            Layout::Grid { gap_x, gap_y, .. } => assert_eq!((gap_x, gap_y), (4.0, 10.0)),
            _ => panic!(),
        }

        assert!(matches!(Layout::stack(Align::Center), Layout::Stack { .. }));
        assert!(matches!(
            Layout::absolute(0.0, 0.0, 10.0, 10.0),
            Layout::Absolute { .. }
        ));
    }

    #[test]
    fn test_empty_children() {
        let container = Rect::new(0.0, 0.0, 400.0, 300.0);
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::Start,
            Justify::Start,
            0.0,
            false,
            container,
            &[],
        );
        assert!(result.is_empty());
    }

    #[test]
    fn test_flex_row_basic() {
        let container = Rect::new(0.0, 0.0, 400.0, 100.0);
        let children = [s(100.0, 50.0), s(150.0, 50.0), s(80.0, 50.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::Start,
            Justify::Start,
            10.0,
            false,
            container,
            &children,
        );

        assert_eq!(result.len(), 3);
        assert_eq!(result[0].x, 0.0);
        assert_eq!(result[0].w, 100.0);
        assert_eq!(result[1].x, 110.0); // 100 + 10 gap
        assert_eq!(result[1].w, 150.0);
        assert_eq!(result[2].x, 270.0); // 110 + 150 + 10 gap
        assert_eq!(result[2].w, 80.0);
    }

    #[test]
    fn test_flex_col_basic() {
        let container = Rect::new(0.0, 0.0, 200.0, 400.0);
        let children = [s(200.0, 60.0), s(200.0, 40.0), s(200.0, 80.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Vertical,
            Align::Start,
            Justify::Start,
            8.0,
            false,
            container,
            &children,
        );

        assert_eq!(result.len(), 3);
        assert_eq!(result[0].y, 0.0);
        assert_eq!(result[0].h, 60.0);
        assert_eq!(result[1].y, 68.0); // 60 + 8 gap
        assert_eq!(result[1].h, 40.0);
        assert_eq!(result[2].y, 116.0); // 68 + 40 + 8 gap
        assert_eq!(result[2].h, 80.0);
    }

    #[test]
    fn test_align_center() {
        let container = Rect::new(0.0, 0.0, 400.0, 200.0);
        let children = [s(100.0, 50.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::Center,
            Justify::Start,
            0.0,
            false,
            container,
            &children,
        );

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].y, 75.0); // (200 - 50) / 2
    }

    #[test]
    fn test_justify_center() {
        let container = Rect::new(0.0, 0.0, 400.0, 100.0);
        let children = [s(100.0, 50.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::Start,
            Justify::Center,
            0.0,
            false,
            container,
            &children,
        );

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].x, 150.0); // (400 - 100) / 2
    }

    #[test]
    fn test_justify_space_between() {
        let container = Rect::new(0.0, 0.0, 400.0, 100.0);
        let children = [s(80.0, 50.0), s(80.0, 50.0), s(80.0, 50.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::Start,
            Justify::SpaceBetween,
            0.0,
            false,
            container,
            &children,
        );

        assert_eq!(result.len(), 3);
        assert_eq!(result[0].x, 0.0);
        // (400 - 240) / 2 = 80 gap between
        assert_eq!(result[1].x, 160.0);
        assert_eq!(result[2].x, 320.0);
    }

    #[test]
    fn test_grid_layout() {
        let container = Rect::new(0.0, 0.0, 400.0, 400.0);
        let children = [s(0.0, 0.0); 4];
        let result = LayoutEngine::compute_grid_layout(2, 2, 10.0, 10.0, container, &children);

        assert_eq!(result.len(), 4);
        // 第一行
        assert_eq!(result[0].x, 0.0);
        assert_eq!(result[0].y, 0.0);
        // 第二列
        assert_eq!(result[1].x, 205.0); // (400 - 10) / 2 + 10 = 195 + 10 = 205
        assert_eq!(result[1].y, 0.0);
        // 第二行第一列
        assert_eq!(result[2].x, 0.0);
        assert_eq!(result[2].y, 205.0);
    }

    #[test]
    fn test_stack_layout() {
        let container = Rect::new(0.0, 0.0, 400.0, 300.0);
        let children = [s(200.0, 100.0)];
        let result = LayoutEngine::compute_stack_layout(Align::Center, container, &children);

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].x, 100.0); // (400 - 200) / 2
        assert_eq!(result[0].y, 100.0); // (300 - 100) / 2
    }

    // ===== Wrap 模式交叉轴对齐测试 =====

    #[test]
    fn test_wrap_align_start_preserves_natural_height() {
        // 换行模式下 Align::Start 应保持子项自然高度，不拉伸到 max_cross
        let container = Rect::new(0.0, 0.0, 300.0, 200.0);
        let children = [s(150.0, 30.0), s(150.0, 50.0), s(150.0, 40.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::Start,
            Justify::Start,
            0.0,
            true,
            container,
            &children,
        );

        assert_eq!(result.len(), 3);
        // 第一行：child0 + child1，max_cross = 50
        assert_eq!(result[0].h, 30.0); // 保持自然高度
        assert_eq!(result[1].h, 50.0);
        // 第二行：child2
        assert_eq!(result[2].h, 40.0);
        // 第二行 y 偏移 = 第一行 max_cross = 50
        assert_eq!(result[2].y, 50.0);
    }

    #[test]
    fn test_wrap_align_center_within_line() {
        // 换行模式下 Align::Center 应在行高内居中
        let container = Rect::new(0.0, 0.0, 300.0, 200.0);
        let children = [s(150.0, 30.0), s(150.0, 50.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::Center,
            Justify::Start,
            0.0,
            true,
            container,
            &children,
        );

        assert_eq!(result.len(), 2);
        // 行高 = max(30, 50) = 50
        // child0: y = (50 - 30) / 2 = 10
        assert_eq!(result[0].h, 30.0);
        assert_eq!(result[0].y, 10.0);
        // child1: y = (50 - 50) / 2 = 0
        assert_eq!(result[1].h, 50.0);
        assert_eq!(result[1].y, 0.0);
    }

    #[test]
    fn test_wrap_align_stretch_to_max_cross() {
        // 换行模式下 Align::Stretch 应拉伸到行高
        let container = Rect::new(0.0, 0.0, 300.0, 200.0);
        let children = [s(150.0, 30.0), s(150.0, 50.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::Stretch,
            Justify::Start,
            0.0,
            true,
            container,
            &children,
        );

        assert_eq!(result.len(), 2);
        // 两个子项都应拉伸到 max_cross = 50
        assert_eq!(result[0].h, 50.0);
        assert_eq!(result[1].h, 50.0);
    }

    #[test]
    fn test_wrap_align_end_within_line() {
        // 换行模式下 Align::End 应在行底对齐
        let container = Rect::new(0.0, 0.0, 300.0, 200.0);
        let children = [s(150.0, 30.0), s(150.0, 50.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::End,
            Justify::Start,
            0.0,
            true,
            container,
            &children,
        );

        assert_eq!(result.len(), 2);
        // 行高 = 50
        // child0: y = 50 - 30 = 20
        assert_eq!(result[0].h, 30.0);
        assert_eq!(result[0].y, 20.0);
        // child1: y = 50 - 50 = 0
        assert_eq!(result[1].h, 50.0);
        assert_eq!(result[1].y, 0.0);
    }

    #[test]
    fn test_distribute_flex_sizes_ratio_fix() {
        // 验证 ratio 计算修正：ratio_total.max(1e-6) 而非 max(1.0)
        let mut sizes = [(0.5, 50.0), (0.5, 50.0)]; // 各占 50%
        LayoutEngine::distribute_flex_sizes(Direction::Horizontal, &mut sizes, 400.0, 0.0);

        // 没有固定尺寸，available = 400, ratio_total = 1.0
        // 每个得 400 * 0.5/1.0 = 200
        assert!((sizes[0].0 - 200.0).abs() < 0.01);
        assert!((sizes[1].0 - 200.0).abs() < 0.01);
    }

    // ===== 边界情况测试 =====

    #[test]
    fn test_flex_zero_size_container() {
        // 零尺寸容器不应 panic
        let container = Rect::new(0.0, 0.0, 0.0, 0.0);
        let children = [s(100.0, 50.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::Start,
            Justify::Start,
            0.0,
            false,
            container,
            &children,
        );
        assert_eq!(result.len(), 1);
        // available = max(0, 0 - 100) = 0
        assert_eq!(result[0].x, 0.0);
    }

    #[test]
    fn test_flex_single_child_stretch() {
        let container = Rect::new(0.0, 0.0, 400.0, 200.0);
        let children = [s(100.0, 50.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::Stretch,
            Justify::Start,
            0.0,
            false,
            container,
            &children,
        );
        assert_eq!(result.len(), 1);
        // Stretch 在交叉轴上填满容器
        assert_eq!(result[0].h, 200.0);
    }

    #[test]
    fn test_flex_single_child_align_end() {
        let container = Rect::new(0.0, 0.0, 400.0, 200.0);
        let children = [s(100.0, 50.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::End,
            Justify::Start,
            0.0,
            false,
            container,
            &children,
        );
        assert_eq!(result.len(), 1);
        // End 对齐：交叉轴底部
        assert_eq!(result[0].y, 150.0); // 200 - 50
    }

    #[test]
    fn test_justify_end() {
        let container = Rect::new(0.0, 0.0, 400.0, 100.0);
        let children = [s(100.0, 50.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::Start,
            Justify::End,
            0.0,
            false,
            container,
            &children,
        );
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].x, 300.0); // 400 - 100
    }

    #[test]
    fn test_justify_space_around() {
        let container = Rect::new(0.0, 0.0, 400.0, 100.0);
        let children = [s(80.0, 50.0), s(80.0, 50.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::Start,
            Justify::SpaceAround,
            0.0,
            false,
            container,
            &children,
        );
        assert_eq!(result.len(), 2);
        // available = 400 - 160 = 240
        // offset = 240 / (2*2) = 60
        // gap_between = 80 + 240/2 = 200
        assert!((result[0].x - 60.0).abs() < 0.01);
        assert!((result[1].x - 260.0).abs() < 0.01); // 60 + 80 + 120
    }

    #[test]
    fn test_flex_col_align_stretch() {
        let container = Rect::new(0.0, 0.0, 200.0, 400.0);
        let children = [s(50.0, 60.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Vertical,
            Align::Stretch,
            Justify::Start,
            0.0,
            false,
            container,
            &children,
        );
        assert_eq!(result.len(), 1);
        // 垂直布局时 Stretch 拉伸交叉轴（宽度）
        assert_eq!(result[0].w, 200.0);
    }

    #[test]
    fn test_grid_more_children_than_cells() {
        // 子组件数量超过网格格子数，不应 panic
        let container = Rect::new(0.0, 0.0, 400.0, 400.0);
        let children = [s(0.0, 0.0); 10]; // 2x2 = 4 格，但有 10 个子项
        let result = LayoutEngine::compute_grid_layout(2, 2, 10.0, 10.0, container, &children);
        assert_eq!(result.len(), 10);
        // 所有子项都应有有效位置
        for r in &result {
            assert!(r.x >= 0.0);
            assert!(r.y >= 0.0);
        }
    }

    #[test]
    fn test_grid_zero_columns_clamped() {
        // columns=0 应被 clamp 到 1
        let container = Rect::new(0.0, 0.0, 400.0, 400.0);
        let children = [s(0.0, 0.0); 3];
        let result = LayoutEngine::compute_grid_layout(0, 2, 10.0, 10.0, container, &children);
        assert_eq!(result.len(), 3);
        // 所有子项在一列中
        assert_eq!(result[0].x, 0.0);
        assert_eq!(result[1].x, 0.0);
    }

    #[test]
    fn test_distribute_flex_sizes_mixed() {
        // 混合：固定(>1) + 比例(0~1) + auto(<=0)
        let mut sizes = [(200.0, 50.0), (0.5, 50.0), (0.0, 50.0)];
        LayoutEngine::distribute_flex_sizes(Direction::Horizontal, &mut sizes, 600.0, 0.0);

        // total_fixed = 200, remaining = 600, available = 400
        // ratio_total = 0.5, grow_count = 1, total_grow = 1.5
        // ratio 项: 400 * 0.5/1.5 ≈ 133.33
        // auto 项: 400 / 1.5 ≈ 266.67
        // 合计 = 400，与 available 一致，无溢出
        assert!((sizes[0].0 - 200.0).abs() < 0.01); // 固定不变
        assert!((sizes[1].0 - 133.33).abs() < 0.01); // 0.5 比例 → 133.33
        assert!((sizes[2].0 - 266.67).abs() < 0.01); // auto → 266.67
        // 关键：分配总量不超过 available
        let distributed = sizes[1].0 + sizes[2].0;
        assert!((distributed - 400.0).abs() < 0.01);
    }

    #[test]
    fn test_distribute_flex_sizes_all_auto() {
        let mut sizes = [(0.0, 50.0), (0.0, 50.0), (0.0, 50.0)];
        LayoutEngine::distribute_flex_sizes(Direction::Horizontal, &mut sizes, 300.0, 0.0);

        // 全 auto，平分 300
        for s in &sizes {
            assert!((s.0 - 100.0).abs() < 0.01);
        }
    }

    #[test]
    fn test_distribute_flex_sizes_all_fixed() {
        let mut sizes = [(100.0, 50.0), (200.0, 50.0)];
        LayoutEngine::distribute_flex_sizes(Direction::Horizontal, &mut sizes, 1000.0, 0.0);

        // 全固定，不参与分配
        assert!((sizes[0].0 - 100.0).abs() < 0.01);
        assert!((sizes[1].0 - 200.0).abs() < 0.01);
    }

    #[test]
    fn test_distribute_flex_sizes_with_gap() {
        let mut sizes = [(0.0, 50.0), (0.0, 50.0)];
        // available=300, gap=100 → total_gap=100, remaining=200
        LayoutEngine::distribute_flex_sizes(Direction::Horizontal, &mut sizes, 300.0, 100.0);

        // 每个 auto 得 200/2 = 100
        assert!((sizes[0].0 - 100.0).abs() < 0.01);
        assert!((sizes[1].0 - 100.0).abs() < 0.01);
    }

    #[test]
    fn test_distribute_flex_sizes_vertical_direction() {
        let mut sizes = [(50.0, 0.0), (50.0, 0.0)];
        LayoutEngine::distribute_flex_sizes(Direction::Vertical, &mut sizes, 400.0, 0.0);

        // 垂直方向分配高度
        assert!((sizes[0].1 - 200.0).abs() < 0.01);
        assert!((sizes[1].1 - 200.0).abs() < 0.01);
        // 宽度不变
        assert!((sizes[0].0 - 50.0).abs() < 0.01);
    }

    #[test]
    fn test_stack_align_stretch() {
        let container = Rect::new(0.0, 0.0, 400.0, 300.0);
        let children = [s(100.0, 50.0)];
        let result = LayoutEngine::compute_stack_layout(Align::Stretch, container, &children);
        assert_eq!(result.len(), 1);
        // Stretch 填满容器
        assert_eq!(result[0].w, 400.0);
        assert_eq!(result[0].h, 300.0);
    }

    #[test]
    fn test_stack_align_end() {
        let container = Rect::new(0.0, 0.0, 400.0, 300.0);
        let children = [s(100.0, 50.0)];
        let result = LayoutEngine::compute_stack_layout(Align::End, container, &children);
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].x, 300.0); // 400 - 100
        assert_eq!(result[0].y, 250.0); // 300 - 50
    }

    #[test]
    fn test_stack_empty_children() {
        let container = Rect::new(0.0, 0.0, 400.0, 300.0);
        let result = LayoutEngine::compute_stack_layout(Align::Center, container, &[]);
        assert!(result.is_empty());
    }

    #[test]
    fn test_flex_wrap_single_child_no_wrap() {
        // 单个子项宽度超过容器也不换行（只有一行）
        let container = Rect::new(0.0, 0.0, 100.0, 200.0);
        let children = [s(200.0, 50.0)];
        let result = LayoutEngine::compute_flex_layout_wrap(
            Direction::Horizontal,
            Align::Start,
            Justify::Start,
            0.0,
            true,
            container,
            &children,
        );
        assert_eq!(result.len(), 1);
    }

    #[test]
    fn test_rect_contains_boundary() {
        let r = Rect::new(10.0, 20.0, 100.0, 50.0);
        // 左上角（包含）
        assert!(r.contains(10.0, 20.0));
        // 右下角（不包含——右下边界 exclusive）
        assert!(!r.contains(110.0, 70.0));
        // 右下角内侧（包含）
        assert!(r.contains(109.9, 69.9));
        // 中心
        assert!(r.contains(60.0, 45.0));
        // 外部
        assert!(!r.contains(9.9, 20.0));
        assert!(!r.contains(110.1, 70.0));
        assert!(!r.contains(60.0, 19.9));
        assert!(!r.contains(60.0, 70.1));
    }

    #[test]
    fn test_rect_default() {
        let r = Rect::default();
        assert_eq!(r.x, 0.0);
        assert_eq!(r.y, 0.0);
        assert_eq!(r.w, 0.0);
        assert_eq!(r.h, 0.0);
    }

    #[test]
    fn test_size_default() {
        let s = Size::default();
        assert_eq!(s.width, 0.0);
        assert_eq!(s.height, 0.0);
    }

    #[test]
    fn test_layout_default_is_flex_col() {
        let layout = Layout::default();
        match layout {
            Layout::Flex {
                direction,
                align,
                justify,
                gap,
                wrap,
            } => {
                assert_eq!(direction, Direction::Vertical);
                assert_eq!(align, Align::Start);
                assert_eq!(justify, Justify::Start);
                assert_eq!(gap, 0.0);
                assert!(!wrap);
            }
            _ => panic!("默认布局应为 Flex"),
        }
    }

    #[test]
    fn test_layout_gap_builder() {
        let layout = Layout::flex_row().gap(20.0);
        if let Layout::Flex { gap, .. } = layout {
            assert_eq!(gap, 20.0);
        } else {
            panic!("应为 Flex 布局");
        }
    }

    #[test]
    fn test_layout_align_builder_on_stack() {
        let layout = Layout::Stack {
            align: Align::Start,
        }
        .align(Align::Center);
        if let Layout::Stack { align } = layout {
            assert_eq!(align, Align::Center);
        } else {
            panic!("应为 Stack 布局");
        }
    }
}
