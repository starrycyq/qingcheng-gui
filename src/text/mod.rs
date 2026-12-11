use glow::*;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::time::Instant;

// ==================== 字体管理 ====================

pub struct FontFamily {
    regular: fontdue::Font,
    bold: Option<fontdue::Font>,
    italic: Option<fontdue::Font>,
    bold_italic: Option<fontdue::Font>,
}

impl FontFamily {
    #[allow(dead_code)]
    pub fn from_files(
        regular: &str,
        bold: Option<&str>,
        italic: Option<&str>,
        bold_italic: Option<&str>,
    ) -> Result<Self, String> {
        let regular_data =
            std::fs::read(regular).map_err(|e| format!("Cannot load regular font: {e}"))?;
        let regular = fontdue::Font::from_bytes(regular_data, fontdue::FontSettings::default())
            .map_err(|e| format!("Failed to parse regular font: {e}"))?;

        let bold = bold
            .map(|path| {
                let data =
                    std::fs::read(path).map_err(|e| format!("Cannot load bold font: {e}"))?;
                fontdue::Font::from_bytes(data, fontdue::FontSettings::default())
                    .map_err(|e| format!("Failed to parse bold font: {e}"))
            })
            .transpose()?;

        let italic = italic
            .map(|path| {
                let data =
                    std::fs::read(path).map_err(|e| format!("Cannot load italic font: {e}"))?;
                fontdue::Font::from_bytes(data, fontdue::FontSettings::default())
                    .map_err(|e| format!("Failed to parse italic font: {e}"))
            })
            .transpose()?;

        let bold_italic = bold_italic
            .map(|path| {
                let data = std::fs::read(path)
                    .map_err(|e| format!("Cannot load bold_italic font: {e}"))?;
                fontdue::Font::from_bytes(data, fontdue::FontSettings::default())
                    .map_err(|e| format!("Failed to parse bold_italic font: {e}"))
            })
            .transpose()?;

        Ok(Self {
            regular,
            bold,
            italic,
            bold_italic,
        })
    }

    pub fn from_single_file(path: &str) -> Result<Self, String> {
        let data = std::fs::read(path).map_err(|e| format!("Cannot load font '{path}': {e}"))?;
        let font = fontdue::Font::from_bytes(data, fontdue::FontSettings::default())
            .map_err(|e| format!("Failed to parse font '{path}': {e}"))?;
        Ok(Self {
            regular: font,
            bold: None,
            italic: None,
            bold_italic: None,
        })
    }

    #[allow(dead_code)]
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let font = fontdue::Font::from_bytes(bytes.to_vec(), fontdue::FontSettings::default())
            .map_err(|e| format!("Failed to parse embedded font: {e}"))?;
        Ok(Self {
            regular: font,
            bold: None,
            italic: None,
            bold_italic: None,
        })
    }

    fn get_font(&self, style: FontStyle) -> &fontdue::Font {
        match style {
            FontStyle::Regular => &self.regular,
            FontStyle::Bold => self.bold.as_ref().unwrap_or(&self.regular),
            FontStyle::Italic => self.italic.as_ref().unwrap_or(&self.regular),
            FontStyle::BoldItalic => self
                .bold_italic
                .as_ref()
                .or(self.bold.as_ref())
                .or(self.italic.as_ref())
                .unwrap_or(&self.regular),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontStyle {
    Regular,
    Bold,
    #[allow(dead_code)]
    Italic, // 预留：斜体支持
    #[allow(dead_code)]
    BoldItalic, // 预留：粗斜体支持
}

// ==================== 文本样式 ====================

#[derive(Clone, Debug)]
pub struct TextStyle {
    pub size: f32,
    pub color: [f32; 4],
    pub font_style: FontStyle,
    pub shadow: Option<Shadow>,
    pub outline: Option<Outline>,
    pub letter_spacing: f32,        // 字间距（像素）
    pub line_height: f32,           // 行高倍数（1.0 = 默认）
    pub underline: bool,            // 是否下划线
    pub underline_color: [f32; 4],  // 下划线颜色
    pub glow: Option<Glow>,         // 发光效果
    pub gradient: Option<Gradient>, // 渐变效果
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            size: 16.0,
            color: [1.0, 1.0, 1.0, 1.0],
            font_style: FontStyle::Regular,
            shadow: None,
            outline: None,
            letter_spacing: 0.0,
            line_height: 1.2,
            underline: false,
            underline_color: [1.0, 1.0, 1.0, 1.0],
            glow: None,
            gradient: None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Shadow {
    pub color: [f32; 4],
    pub offset_x: f32,
    pub offset_y: f32,
    #[allow(dead_code)]
    pub blur: f32, // 预留：阴影模糊半径
}

#[derive(Clone, Debug)]
pub struct Outline {
    pub color: [f32; 4],
    pub width: f32,
}

#[derive(Clone, Debug)]
pub struct Glow {
    pub color: [f32; 4],
    pub radius: f32,          // 发光半径
    pub intensity: f32,       // 发光强度
    pub animation_speed: f32, // 动画速度（0为静态）
}

#[derive(Clone, Debug)]
pub struct Gradient {
    pub colors: Vec<[f32; 4]>,        // 渐变颜色列表
    pub direction: GradientDirection, // 渐变方向
}

#[derive(Clone, Copy, Debug)]
pub enum GradientDirection {
    #[allow(dead_code)]
    Horizontal, // 预留：水平渐变
    #[allow(dead_code)]
    Vertical, // 预留：垂直渐变
    #[allow(dead_code)]
    Diagonal, // 预留：对角线渐变
}

// 预留：彩虹渐变辅助函数
#[allow(dead_code)]
pub fn rainbow_gradient() -> Gradient {
    Gradient {
        colors: vec![
            [1.0, 0.0, 0.0, 1.0], // 红
            [1.0, 0.5, 0.0, 1.0], // 橙
            [1.0, 1.0, 0.0, 1.0], // 黄
            [0.0, 1.0, 0.0, 1.0], // 绿
            [0.0, 0.5, 1.0, 1.0], // 青
            [0.0, 0.0, 1.0, 1.0], // 蓝
            [0.5, 0.0, 1.0, 1.0], // 紫
        ],
        direction: GradientDirection::Horizontal,
    }
}

// ==================== 富文本片段 (预留) ====================

#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct TextSpan {
    pub text: String,
    pub style: TextStyle,
}

#[allow(dead_code)]
impl TextSpan {
    pub fn new(text: &str, style: TextStyle) -> Self {
        Self {
            text: text.to_string(),
            style,
        }
    }

    pub fn with_color(mut self, color: [f32; 4]) -> Self {
        self.style.color = color;
        self
    }

    pub fn with_size(mut self, size: f32) -> Self {
        self.style.size = size;
        self
    }

    pub fn with_style(mut self, font_style: FontStyle) -> Self {
        self.style.font_style = font_style;
        self
    }

    pub fn with_shadow(mut self, shadow: Shadow) -> Self {
        self.style.shadow = Some(shadow);
        self
    }

    pub fn with_outline(mut self, outline: Outline) -> Self {
        self.style.outline = Some(outline);
        self
    }
}

// ==================== 文本渲染器 ====================

/// 缓存的 Uniform Location，避免每帧重复字符串查询
struct ShaderUniforms {
    resolution: Option<glow::UniformLocation>,
    texture: Option<glow::UniformLocation>,
    color: Option<glow::UniformLocation>,
    use_gradient: Option<glow::UniformLocation>,
    gradient_colors: [Option<glow::UniformLocation>; 8],
    gradient_count: Option<glow::UniformLocation>,
    gradient_direction: Option<glow::UniformLocation>,
}

impl ShaderUniforms {
    fn new(gl: &glow::Context, program: glow::NativeProgram) -> Self {
        unsafe {
            let get = |name: &str| gl.get_uniform_location(program, name);

            let mut gradient_colors: [Option<glow::UniformLocation>; 8] = Default::default();
            for i in 0..8 {
                gradient_colors[i] = get(&format!("u_gradient_colors[{i}]"));
            }

            Self {
                resolution: get("u_resolution"),
                texture: get("u_texture"),
                color: get("u_color"),
                use_gradient: get("u_use_gradient"),
                gradient_colors,
                gradient_count: get("u_gradient_count"),
                gradient_direction: get("u_gradient_direction"),
            }
        }
    }
}

pub struct TextRenderer {
    gl: Rc<Context>,
    fonts: HashMap<String, FontFamily>,
    default_font: String,
    cache: HashMap<TextCacheKey, TextTexture>,
    shader: NativeProgram,
    uniforms: ShaderUniforms,
    vao: NativeVertexArray,
    vbo: NativeBuffer,
    white_texture: NativeTexture,
    time: f32,
    scale_factor: f32,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct TextCacheKey {
    text: String,
    size: u32,
    font_family: String,
    font_style: FontStyle,
    letter_spacing: i32, // 放大100倍存储，避免浮点精度问题
}

struct TextTexture {
    texture: NativeTexture,
    width: u32,
    height: u32,
    last_used: Instant,
}

// 基础文本着色器
const TEXT_VS: &str = r#"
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

const TEXT_FS: &str = r#"
    #version 330 core
    in vec2 v_uv;
    out vec4 frag_color;
    uniform sampler2D u_texture;
    uniform vec4 u_color;
    uniform int u_use_gradient;
    uniform vec4 u_gradient_colors[8];
    uniform int u_gradient_count;
    uniform int u_gradient_direction; // 0 = horizontal, 1 = vertical, 2 = diagonal
    void main() {
        float alpha = texture(u_texture, v_uv).r;
        vec4 final_color = u_color;
        if (u_use_gradient > 0 && u_gradient_count >= 2) {
            float t;
            if (u_gradient_direction == 0) {
                t = v_uv.x;
            } else if (u_gradient_direction == 1) {
                t = v_uv.y;
            } else {
                t = (v_uv.x + v_uv.y) * 0.5;
            }
            t = clamp(t, 0.0, 1.0);
            float segment = 1.0 / float(u_gradient_count - 1);
            int idx = int(t / segment);
            idx = min(idx, u_gradient_count - 2);
            float local_t = (t - float(idx) * segment) / segment;
            final_color = mix(u_gradient_colors[idx], u_gradient_colors[idx + 1], local_t);
        }
        frag_color = vec4(final_color.rgb, final_color.a * alpha);
    }
"#;

impl TextRenderer {
    #[allow(dead_code)]
    pub fn new(gl: Rc<Context>) -> Self {
        let font_path = find_system_font().unwrap_or_else(default_font_path);
        Self::with_font_path(gl, &font_path)
    }

    pub fn with_font_path(gl: Rc<Context>, font_path: &str) -> Self {
        let shader = unsafe { create_program(&gl, TEXT_VS, TEXT_FS) };
        let uniforms = ShaderUniforms::new(&gl, shader);
        let vao = unsafe { gl.create_vertex_array().unwrap() };
        let vbo = unsafe { gl.create_buffer().unwrap() };

        unsafe {
            gl.bind_vertex_array(Some(vao));
            gl.bind_buffer(ARRAY_BUFFER, Some(vbo));
            gl.vertex_attrib_pointer_f32(0, 2, FLOAT, false, 4 * 4, 0);
            gl.enable_vertex_attrib_array(0);
            gl.vertex_attrib_pointer_f32(1, 2, FLOAT, false, 4 * 4, 2 * 4);
            gl.enable_vertex_attrib_array(1);
            gl.bind_vertex_array(None);
        }

        let mut fonts = HashMap::new();
        let default_font = "default".to_string();

        let font_result = FontFamily::from_single_file(font_path);
        match font_result {
            Ok(family) => {
                // 尝试加载配套粗体（msyh.ttc → msyhbd.ttc 等命名规律），
                // 成功则 Bold 样式生效；失败退化为仅 regular
                let loaded = match find_bold_font(font_path) {
                    Some(bold_path) => {
                        match FontFamily::from_files(font_path, Some(&bold_path), None, None) {
                            Ok(f) => f,
                            Err(e) => {
                                eprintln!(
                                    "Font warning: bold load failed ({e}), using regular only"
                                );
                                family
                            }
                        }
                    }
                    None => family,
                };
                fonts.insert(default_font.clone(), loaded);
            }
            Err(e) => {
                eprintln!("Font warning: {} - using system font search", e);
                if let Some(sys_path) = find_system_font() {
                    if sys_path != font_path {
                        match FontFamily::from_single_file(&sys_path) {
                            Ok(family) => {
                                fonts.insert(default_font.clone(), family);
                            }
                            Err(e2) => {
                                eprintln!("Font error: {} - text rendering disabled", e2);
                            }
                        }
                    }
                }
            }
        }

        // 创建 1x1 白色纹理，用于下划线等纯色绘制
        let white_texture = unsafe {
            let tex = gl.create_texture().unwrap();
            gl.bind_texture(TEXTURE_2D, Some(tex));
            gl.tex_image_2d(
                TEXTURE_2D,
                0,
                glow::R8 as i32,
                1,
                1,
                0,
                RED,
                UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&[255u8])),
            );
            gl.tex_parameter_i32(TEXTURE_2D, TEXTURE_MIN_FILTER, LINEAR as i32);
            gl.tex_parameter_i32(TEXTURE_2D, TEXTURE_MAG_FILTER, LINEAR as i32);
            gl.bind_texture(TEXTURE_2D, None);
            tex
        };

        Self {
            gl,
            fonts,
            default_font,
            cache: HashMap::new(),
            shader,
            uniforms,
            vao,
            vbo,
            white_texture,
            time: 0.0,
            scale_factor: 1.0,
        }
    }

    // 清理纹理缓存，限制大小
    fn cleanup_cache(&mut self) {
        const MAX_CACHE_SIZE: usize = 128;
        if self.cache.len() <= MAX_CACHE_SIZE {
            return;
        }

        let mut entries: Vec<_> = self
            .cache
            .iter()
            .map(|(k, v)| (k.clone(), v.last_used))
            .collect();

        entries.sort_by_key(|(_, t)| *t);

        let remove_count = self.cache.len() - MAX_CACHE_SIZE;
        for (key, _) in entries.into_iter().take(remove_count) {
            if let Some(tex) = self.cache.remove(&key) {
                unsafe {
                    self.gl.delete_texture(tex.texture);
                }
            }
        }
    }

    // 预留：注册字体族
    #[allow(dead_code)]
    pub fn register_font_family(&mut self, name: &str, family: FontFamily) {
        self.fonts.insert(name.to_string(), family);
    }

    // 预留：设置默认字体
    #[allow(dead_code)]
    pub fn set_default_font(&mut self, name: &str) {
        if self.fonts.contains_key(name) {
            self.default_font = name.to_string();
        }
    }

    // 预留：更新动画时间
    #[allow(dead_code)]
    pub fn update_time(&mut self, delta_time: f32) {
        self.time += delta_time;
    }

    /// 设置 HiDPI 缩放因子，使文本在高分屏上保持清晰
    pub fn set_scale_factor(&mut self, scale: f32) {
        self.scale_factor = scale.max(1.0);
    }

    // 渲染简单文本
    pub fn render_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        style: &TextStyle,
        resolution: (f32, f32),
    ) {
        self.render_text_with_font(text, x, y, style, &self.default_font.clone(), resolution);
    }

    // 渲染指定字体的文本
    pub fn render_text_with_font(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        style: &TextStyle,
        font_family: &str,
        resolution: (f32, f32),
    ) {
        if text.is_empty() {
            return;
        }

        // 先渲染阴影（如果有）
        if let Some(ref shadow) = style.shadow {
            self.render_shadow(text, x, y, style, shadow, font_family, resolution);
        }

        // 渲染主文字
        self.render_main_text(text, x, y, style, font_family, resolution);
    }

    // 预留：渲染富文本（多片段）
    #[allow(dead_code)]
    pub fn render_rich_text(&mut self, spans: &[TextSpan], x: f32, y: f32, resolution: (f32, f32)) {
        let mut current_x = x;
        for span in spans {
            let (w, _h) = self.measure_text(
                &span.text,
                span.style.size,
                &self.default_font,
                span.style.font_style,
                span.style.letter_spacing,
            );
            self.render_text(&span.text, current_x, y, &span.style, resolution);
            current_x += w;
        }
    }

    // 预留：渲染多行文本（支持行高控制）
    #[allow(dead_code)]
    pub fn render_multiline_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        max_width: f32,
        style: &TextStyle,
        resolution: (f32, f32),
    ) -> f32 {
        if text.is_empty() {
            return y;
        }

        let line_height_px = style.size * style.line_height.max(1.0);
        let mut current_y = y;
        let mut current_line = String::new();
        let mut current_width = 0.0f32;

        // 预获取字体和光栅化参数，避免每字符重复查找
        let raster_size = style.size * self.scale_factor;
        let raster_spacing = style.letter_spacing * self.scale_factor;

        // 先收集所有行，再逐行渲染（避免借用冲突）
        let mut lines: Vec<String> = Vec::new();
        {
            let font = self
                .fonts
                .get(&self.default_font)
                .expect("No default font loaded");
            let f = font.get_font(style.font_style);

            for ch in text.chars() {
                if ch == '\n' {
                    lines.push(std::mem::take(&mut current_line));
                    current_width = 0.0;
                } else {
                    let char_metrics = f.metrics(ch, raster_size);
                    let char_w = (char_metrics.advance_width + raster_spacing) / self.scale_factor;
                    if current_width + char_w > max_width && !current_line.is_empty() {
                        lines.push(std::mem::take(&mut current_line));
                        current_width = 0.0;
                    }
                    current_line.push(ch);
                    current_width += char_w;
                }
            }
            if !current_line.is_empty() {
                lines.push(current_line);
            }
        }

        // 渲染所有行
        for line in &lines {
            if !line.is_empty() {
                self.render_text(line, x, current_y, style, resolution);
            }
            current_y += line_height_px;
        }

        current_y
    }

    // 测量文本尺寸（支持字间距，返回逻辑像素尺寸）
    pub fn measure_text(
        &self,
        text: &str,
        size: f32,
        font_family: &str,
        font_style: FontStyle,
        letter_spacing: f32,
    ) -> (f32, f32) {
        let font = self
            .fonts
            .get(font_family)
            .unwrap_or_else(|| self.fonts.get(&self.default_font).unwrap());
        let f = font.get_font(font_style);

        let raster_size = size * self.scale_factor;
        let raster_spacing = letter_spacing * self.scale_factor;

        let mut width = 0.0;
        let mut max_ascent = 0.0f32;
        let mut max_descent = 0.0f32;
        let char_count = text.chars().count();
        for ch in text.chars() {
            let metrics = f.metrics(ch, raster_size);
            width += metrics.advance_width + raster_spacing;
            let ascent = (metrics.ymin.abs() as f32).max(0.0);
            let descent = (metrics.height as f32 + metrics.ymin as f32).max(0.0);
            max_ascent = max_ascent.max(ascent);
            max_descent = max_descent.max(descent);
        }
        if char_count > 0 {
            width -= raster_spacing;
        }
        let actual_height = (max_ascent + max_descent) / self.scale_factor;
        let height = actual_height.max(size * 1.2);
        (width / self.scale_factor, height)
    }

    // 预留：字体大小自适应
    #[allow(dead_code)]
    pub fn fit_text_size(
        &self,
        text: &str,
        max_width: f32,
        max_size: f32,
        font_family: &str,
        font_style: FontStyle,
    ) -> f32 {
        let mut size = max_size;
        loop {
            let (w, _) = self.measure_text(text, size, font_family, font_style, 0.0);
            if w <= max_width || size <= 8.0 {
                return size;
            }
            size -= 1.0;
        }
    }

    // 内部方法：渲染阴影
    fn render_shadow(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        style: &TextStyle,
        shadow: &Shadow,
        font_family: &str,
        resolution: (f32, f32),
    ) {
        let shadow_x = x + shadow.offset_x;
        let shadow_y = y + shadow.offset_y;
        let mut shadow_style = style.clone();
        shadow_style.color = shadow.color;
        shadow_style.shadow = None; // 避免递归
        self.render_main_text(
            text,
            shadow_x,
            shadow_y,
            &shadow_style,
            font_family,
            resolution,
        );
    }

    // 内部方法：渲染主文字
    fn render_main_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        style: &TextStyle,
        font_family: &str,
        resolution: (f32, f32),
    ) {
        let key = TextCacheKey {
            text: text.to_string(),
            size: style.size as u32,
            font_family: font_family.to_string(),
            font_style: style.font_style,
            letter_spacing: (style.letter_spacing * 10000.0) as i32,
        };

        // 先检查缓存，如果不存在则生成纹理
        if !self.cache.contains_key(&key) {
            // 获取字体族名称，避免借用冲突
            let family_name = if self.fonts.contains_key(font_family) {
                font_family.to_string()
            } else {
                self.default_font.clone()
            };
            self.generate_texture(
                text,
                style.size,
                &family_name,
                style.font_style,
                style.letter_spacing,
            );
        }

        let (physical_w, physical_h, texture) = match self.cache.get_mut(&key) {
            Some(tex) => {
                tex.last_used = Instant::now();
                (tex.width as f32, tex.height as f32, tex.texture)
            }
            None => return,
        };

        // 转换物理像素为逻辑像素（HiDPI）
        let w = physical_w / self.scale_factor;
        let h = physical_h / self.scale_factor;

        unsafe {
            self.gl.enable(BLEND);
            self.gl.blend_func(SRC_ALPHA, ONE_MINUS_SRC_ALPHA);

            // 如果有发光效果，先渲染发光
            if let Some(ref glow) = style.glow {
                self.gl.use_program(Some(self.shader));
                self.gl.uniform_2_f32(
                    self.uniforms.resolution.as_ref(),
                    resolution.0,
                    resolution.1,
                );
                self.gl
                    .uniform_1_i32(self.uniforms.use_gradient.as_ref(), 0);
                self.gl.active_texture(TEXTURE0);
                self.gl.bind_texture(TEXTURE_2D, Some(texture));
                self.gl.uniform_1_i32(self.uniforms.texture.as_ref(), 0);

                let time_factor = if glow.animation_speed > 0.0 {
                    (self.time * glow.animation_speed).sin() * 0.5 + 0.5
                } else {
                    1.0
                };
                let animated_radius = glow.radius * (0.92 + time_factor * 0.16);
                let animated_intensity = glow.intensity * (0.9 + time_factor * 0.2);

                let layers = 8;
                for i in 0..layers {
                    let angle = (i as f32 / layers as f32) * std::f32::consts::PI * 2.0;
                    let offset_x = angle.cos() * animated_radius;
                    let offset_y = angle.sin() * animated_radius;
                    let alpha = animated_intensity * (1.0 - (i as f32 / layers as f32) * 0.3);
                    self.gl.uniform_4_f32(
                        self.uniforms.color.as_ref(),
                        glow.color[0],
                        glow.color[1],
                        glow.color[2],
                        glow.color[3] * alpha,
                    );
                    self.draw_text_quad(x + offset_x, y + offset_y, w, h);
                }
            }

            // 如果有描边，先渲染描边（8个方向的偏移）
            if let Some(ref outline) = style.outline {
                self.gl.use_program(Some(self.shader));
                self.gl.uniform_2_f32(
                    self.uniforms.resolution.as_ref(),
                    resolution.0,
                    resolution.1,
                );
                self.gl.uniform_4_f32(
                    self.uniforms.color.as_ref(),
                    outline.color[0],
                    outline.color[1],
                    outline.color[2],
                    outline.color[3],
                );
                self.gl.active_texture(TEXTURE0);
                self.gl.bind_texture(TEXTURE_2D, Some(texture));
                self.gl.uniform_1_i32(self.uniforms.texture.as_ref(), 0);

                let offsets = [
                    (-outline.width, -outline.width),
                    (0.0, -outline.width),
                    (outline.width, -outline.width),
                    (-outline.width, 0.0),
                    (outline.width, 0.0),
                    (-outline.width, outline.width),
                    (0.0, outline.width),
                    (outline.width, outline.width),
                ];

                for (ox, oy) in &offsets {
                    self.draw_text_quad(x + ox, y + oy, w, h);
                }
            }

            // 渲染主文字
            self.gl.use_program(Some(self.shader));
            self.gl.uniform_2_f32(
                self.uniforms.resolution.as_ref(),
                resolution.0,
                resolution.1,
            );

            // 设置渐变参数
            if let Some(ref gradient) = style.gradient {
                let colors = &gradient.colors;
                self.gl
                    .uniform_1_i32(self.uniforms.use_gradient.as_ref(), 1);
                self.gl.uniform_1_i32(
                    self.uniforms.gradient_count.as_ref(),
                    colors.len().min(8) as i32,
                );
                for (i, color) in colors.iter().take(8).enumerate() {
                    self.gl.uniform_4_f32(
                        self.uniforms.gradient_colors[i].as_ref(),
                        color[0],
                        color[1],
                        color[2],
                        color[3],
                    );
                }
                self.gl.uniform_1_i32(
                    self.uniforms.gradient_direction.as_ref(),
                    match gradient.direction {
                        GradientDirection::Horizontal => 0,
                        GradientDirection::Vertical => 1,
                        GradientDirection::Diagonal => 2,
                    },
                );
            } else {
                self.gl
                    .uniform_1_i32(self.uniforms.use_gradient.as_ref(), 0);
                self.gl.uniform_4_f32(
                    self.uniforms.color.as_ref(),
                    style.color[0],
                    style.color[1],
                    style.color[2],
                    style.color[3],
                );
            }
            self.gl.active_texture(TEXTURE0);
            self.gl.bind_texture(TEXTURE_2D, Some(texture));
            self.gl.uniform_1_i32(self.uniforms.texture.as_ref(), 0);

            self.draw_text_quad(x, y, w, h);

            // 绘制下划线
            if style.underline {
                let underline_y = y + style.size * 1.2;
                let underline_thickness = (style.size * 0.08).max(2.0);
                self.gl.use_program(Some(self.shader));
                self.gl.uniform_2_f32(
                    self.uniforms.resolution.as_ref(),
                    resolution.0,
                    resolution.1,
                );
                self.gl.uniform_4_f32(
                    self.uniforms.color.as_ref(),
                    style.underline_color[0],
                    style.underline_color[1],
                    style.underline_color[2],
                    style.underline_color[3],
                );
                self.gl.active_texture(TEXTURE0);
                self.gl.bind_texture(TEXTURE_2D, Some(self.white_texture));
                self.gl.uniform_1_i32(self.uniforms.texture.as_ref(), 0);
                self.draw_text_quad(x, underline_y, w, underline_thickness);
            }

            self.gl.disable(BLEND);
        }
    }

    // 辅助方法：绘制文字四边形
    unsafe fn draw_text_quad(&self, x: f32, y: f32, w: f32, h: f32) {
        unsafe {
            let x2 = x + w;
            let y2 = y + h;
            let vertices: [f32; 24] = [
                x, y, 0.0, 0.0, x2, y, 1.0, 0.0, x2, y2, 1.0, 1.0, x, y, 0.0, 0.0, x2, y2, 1.0,
                1.0, x, y2, 0.0, 1.0,
            ];

            self.gl.bind_vertex_array(Some(self.vao));
            self.gl.bind_buffer(ARRAY_BUFFER, Some(self.vbo));
            self.gl.buffer_data_u8_slice(
                ARRAY_BUFFER,
                bytemuck::cast_slice(vertices.as_slice()),
                DYNAMIC_DRAW,
            );
            self.gl.draw_arrays(TRIANGLES, 0, 6);
            self.gl.bind_vertex_array(None);
        }
    }

    fn generate_texture(
        &mut self,
        text: &str,
        size: f32,
        font_family: &str,
        font_style: FontStyle,
        letter_spacing: f32,
    ) {
        let font = match self.fonts.get(font_family) {
            Some(f) => f,
            None => match self.fonts.get(&self.default_font) {
                Some(f) => f,
                None => {
                    log::warn!(
                        "Font '{}' not found and default font '{}' not loaded — text will not render",
                        font_family,
                        self.default_font
                    );
                    return;
                }
            },
        };
        let f = font.get_font(font_style);

        // HiDPI: 以物理像素栅格化，保持高分屏文字清晰
        let raster_size = size * self.scale_factor;
        let raster_spacing = letter_spacing * self.scale_factor;

        let char_count = text.chars().count();
        let mut total_width = 0f32;
        for ch in text.chars() {
            let (metrics, _) = f.rasterize(ch, raster_size);
            total_width += metrics.advance_width + raster_spacing;
        }
        // 减去最后一个字符的字间距
        if char_count > 0 {
            total_width -= raster_spacing;
        }

        let width = (total_width.ceil() as u32).max(1);

        // 第一遍：测量所有字形，找到最大底部位置，避免 descender 被裁切
        let baseline = raster_size * 0.8;
        let mut max_bottom = baseline;
        for ch in text.chars() {
            let (metrics, _) = f.rasterize(ch, raster_size);
            // 字形底部 = baseline - metrics.ymin（ymin 通常为负，-ymin 为正）
            let bottom = baseline - metrics.ymin as f32;
            if bottom > max_bottom {
                max_bottom = bottom;
            }
        }
        // 高度 = max(字形底部, baseline * 1.5)，留出余量
        let height = ((max_bottom * 1.2).ceil() as u32).max(1);

        let mut bitmap = vec![0u8; (width * height) as usize];
        let mut x_offset = 0f32;

        for ch in text.chars() {
            let (metrics, glyph_bitmap) = f.rasterize(ch, raster_size);
            let gw = metrics.width;
            let gh = metrics.height;
            let gx = x_offset + metrics.xmin as f32;
            let gy = baseline - (metrics.height as f32 + metrics.ymin as f32);

            for row in 0..gh {
                for col in 0..gw {
                    let src_idx = row * gw + col;
                    let dst_x = (gx + col as f32) as i32;
                    let dst_y = (gy + row as f32) as i32;

                    if dst_x >= 0 && dst_x < width as i32 && dst_y >= 0 && dst_y < height as i32 {
                        let dst_idx = (dst_y as u32 * width + dst_x as u32) as usize;
                        if src_idx < glyph_bitmap.len() && dst_idx < bitmap.len() {
                            bitmap[dst_idx] = glyph_bitmap[src_idx];
                        }
                    }
                }
            }
            x_offset += metrics.advance_width + raster_spacing;
        }

        unsafe {
            let texture = self.gl.create_texture().unwrap();
            self.gl.bind_texture(TEXTURE_2D, Some(texture));
            self.gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
            self.gl.tex_image_2d(
                TEXTURE_2D,
                0,
                glow::R8 as i32,
                width as i32,
                height as i32,
                0,
                RED,
                UNSIGNED_BYTE,
                glow::PixelUnpackData::Slice(Some(&bitmap)),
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

            self.cache.insert(
                TextCacheKey {
                    text: text.to_string(),
                    size: size as u32,
                    font_family: font_family.to_string(),
                    font_style,
                    letter_spacing: (letter_spacing * 10000.0) as i32,
                },
                TextTexture {
                    texture,
                    width,
                    height,
                    last_used: Instant::now(),
                },
            );

            // 清理缓存防止内存泄漏
            self.cleanup_cache();
        }
    }
}

// ==================== 跨平台字体探测 ====================

/// 探测系统默认字体路径（跨平台）
///
/// 在 regular 字体同目录寻找配套粗体（命名规律：stem + bd/b/bold）。
/// Windows 微软雅黑 msyh.ttc → msyhbd.ttc；找不到返回 None。
pub fn find_bold_font(regular: &str) -> Option<String> {
    let path = Path::new(regular);
    let dir = path.parent()?;
    let stem = path.file_stem()?.to_string_lossy().to_string();
    let ext = path.extension()?.to_string_lossy().to_string();
    for suffix in ["bd", "b", "-bold", "bold"] {
        let candidate = format!("{stem}{suffix}.{ext}");
        let full = dir.join(&candidate);
        if full.exists() {
            return Some(full.to_string_lossy().to_string());
        }
    }
    None
}

/// 按优先级尝试：
/// - Windows: 微软雅黑 > 黑体 > Arial
/// - macOS: PingFang SC > Hiragino Sans GB > Helvetica
/// - Linux: Noto Sans CJK > WenQuanYi > DejaVu Sans
pub fn find_system_font() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        let candidates = &[
            "C:/Windows/Fonts/msyh.ttc",
            "C:/Windows/Fonts/msyhbd.ttc",
            "C:/Windows/Fonts/simhei.ttf",
            "C:/Windows/Fonts/simsun.ttc",
            "C:/Windows/Fonts/arial.ttf",
        ];
        for path in candidates {
            if Path::new(path).exists() {
                return Some(path.to_string());
            }
        }
    }

    #[cfg(target_os = "macos")]
    {
        let candidates = &[
            "/System/Library/Fonts/PingFang.ttc",
            "/System/Library/Fonts/STHeiti Light.ttc",
            "/System/Library/Fonts/STHeiti Medium.ttc",
            "/System/Library/Fonts/Helvetica.ttc",
            "/Library/Fonts/Arial.ttf",
        ];
        for path in candidates {
            if Path::new(path).exists() {
                return Some(path.to_string());
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        let candidates = &[
            "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/TTF/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        ];
        for path in candidates {
            if Path::new(path).exists() {
                return Some(path.to_string());
            }
        }
    }

    None
}

/// 跨平台兜底字体路径（当 find_system_font 返回 None 时使用）
fn default_font_path() -> String {
    #[cfg(target_os = "windows")]
    {
        return "C:/Windows/Fonts/arial.ttf".to_string();
    }
    #[cfg(target_os = "macos")]
    {
        return "/Library/Fonts/Arial.ttf".to_string();
    }
    #[cfg(target_os = "linux")]
    {
        return "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf".to_string();
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        return "arial.ttf".to_string();
    }
}

use crate::gl_utils::create_program;
