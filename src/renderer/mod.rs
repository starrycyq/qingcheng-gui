use crate::text::{TextRenderer, TextSpan, TextStyle};
use glow::*;
use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::time::Instant;

/// 缓存的图片纹理
struct CachedImageTexture {
    texture: NativeTexture,
    last_used: Instant,
}

/// 帧渲染统计信息
#[derive(Debug, Clone, Default)]
pub struct FrameStats {
    /// 帧耗时（毫秒）
    pub frame_time_ms: f32,
    /// 每秒帧数
    pub fps: f32,
    /// 本帧绘制的顶点数
    pub vertex_count: usize,
    /// 本帧绘制的文本命令数
    pub text_command_count: usize,
}

pub struct Renderer {
    gl: Rc<Context>,
    program: NativeProgram,
    image_program: NativeProgram,
    image_vao: NativeVertexArray,
    image_vbo: NativeBuffer,
    sdf_program: NativeProgram,
    sdf_shadow_program: NativeProgram,
    sdf_border_program: NativeProgram,
    sdf_vao: NativeVertexArray,
    sdf_vbo: NativeBuffer,
    vao: NativeVertexArray,
    vbo: NativeBuffer,
    vertices: Vec<f32>,
    pub text_renderer: TextRenderer,
    text_commands: Vec<TextCommand>,
    resolution: (f32, f32),
    scale_factor: f32,
    image_textures: HashMap<u64, CachedImageTexture>,

    /// 帧统计
    pub stats: FrameStats,
    last_frame_time: Instant,
    frame_times: [f32; 60],
    frame_time_index: usize,
    frame_time_sum: f32,

    /// 裁剪栈
    clip_stack: Vec<(f32, f32, f32, f32)>,

    /// 调试模式
    debug_mode: bool,

    /// 图片纹理缓存清理计时器
    image_cache_cleanup_timer: f32,
}

struct TextCommand {
    text: String,
    x: f32,
    y: f32,
    style: TextStyle,
    /// 创建时的裁剪区域（物理像素），None 表示无裁剪
    clip: Option<(f32, f32, f32, f32)>,
}

const VERTEX_SHADER: &str = r#"
    #version 330 core
    layout(location = 0) in vec2 a_pos;
    layout(location = 1) in vec4 a_color;
    out vec4 v_color;
    uniform vec2 u_resolution;
    void main() {
        vec2 pos = (a_pos / u_resolution) * 2.0 - 1.0;
        gl_Position = vec4(pos.x, -pos.y, 0.0, 1.0);
        v_color = a_color;
    }
"#;

const FRAGMENT_SHADER: &str = r#"
    #version 330 core
    in vec4 v_color;
    out vec4 frag_color;
    void main() {
        frag_color = v_color;
    }
"#;

const IMAGE_VS: &str = r#"
    #version 330 core
    layout(location = 0) in vec2 a_pos;
    layout(location = 1) in vec2 a_uv;
    out vec2 v_uv;
    uniform vec2 u_resolution;
    void main() {
        vec2 pos = (a_pos / u_resolution) * 2.0 - 1.0;
        gl_Position = vec4(pos.x, -pos.y, 0.0, 1.0);
        v_uv = a_uv;
    }
"#;

const IMAGE_FS: &str = r#"
    #version 330 core
    in vec2 v_uv;
    out vec4 frag_color;
    uniform sampler2D u_texture;
    void main() {
        frag_color = texture(u_texture, v_uv);
    }
"#;

// SDF 顶点着色器：传递像素坐标用于片段着色器中的距离场计算
const SDF_VS: &str = r#"
    #version 330 core
    layout(location = 0) in vec2 a_pos;
    layout(location = 1) in vec4 a_color;
    out vec4 v_color;
    out vec2 v_pixel_pos;
    uniform vec2 u_resolution;
    void main() {
        vec2 pos = (a_pos / u_resolution) * 2.0 - 1.0;
        gl_Position = vec4(pos.x, -pos.y, 0.0, 1.0);
        v_color = a_color;
        v_pixel_pos = a_pos;
    }
"#;

// SDF 片段着色器：抗锯齿圆角矩形（使用 fwidth 实现像素级平滑边缘）
const SDF_FS_ROUNDED: &str = r#"
    #version 330 core
    in vec4 v_color;
    in vec2 v_pixel_pos;
    out vec4 frag_color;
    uniform vec2 u_center;
    uniform vec2 u_half;
    uniform float u_radius;
    void main() {
        vec2 d = abs(v_pixel_pos - u_center) - (u_half - u_radius);
        float dist = length(max(d, 0.0)) + min(max(d.x, d.y), 0.0) - u_radius;
        float aa = fwidth(dist);
        float alpha = 1.0 - smoothstep(-aa, aa, dist);
        frag_color = vec4(v_color.rgb, v_color.a * alpha);
    }
"#;

// SDF 片段着色器：高斯模糊阴影（外侧高斯衰减，内侧平滑遮蔽）
const SDF_FS_SHADOW: &str = r#"
    #version 330 core
    in vec4 v_color;
    in vec2 v_pixel_pos;
    out vec4 frag_color;
    uniform vec2 u_center;
    uniform vec2 u_half;
    uniform float u_radius;
    uniform float u_sigma;
    void main() {
        vec2 d = abs(v_pixel_pos - u_center) - (u_half - u_radius);
        float dist = length(max(d, 0.0)) + min(max(d.x, d.y), 0.0) - u_radius;
        // 高斯衰减：外侧（dist>0）显示阴影
        float shadow = exp(-dist * dist / (2.0 * u_sigma * u_sigma));
        // 平滑遮蔽：矩形内侧（dist<0）阴影被前景遮挡
        float mask = smoothstep(-1.0, 1.0, dist);
        float alpha = v_color.a * shadow * mask;
        frag_color = vec4(v_color.rgb, alpha);
    }
"#;

// SDF 片段着色器：抗锯齿圆角描边（环带）
// 利用圆角矩形距离场，外缘 dist=0、内缘 dist=-thickness，
// 环带 alpha = 外侧覆盖 - 内侧覆盖，边缘用 fwidth 平滑。
const SDF_FS_BORDER: &str = r#"
    #version 330 core
    in vec4 v_color;
    in vec2 v_pixel_pos;
    out vec4 frag_color;
    uniform vec2 u_center;
    uniform vec2 u_half;
    uniform float u_radius;
    uniform float u_thickness;
    void main() {
        vec2 d = abs(v_pixel_pos - u_center) - (u_half - u_radius);
        float dist = length(max(d, 0.0)) + min(max(d.x, d.y), 0.0) - u_radius;
        float aa = fwidth(dist);
        // 外缘以内（dist<=0）覆盖度为 1
        float alpha_outer = 1.0 - smoothstep(-aa, aa, dist);
        // 内缘以内（dist<=-thickness）覆盖度为 1
        float alpha_inner = 1.0 - smoothstep(-aa, aa, dist + u_thickness);
        // 环带 = 外侧减内侧
        float alpha = clamp(alpha_outer - alpha_inner, 0.0, 1.0);
        frag_color = vec4(v_color.rgb, v_color.a * alpha);
    }
"#;

impl Renderer {
    #[allow(dead_code)]
    pub fn new(gl: Context) -> Self {
        let font_path = crate::text::find_system_font()
            .unwrap_or_else(|| "C:/Windows/Fonts/arial.ttf".to_string());
        Self::with_font(gl, &font_path)
    }

    /// 使用指定字体路径创建渲染器
    pub fn with_font(gl: Context, font_path: &str) -> Self {
        unsafe {
            // Shape shader
            let program = create_program(&gl, VERTEX_SHADER, FRAGMENT_SHADER);
            let vao = gl.create_vertex_array().unwrap();
            let vbo = gl.create_buffer().unwrap();

            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(ARRAY_BUFFER, Some(vbo));

            gl.vertex_attrib_pointer_f32(0, 2, FLOAT, false, 6 * 4, 0);
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(1, 4, FLOAT, false, 6 * 4, 2 * 4);
            gl.enable_vertex_attrib_array(1);

            gl.bind_vertex_array(None);

            // Image shader
            let image_program = create_program(&gl, IMAGE_VS, IMAGE_FS);
            let image_vao = gl.create_vertex_array().unwrap();
            let image_vbo = gl.create_buffer().unwrap();

            gl.bind_vertex_array(Some(image_vao));
            gl.bind_buffer(ARRAY_BUFFER, Some(image_vbo));
            gl.vertex_attrib_pointer_f32(0, 2, FLOAT, false, 4 * 4, 0);
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(1, 2, FLOAT, false, 4 * 4, 2 * 4);
            gl.enable_vertex_attrib_array(1);
            gl.bind_vertex_array(None);

            // SDF shader（抗锯齿圆角矩形 + 高斯模糊阴影 + 圆角描边）
            let sdf_program = create_program(&gl, SDF_VS, SDF_FS_ROUNDED);
            let sdf_shadow_program = create_program(&gl, SDF_VS, SDF_FS_SHADOW);
            let sdf_border_program = create_program(&gl, SDF_VS, SDF_FS_BORDER);
            let sdf_vao = gl.create_vertex_array().unwrap();
            let sdf_vbo = gl.create_buffer().unwrap();

            gl.bind_vertex_array(Some(sdf_vao));
            gl.bind_buffer(ARRAY_BUFFER, Some(sdf_vbo));
            // 顶点格式：pos(2f) + color(4f) = 6 floats，与 batch 着色器一致
            gl.vertex_attrib_pointer_f32(0, 2, FLOAT, false, 6 * 4, 0);
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(1, 4, FLOAT, false, 6 * 4, 2 * 4);
            gl.enable_vertex_attrib_array(1);
            gl.bind_vertex_array(None);

            // Enable scissor test for clipping
            gl.enable(glow::SCISSOR_TEST);
            // 显式启用 MSAA（驱动通常默认开启，此处保证一致性）
            gl.enable(glow::MULTISAMPLE);

            let gl_rc = Rc::new(gl);
            let text_renderer = TextRenderer::with_font_path(gl_rc.clone(), font_path);

            Self {
                gl: gl_rc,
                program,
                image_program,
                image_vao,
                image_vbo,
                sdf_program,
                sdf_shadow_program,
                sdf_border_program,
                sdf_vao,
                sdf_vbo,
                vao,
                vbo,
                vertices: Vec::with_capacity(4096),
                text_renderer,
                text_commands: Vec::with_capacity(256),
                resolution: (800.0, 600.0),
                scale_factor: 1.0,
                image_textures: HashMap::new(),
                stats: FrameStats::default(),
                last_frame_time: Instant::now(),
                frame_times: [0.0; 60],
                frame_time_index: 0,
                frame_time_sum: 0.0,
                clip_stack: Vec::new(),
                debug_mode: false,
                image_cache_cleanup_timer: 0.0,
            }
        }
    }

    pub fn begin_frame(
        &mut self,
        physical_width: f32,
        physical_height: f32,
        logical_width: f32,
        logical_height: f32,
        clear_color: [f32; 4],
    ) {
        self.resolution = (logical_width, logical_height);
        self.stats.vertex_count = 0;
        self.stats.text_command_count = 0;

        // 帧时间统计
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame_time).as_secs_f32();
        self.last_frame_time = now;

        // 每 5 秒清理一次图片纹理缓存
        self.image_cache_cleanup_timer += dt;
        if self.image_cache_cleanup_timer >= 5.0 {
            self.image_cache_cleanup_timer = 0.0;
            self.cleanup_image_cache();
        }

        self.frame_time_sum -= self.frame_times[self.frame_time_index];
        self.frame_times[self.frame_time_index] = dt;
        self.frame_time_sum += dt;
        self.frame_time_index = (self.frame_time_index + 1) % 60;

        self.stats.frame_time_ms = dt * 1000.0;
        if self.frame_time_sum > 0.0 {
            self.stats.fps = 60.0 / (self.frame_time_sum / 60.0);
        }

        unsafe {
            // 禁用裁剪测试，确保清屏覆盖整个帧缓冲
            self.gl.disable(glow::SCISSOR_TEST);
            self.gl
                .viewport(0, 0, physical_width as i32, physical_height as i32);
            self.gl.clear_color(
                clear_color[0],
                clear_color[1],
                clear_color[2],
                clear_color[3],
            );
            self.gl.clear(COLOR_BUFFER_BIT);
            self.gl.enable(glow::SCISSOR_TEST);
        }

        self.vertices.clear();
        self.text_commands.clear();
        self.clip_stack.clear();
    }

    #[allow(dead_code)]
    pub fn update_text_animation(&mut self, delta_time: f32) {
        self.text_renderer.update_time(delta_time);
    }

    /// 设置 HiDPI 缩放因子，转发给文本渲染器
    pub fn set_scale_factor(&mut self, scale: f32) {
        self.scale_factor = scale;
        self.text_renderer.set_scale_factor(scale);
    }

    pub fn end_frame(&mut self) {
        self.stats.vertex_count = self.vertices.len();
        self.stats.text_command_count = self.text_commands.len();

        // 先 flush 所有 batch 顶点（矩形/线条/边框），保证在文字之下
        self.flush_batch();

        // 再绘制所有文字（位于最顶层）
        unsafe {
            for cmd in &self.text_commands {
                // 每条命令都要重设混合状态：TextRenderer 内部会在结束时 disable(BLEND)，
                // 只在循环外 enable 一次会导致第 2 条起的文字全部丢失混合。
                self.gl.enable(BLEND);
                self.gl.blend_func(SRC_ALPHA, ONE_MINUS_SRC_ALPHA);
                // 应用文字创建时的裁剪区域（修复：延迟渲染的文字不受 push_clip 影响）
                if let Some((cx, cy, cw, ch)) = cmd.clip {
                    self.gl.enable(glow::SCISSOR_TEST);
                    // clip_stack 存的是物理像素、左上角原点，OpenGL scissor 需翻转 Y
                    let phys_h = (self.resolution.1 * self.scale_factor) as i32;
                    let gl_y = phys_h - (cy as i32 + ch as i32);
                    self.gl.scissor(cx as i32, gl_y, cw as i32, ch as i32);
                } else {
                    // 无裁剪文字必须显式恢复全屏 scissor，否则会继承上一条命令的裁剪区
                    // （典型症状：滚动区之后的 Toast/Dialog/输入框文字整段不可见）
                    let physical_w = (self.resolution.0 * self.scale_factor) as i32;
                    let physical_h = (self.resolution.1 * self.scale_factor) as i32;
                    self.gl.enable(glow::SCISSOR_TEST);
                    self.gl.scissor(0, 0, physical_w, physical_h);
                }
                self.text_renderer.render_text(
                    &cmd.text,
                    cmd.x,
                    cmd.y,
                    &cmd.style,
                    self.resolution,
                );
            }

            self.gl.disable(BLEND);

            // 重置裁剪到物理像素全视口
            let physical_w = self.resolution.0 * self.scale_factor;
            let physical_h = self.resolution.1 * self.scale_factor;
            self.gl.scissor(0, 0, physical_w as i32, physical_h as i32);
        }
    }

    #[allow(dead_code)]
    pub fn vertex_count(&self) -> usize {
        self.vertices.len()
    }

    // TEMP_DIAG: 把当前帧缓冲导出为 PNG（用于无显示环境下的渲染验证）
    pub fn dump_framebuffer_png(&self, path: &str) {
        use glow::HasContext;
        let w = (self.resolution.0 * self.scale_factor) as i32;
        let h = (self.resolution.1 * self.scale_factor) as i32;
        let mut buf = vec![0u8; (w * h * 4) as usize];
        unsafe {
            self.gl.read_pixels(
                0,
                0,
                w,
                h,
                glow::RGBA,
                glow::UNSIGNED_BYTE,
                glow::PixelPackData::Slice(Some(&mut buf[..])),
            );
        }
        // OpenGL 原点在左下角，PNG 需要自上而下
        let mut flipped = vec![0u8; buf.len()];
        let row = (w * 4) as usize;
        for y in 0..h as usize {
            let src = (h as usize - 1 - y) * row;
            flipped[y * row..y * row + row].copy_from_slice(&buf[src..src + row]);
        }
        let img = image::RgbaImage::from_raw(w as u32, h as u32, flipped)
            .expect("framebuffer size mismatch");
        if let Err(e) = img.save(path) {
            log::error!("dump framebuffer failed: {e}");
        }
    }

    // ==================== 裁剪系统 ====================

    /// 推送一个裁剪矩形（scissor test）
    /// 后续的绘制操作将被限制在此矩形内
    /// 注意：x, y, w, h 使用逻辑像素，Y 轴从顶部向下
    pub fn push_clip(&mut self, x: f32, y: f32, w: f32, h: f32) {
        // 先把已排队的几何提交掉：批量顶点在 end_frame 才统一绘制，
        // 那时 clip_stack 已清空，纯色矩形会完全不受裁剪。在 clip 边界处
        // flush，保证边界前的图元用旧 scissor、边界内的图元用新 scissor。
        self.flush_batch();
        let physical_x = (x * self.scale_factor) as i32;
        let physical_y = (y * self.scale_factor) as i32;
        let physical_w = (w * self.scale_factor) as i32;
        let physical_h = (h * self.scale_factor) as i32;

        // 如果已有裁剪栈，取交集（均在顶部原点坐标系中计算）
        let (cx, cy, cw, ch) = if let Some(&(px, py, pw, ph)) = self.clip_stack.last() {
            let px = px as i32;
            let py = py as i32;
            let pw = pw as i32;
            let ph = ph as i32;
            let nx = physical_x.max(px);
            let ny = physical_y.max(py);
            let nw = ((physical_x + physical_w).min(px + pw) - nx).max(0);
            let nh = ((physical_y + physical_h).min(py + ph) - ny).max(0);
            (nx as f32, ny as f32, nw as f32, nh as f32)
        } else {
            (
                physical_x as f32,
                physical_y as f32,
                physical_w as f32,
                physical_h as f32,
            )
        };

        self.clip_stack.push((cx, cy, cw, ch));
        unsafe {
            // OpenGL glScissor 的 Y 轴从底部向上，需要翻转
            let phys_h = (self.resolution.1 * self.scale_factor) as i32;
            let gl_y = phys_h - (cy as i32 + ch as i32);
            self.gl.scissor(cx as i32, gl_y, cw as i32, ch as i32);
        }
    }

    /// 弹出上一个裁剪矩形，恢复到父级裁剪区域
    pub fn pop_clip(&mut self) {
        // 提交裁剪区内的几何，再恢复父级 scissor
        self.flush_batch();
        self.clip_stack.pop();
        if let Some(&(x, y, w, h)) = self.clip_stack.last() {
            unsafe {
                let phys_h = (self.resolution.1 * self.scale_factor) as i32;
                let gl_y = phys_h - (y as i32 + h as i32);
                self.gl.scissor(x as i32, gl_y, w as i32, h as i32);
            }
        } else {
            // 恢复全屏（使用物理像素坐标）
            let physical_w = self.resolution.0 * self.scale_factor;
            let physical_h = self.resolution.1 * self.scale_factor;
            unsafe {
                self.gl.scissor(0, 0, physical_w as i32, physical_h as i32);
            }
        }
    }

    /// 刷新当前 batch 顶点缓冲，立即提交 GPU 绘制。
    /// 在切换到 SDF/图片等独立绘制前调用，保证 z-order 正确。
    fn flush_batch(&mut self) {
        if self.vertices.is_empty() {
            return;
        }
        unsafe {
            self.gl.enable(BLEND);
            self.gl.blend_func(SRC_ALPHA, ONE_MINUS_SRC_ALPHA);
            self.gl.use_program(Some(self.program));
            self.gl.uniform_2_f32(
                self.gl
                    .get_uniform_location(self.program, "u_resolution")
                    .as_ref(),
                self.resolution.0,
                self.resolution.1,
            );
            self.gl.bind_vertex_array(Some(self.vao));
            self.gl.bind_buffer(ARRAY_BUFFER, Some(self.vbo));
            self.gl.buffer_data_u8_slice(
                ARRAY_BUFFER,
                bytemuck::cast_slice(&self.vertices),
                DYNAMIC_DRAW,
            );
            self.gl
                .draw_arrays(TRIANGLES, 0, (self.vertices.len() / 6) as i32);
            self.gl.bind_vertex_array(None);
            self.vertices.clear();
        }
    }

    /// 用 SDF 着色器绘制一个抗锯齿圆角矩形（6 顶点 quad）
    fn draw_sdf_rounded(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, color: [f32; 4]) {
        let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let cx = x + w * 0.5;
        let cy = y + h * 0.5;
        let half_w = w * 0.5;
        let half_h = h * 0.5;

        let x2 = x + w;
        let y2 = y + h;
        let c = color;
        // 6 顶点：pos(2) + color(4)
        let quad: [f32; 36] = [
            x, y, c[0], c[1], c[2], c[3], x2, y, c[0], c[1], c[2], c[3], x2, y2, c[0], c[1], c[2],
            c[3], x, y, c[0], c[1], c[2], c[3], x2, y2, c[0], c[1], c[2], c[3], x, y2, c[0], c[1],
            c[2], c[3],
        ];

        unsafe {
            self.gl.enable(BLEND);
            self.gl.blend_func(SRC_ALPHA, ONE_MINUS_SRC_ALPHA);
            self.gl.use_program(Some(self.sdf_program));
            self.gl.uniform_2_f32(
                self.gl
                    .get_uniform_location(self.sdf_program, "u_resolution")
                    .as_ref(),
                self.resolution.0,
                self.resolution.1,
            );
            self.gl.uniform_2_f32(
                self.gl
                    .get_uniform_location(self.sdf_program, "u_center")
                    .as_ref(),
                cx,
                cy,
            );
            self.gl.uniform_2_f32(
                self.gl
                    .get_uniform_location(self.sdf_program, "u_half")
                    .as_ref(),
                half_w,
                half_h,
            );
            self.gl.uniform_1_f32(
                self.gl
                    .get_uniform_location(self.sdf_program, "u_radius")
                    .as_ref(),
                r,
            );
            self.gl.bind_vertex_array(Some(self.sdf_vao));
            self.gl.bind_buffer(ARRAY_BUFFER, Some(self.sdf_vbo));
            self.gl
                .buffer_data_u8_slice(ARRAY_BUFFER, bytemuck::cast_slice(&quad), DYNAMIC_DRAW);
            self.gl.draw_arrays(TRIANGLES, 0, 6);
            self.gl.bind_vertex_array(None);
        }
    }

    /// 用 SDF 着色器绘制高斯模糊阴影（6 顶点 quad，含模糊扩散范围）
    fn draw_sdf_shadow(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        color: [f32; 4],
        blur: f32,
        offset_y: f32,
    ) {
        let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let sigma = blur.max(1.0);
        // 阴影主体位置（含偏移），SDF 中心与半尺寸基于主体
        let sx = x;
        let sy = y + offset_y;
        let cx = sx + w * 0.5;
        let cy = sy + h * 0.5;
        let half_w = w * 0.5;
        let half_h = h * 0.5;

        // 扩展 quad 覆盖 3σ 模糊扩散范围，避免阴影被裁切
        let pad = sigma * 3.0;
        let qx = sx - pad;
        let qy = sy - pad;
        let qw = w + pad * 2.0;
        let qh = h + pad * 2.0;
        let q2x = qx + qw;
        let q2y = qy + qh;
        let c = color;
        let quad: [f32; 36] = [
            qx, qy, c[0], c[1], c[2], c[3], q2x, qy, c[0], c[1], c[2], c[3], q2x, q2y, c[0], c[1],
            c[2], c[3], qx, qy, c[0], c[1], c[2], c[3], q2x, q2y, c[0], c[1], c[2], c[3], qx, q2y,
            c[0], c[1], c[2], c[3],
        ];

        unsafe {
            self.gl.enable(BLEND);
            self.gl.blend_func(SRC_ALPHA, ONE_MINUS_SRC_ALPHA);
            self.gl.use_program(Some(self.sdf_shadow_program));
            self.gl.uniform_2_f32(
                self.gl
                    .get_uniform_location(self.sdf_shadow_program, "u_resolution")
                    .as_ref(),
                self.resolution.0,
                self.resolution.1,
            );
            self.gl.uniform_2_f32(
                self.gl
                    .get_uniform_location(self.sdf_shadow_program, "u_center")
                    .as_ref(),
                cx,
                cy,
            );
            self.gl.uniform_2_f32(
                self.gl
                    .get_uniform_location(self.sdf_shadow_program, "u_half")
                    .as_ref(),
                half_w,
                half_h,
            );
            self.gl.uniform_1_f32(
                self.gl
                    .get_uniform_location(self.sdf_shadow_program, "u_radius")
                    .as_ref(),
                r,
            );
            self.gl.uniform_1_f32(
                self.gl
                    .get_uniform_location(self.sdf_shadow_program, "u_sigma")
                    .as_ref(),
                sigma,
            );
            self.gl.bind_vertex_array(Some(self.sdf_vao));
            self.gl.bind_buffer(ARRAY_BUFFER, Some(self.sdf_vbo));
            self.gl
                .buffer_data_u8_slice(ARRAY_BUFFER, bytemuck::cast_slice(&quad), DYNAMIC_DRAW);
            self.gl.draw_arrays(TRIANGLES, 0, 6);
            self.gl.bind_vertex_array(None);
        }
    }

    /// 用 SDF 着色器绘制抗锯齿圆角描边（环带，6 顶点 quad）
    fn draw_sdf_border(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        thickness: f32,
        color: [f32; 4],
    ) {
        let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
        let t = thickness.max(0.0);
        // 当描边比矩形还厚时，退化为填充圆角矩形，避免内缘越过外缘产生伪影
        if t >= w.min(h) {
            self.draw_sdf_rounded(x, y, w, h, r, color);
            return;
        }
        let cx = x + w * 0.5;
        let cy = y + h * 0.5;
        let half_w = w * 0.5;
        let half_h = h * 0.5;

        // 扩展 quad 覆盖描边内缘 + 抗锯齿过渡区，避免边缘被裁切
        let pad = t + 2.0;
        let qx = x - pad;
        let qy = y - pad;
        let qw = w + pad * 2.0;
        let qh = h + pad * 2.0;
        let q2x = qx + qw;
        let q2y = qy + qh;
        let c = color;
        let quad: [f32; 36] = [
            qx, qy, c[0], c[1], c[2], c[3], q2x, qy, c[0], c[1], c[2], c[3], q2x, q2y, c[0], c[1],
            c[2], c[3], qx, qy, c[0], c[1], c[2], c[3], q2x, q2y, c[0], c[1], c[2], c[3], qx, q2y,
            c[0], c[1], c[2], c[3],
        ];

        unsafe {
            self.gl.enable(BLEND);
            self.gl.blend_func(SRC_ALPHA, ONE_MINUS_SRC_ALPHA);
            self.gl.use_program(Some(self.sdf_border_program));
            self.gl.uniform_2_f32(
                self.gl
                    .get_uniform_location(self.sdf_border_program, "u_resolution")
                    .as_ref(),
                self.resolution.0,
                self.resolution.1,
            );
            self.gl.uniform_2_f32(
                self.gl
                    .get_uniform_location(self.sdf_border_program, "u_center")
                    .as_ref(),
                cx,
                cy,
            );
            self.gl.uniform_2_f32(
                self.gl
                    .get_uniform_location(self.sdf_border_program, "u_half")
                    .as_ref(),
                half_w,
                half_h,
            );
            self.gl.uniform_1_f32(
                self.gl
                    .get_uniform_location(self.sdf_border_program, "u_radius")
                    .as_ref(),
                r,
            );
            self.gl.uniform_1_f32(
                self.gl
                    .get_uniform_location(self.sdf_border_program, "u_thickness")
                    .as_ref(),
                t,
            );
            self.gl.bind_vertex_array(Some(self.sdf_vao));
            self.gl.bind_buffer(ARRAY_BUFFER, Some(self.sdf_vbo));
            self.gl
                .buffer_data_u8_slice(ARRAY_BUFFER, bytemuck::cast_slice(&quad), DYNAMIC_DRAW);
            self.gl.draw_arrays(TRIANGLES, 0, 6);
            self.gl.bind_vertex_array(None);
        }
    }

    pub fn draw_rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: [f32; 4]) {
        let x2 = x + w;
        let y2 = y + h;
        // Two triangles
        self.add_tri(x, y, x2, y, x2, y2, color);
        self.add_tri(x, y, x2, y2, x, y2, color);
    }

    pub fn draw_rounded_rect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, color: [f32; 4]) {
        // SDF 方案：先 flush 当前 batch 保证 z-order，再用距离场绘制像素级抗锯齿圆角
        self.flush_batch();
        self.draw_sdf_rounded(x, y, w, h, r, color);
    }

    pub fn draw_rounded_rect_border(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        thickness: f32,
        color: [f32; 4],
    ) {
        // SDF 方案：先 flush 当前 batch 保证 z-order，再用距离场绘制像素级抗锯齿圆角描边。
        // 相比旧版 16 段三角形拼接，环带 SDF 在任意缩放下均无锯齿，且顶点数从 ~136 降至 6。
        self.flush_batch();
        self.draw_sdf_border(x, y, w, h, r, thickness, color);
    }

    pub fn draw_circle(&mut self, cx: f32, cy: f32, r: f32, color: [f32; 4]) {
        // 圆 = 半径 r 的圆角矩形：以 (cx, cy) 为中心，2r×2r，圆角半径 r。
        // 复用 SDF 抗锯齿路径，替代旧版 16 段三角形扇形。
        let d = r * 2.0;
        self.draw_rounded_rect(cx - r, cy - r, d, d, r, color);
    }

    pub fn draw_line(
        &mut self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        thickness: f32,
        color: [f32; 4],
    ) {
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len = (dx * dx + dy * dy).sqrt();
        if len < 0.001 {
            return;
        }

        let nx = -dy / len * thickness * 0.5;
        let ny = dx / len * thickness * 0.5;

        self.add_tri(x1 + nx, y1 + ny, x2 + nx, y2 + ny, x2 - nx, y2 - ny, color);
        self.add_tri(x1 + nx, y1 + ny, x2 - nx, y2 - ny, x1 - nx, y1 - ny, color);
    }

    pub fn draw_shadow(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        radius: f32,
        color: [f32; 4],
        blur: f32,
        offset_y: f32,
    ) {
        // SDF 高斯模糊阴影：先 flush batch 保证 z-order，再用距离场计算高斯衰减
        self.flush_batch();
        self.draw_sdf_shadow(x, y, w, h, radius, color, blur, offset_y);
    }

    /// 绘制图片（带纹理缓存）
    ///
    /// * `dx, dy, dw, dh` - 目标绘制区域（逻辑像素）
    /// * `img_w, img_h` - 原始图片尺寸
    /// * `pixels` - RGBA 像素数据
    /// * `existing_texture` - 可选缓存纹理（首次为 None）
    pub fn draw_image(
        &mut self,
        dx: f32,
        dy: f32,
        dw: f32,
        dh: f32,
        img_w: u32,
        img_h: u32,
        pixels: &[u8],
        existing_texture: Option<NativeTexture>,
    ) {
        // 先 flush batch，保证之前的矩形/线条绘制在图片之下
        self.flush_batch();
        unsafe {
            self.gl.enable(BLEND);
            self.gl.blend_func(SRC_ALPHA, ONE_MINUS_SRC_ALPHA);

            let texture = if let Some(tex) = existing_texture {
                tex
            } else {
                // 全量哈希像素数据，避免纯色图等首尾相同但内容不同的图片碰撞
                let mut hasher = DefaultHasher::new();
                (img_w, img_h).hash(&mut hasher);
                pixels.hash(&mut hasher);
                let hash = hasher.finish();

                if let Some(cached) = self.image_textures.get_mut(&hash) {
                    cached.last_used = Instant::now();
                    cached.texture
                } else {
                    let tex = self.gl.create_texture().unwrap();
                    self.gl.bind_texture(TEXTURE_2D, Some(tex));
                    self.gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
                    self.gl.tex_image_2d(
                        TEXTURE_2D,
                        0,
                        glow::RGBA as i32,
                        img_w as i32,
                        img_h as i32,
                        0,
                        RGBA,
                        UNSIGNED_BYTE,
                        glow::PixelUnpackData::Slice(Some(pixels)),
                    );
                    self.gl
                        .tex_parameter_i32(TEXTURE_2D, TEXTURE_MIN_FILTER, LINEAR as i32);
                    self.gl
                        .tex_parameter_i32(TEXTURE_2D, TEXTURE_MAG_FILTER, LINEAR as i32);
                    self.gl
                        .tex_parameter_i32(TEXTURE_2D, TEXTURE_WRAP_S, CLAMP_TO_EDGE as i32);
                    self.gl
                        .tex_parameter_i32(TEXTURE_2D, TEXTURE_WRAP_T, CLAMP_TO_EDGE as i32);
                    self.gl.bind_texture(TEXTURE_2D, None);
                    self.image_textures.insert(
                        hash,
                        CachedImageTexture {
                            texture: tex,
                            last_used: Instant::now(),
                        },
                    );
                    tex
                }
            };

            self.gl.use_program(Some(self.image_program));
            self.gl.uniform_2_f32(
                self.gl
                    .get_uniform_location(self.image_program, "u_resolution")
                    .as_ref(),
                self.resolution.0,
                self.resolution.1,
            );
            self.gl.active_texture(TEXTURE0);
            self.gl.bind_texture(TEXTURE_2D, Some(texture));
            self.gl.uniform_1_i32(
                self.gl
                    .get_uniform_location(self.image_program, "u_texture")
                    .as_ref(),
                0,
            );

            // 绘制带纹理坐标的四边形
            let x2 = dx + dw;
            let y2 = dy + dh;
            let quad_vertices: [f32; 24] = [
                dx, dy, 0.0, 1.0, // 左上 (翻转 Y，因为 OpenGL 原点在左下)
                x2, dy, 1.0, 1.0, // 右上
                x2, y2, 1.0, 0.0, // 右下
                dx, dy, 0.0, 1.0, // 左上
                x2, y2, 1.0, 0.0, // 右下
                dx, y2, 0.0, 0.0, // 左下
            ];

            self.gl.bind_vertex_array(Some(self.image_vao));
            self.gl.bind_buffer(ARRAY_BUFFER, Some(self.image_vbo));
            self.gl.buffer_data_u8_slice(
                ARRAY_BUFFER,
                bytemuck::cast_slice(&quad_vertices),
                DYNAMIC_DRAW,
            );
            self.gl.draw_arrays(TRIANGLES, 0, 6);
            self.gl.bind_vertex_array(None);

            self.gl.disable(BLEND);
        }
    }

    pub fn draw_text(&mut self, text: &str, x: f32, y: f32, style: &TextStyle) {
        self.text_commands.push(TextCommand {
            text: text.to_string(),
            x,
            y,
            style: style.clone(),
            clip: self.clip_stack.last().copied(),
        });
    }

    #[allow(dead_code)]
    pub fn draw_rich_text(&mut self, spans: &[TextSpan], x: f32, y: f32) {
        let mut current_x = x;
        for span in spans {
            let (w, _h) = self.text_renderer.measure_text(
                &span.text,
                span.style.size,
                "default",
                span.style.font_style,
                span.style.letter_spacing,
            );
            self.text_commands.push(TextCommand {
                text: span.text.clone(),
                x: current_x,
                y,
                style: span.style.clone(),
                clip: self.clip_stack.last().copied(),
            });
            current_x += w;
        }
    }

    fn add_tri(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x3: f32, y3: f32, color: [f32; 4]) {
        self.vertices.extend_from_slice(&[
            x1, y1, color[0], color[1], color[2], color[3], x2, y2, color[0], color[1], color[2],
            color[3], x3, y3, color[0], color[1], color[2], color[3],
        ]);
    }

    pub fn add_tri_custom(
        &mut self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        x3: f32,
        y3: f32,
        color: [f32; 4],
    ) {
        self.add_tri(x1, y1, x2, y2, x3, y3, color);
    }

    #[allow(dead_code)]
    pub fn gl(&self) -> &Context {
        &self.gl
    }

    pub fn resolution(&self) -> (f32, f32) {
        self.resolution
    }

    #[allow(dead_code)]
    pub fn scale_factor(&self) -> f32 {
        self.scale_factor
    }

    pub fn text_renderer(&mut self) -> &mut TextRenderer {
        &mut self.text_renderer
    }

    /// 获取帧渲染统计信息
    pub fn stats(&self) -> &FrameStats {
        &self.stats
    }

    // ==================== 图片缓存清理 ====================

    /// 清理图片纹理缓存，移除超过 30 秒未使用的纹理
    fn cleanup_image_cache(&mut self) {
        const MAX_AGE_SECS: f32 = 30.0;
        let now = Instant::now();

        let mut to_remove = Vec::new();
        for (hash, tex) in &self.image_textures {
            let age = now.duration_since(tex.last_used).as_secs_f32();
            if age > MAX_AGE_SECS {
                to_remove.push(*hash);
            }
        }

        for hash in to_remove {
            if let Some(cached) = self.image_textures.remove(&hash) {
                unsafe {
                    self.gl.delete_texture(cached.texture);
                }
            }
        }
    }

    // ==================== 调试功能 ====================

    /// 切换调试模式
    pub fn toggle_debug_mode(&mut self) {
        self.debug_mode = !self.debug_mode;
    }

    /// 检查是否处于调试模式
    pub fn is_debug_mode(&self) -> bool {
        self.debug_mode
    }

    /// 绘制组件边界框（用于调试）
    /// color: 边框颜色 [r, g, b, a]
    /// label: 组件 ID 标签（可选）
    pub fn draw_debug_rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        color: [f32; 4],
        label: Option<&str>,
        depth: u32, // 嵌套层级，用于颜色区分
    ) {
        if !self.debug_mode {
            return;
        }

        let border_width = 1.0;

        // 根据深度调整透明度
        let alpha = (0.8 - depth as f32 * 0.15).max(0.2);
        let debug_color = [color[0], color[1], color[2], alpha];

        // 绘制边框（四条线）
        // 上边
        self.add_tri(x, y, x + w, y, x, y + border_width, debug_color);
        self.add_tri(
            x + w,
            y,
            x + w,
            y + border_width,
            x,
            y + border_width,
            debug_color,
        );

        // 下边
        self.add_tri(
            x,
            y + h - border_width,
            x + w,
            y + h - border_width,
            x,
            y + h,
            debug_color,
        );
        self.add_tri(
            x + w,
            y + h - border_width,
            x + w,
            y + h,
            x,
            y + h,
            debug_color,
        );

        // 左边
        self.add_tri(x, y, x + border_width, y, x, y + h, debug_color);
        self.add_tri(
            x + border_width,
            y,
            x + border_width,
            y + h,
            x,
            y + h,
            debug_color,
        );

        // 右边
        self.add_tri(
            x + w - border_width,
            y,
            x + w,
            y,
            x + w - border_width,
            y + h,
            debug_color,
        );
        self.add_tri(
            x + w,
            y,
            x + w,
            y + h,
            x + w - border_width,
            y + h,
            debug_color,
        );

        // 如果有标签，绘制文字
        if let Some(label_text) = label {
            let label_style = TextStyle {
                size: 11.0,
                color: debug_color,
                font_style: crate::text::FontStyle::Regular,
                ..Default::default()
            };
            self.draw_text(label_text, x + 4.0, y + 3.0, &label_style);

            // 尺寸信息
            let size_text = format!("{w:.0}x{h:.0}");
            let size_style = TextStyle {
                size: 9.0,
                color: [0.5, 0.5, 0.5, alpha],
                font_style: crate::text::FontStyle::Regular,
                ..Default::default()
            };
            self.draw_text(&size_text, x + 4.0, y + h - 12.0, &size_style);
        }
    }

    /// 绘制布局网格线（用于调试）
    #[allow(dead_code)]
    pub fn draw_debug_grid(&mut self, grid_size: f32) {
        if !self.debug_mode {
            return;
        }

        let (w, h) = self.resolution;
        let grid_color = crate::framework::qingcheng::neutral::C700
            .with_alpha(0.15)
            .to_array();

        // 垂直线
        let mut x = grid_size;
        while x < w {
            self.draw_line(x, 0.0, x, h, 1.0, grid_color);
            x += grid_size;
        }

        // 水平线
        let mut y = grid_size;
        while y < h {
            self.draw_line(0.0, y, w, y, 1.0, grid_color);
            y += grid_size;
        }
    }
}

use crate::gl_utils::create_program;
