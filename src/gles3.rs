#![allow(dead_code, non_snake_case)]
use std::ffi::{c_char, c_int, c_void, CString};
use crate::math::{Color, Rect};

pub const GL_COLOR_BUFFER_BIT: u32 = 0x00004000;
pub const GL_BLEND: u32 = 0x0BE2;
pub const GL_SCISSOR_TEST: u32 = 0x0C11;
pub const GL_SRC_ALPHA: u32 = 0x0302;
pub const GL_ONE_MINUS_SRC_ALPHA: u32 = 0x0303;
pub const GL_ONE: u32 = 1;
pub const GL_TRIANGLES: u32 = 0x0004;
pub const GL_FLOAT: u32 = 0x1406;
pub const GL_FALSE: u8 = 0;
pub const GL_FRAGMENT_SHADER: u32 = 0x8B30;
pub const GL_VERTEX_SHADER: u32 = 0x8B31;
pub const GL_COMPILE_STATUS: u32 = 0x8B81;
pub const GL_LINK_STATUS: u32 = 0x8B82;
pub const GL_ARRAY_BUFFER: u32 = 0x8892;
pub const GL_DYNAMIC_DRAW: u32 = 0x88E8;
pub const GL_STATIC_DRAW: u32 = 0x88E4;
pub const GL_TEXTURE_2D: u32 = 0x0DE1;
pub const GL_TEXTURE0: u32 = 0x84C0;
pub const GL_TEXTURE1: u32 = 0x84C1;

#[link(name = "dl")]
extern "C" {
    fn dlopen(filename: *const c_char, flag: c_int) -> *mut c_void;
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

pub struct GlApi {
    pub glViewport: unsafe extern "C" fn(i32, i32, i32, i32),
    pub glClearColor: unsafe extern "C" fn(f32, f32, f32, f32),
    pub glClear: unsafe extern "C" fn(u32),
    pub glEnable: unsafe extern "C" fn(u32),
    pub glDisable: unsafe extern "C" fn(u32),
    pub glBlendFunc: unsafe extern "C" fn(u32, u32),
    pub glScissor: unsafe extern "C" fn(i32, i32, i32, i32),
    pub glCreateShader: unsafe extern "C" fn(u32) -> u32,
    pub glShaderSource: unsafe extern "C" fn(u32, i32, *const *const c_char, *const i32),
    pub glCompileShader: unsafe extern "C" fn(u32),
    pub glGetShaderiv: unsafe extern "C" fn(u32, u32, *mut i32),
    pub glGetShaderInfoLog: unsafe extern "C" fn(u32, i32, *mut i32, *mut c_char),
    pub glDeleteShader: unsafe extern "C" fn(u32),
    pub glCreateProgram: unsafe extern "C" fn() -> u32,
    pub glAttachShader: unsafe extern "C" fn(u32, u32),
    pub glLinkProgram: unsafe extern "C" fn(u32),
    pub glGetProgramiv: unsafe extern "C" fn(u32, u32, *mut i32),
    pub glDeleteProgram: unsafe extern "C" fn(u32),
    pub glUseProgram: unsafe extern "C" fn(u32),
    pub glGetUniformLocation: unsafe extern "C" fn(u32, *const c_char) -> i32,
    pub glUniform1i: unsafe extern "C" fn(i32, i32),
    pub glUniform1f: unsafe extern "C" fn(i32, f32),
    pub glUniform2f: unsafe extern "C" fn(i32, f32, f32),
    pub glUniform4f: unsafe extern "C" fn(i32, f32, f32, f32, f32),
    pub glGenVertexArrays: unsafe extern "C" fn(i32, *mut u32),
    pub glBindVertexArray: unsafe extern "C" fn(u32),
    pub glGenBuffers: unsafe extern "C" fn(i32, *mut u32),
    pub glBindBuffer: unsafe extern "C" fn(u32, u32),
    pub glBufferData: unsafe extern "C" fn(u32, isize, *const c_void, u32),
    pub glEnableVertexAttribArray: unsafe extern "C" fn(u32),
    pub glVertexAttribPointer: unsafe extern "C" fn(u32, i32, u32, u8, i32, *const c_void),
    pub glDrawArrays: unsafe extern "C" fn(u32, i32, i32),
    pub glActiveTexture: unsafe extern "C" fn(u32),
    pub glBindTexture: unsafe extern "C" fn(u32, u32),
}

impl GlApi {
    pub fn load() -> Option<Self> {
        unsafe {
            let mut h = dlopen(b"libGLESv3.so\0".as_ptr() as *const c_char, 1);
            if h.is_null() {
                h = dlopen(b"libGLESv2.so\0".as_ptr() as *const c_char, 1);
            }
            if h.is_null() {
                return None;
            }
            macro_rules! sym {
                ($name:literal) => {{
                    let p = dlsym(h, concat!($name, "\0").as_ptr() as *const c_char);
                    if p.is_null() {
                        return None;
                    }
                    std::mem::transmute(p)
                }};
            }
            Some(Self {
                glViewport: sym!("glViewport"),
                glClearColor: sym!("glClearColor"),
                glClear: sym!("glClear"),
                glEnable: sym!("glEnable"),
                glDisable: sym!("glDisable"),
                glBlendFunc: sym!("glBlendFunc"),
                glScissor: sym!("glScissor"),
                glCreateShader: sym!("glCreateShader"),
                glShaderSource: sym!("glShaderSource"),
                glCompileShader: sym!("glCompileShader"),
                glGetShaderiv: sym!("glGetShaderiv"),
                glGetShaderInfoLog: sym!("glGetShaderInfoLog"),
                glDeleteShader: sym!("glDeleteShader"),
                glCreateProgram: sym!("glCreateProgram"),
                glAttachShader: sym!("glAttachShader"),
                glLinkProgram: sym!("glLinkProgram"),
                glGetProgramiv: sym!("glGetProgramiv"),
                glDeleteProgram: sym!("glDeleteProgram"),
                glUseProgram: sym!("glUseProgram"),
                glGetUniformLocation: sym!("glGetUniformLocation"),
                glUniform1i: sym!("glUniform1i"),
                glUniform1f: sym!("glUniform1f"),
                glUniform2f: sym!("glUniform2f"),
                glUniform4f: sym!("glUniform4f"),
                glGenVertexArrays: sym!("glGenVertexArrays"),
                glBindVertexArray: sym!("glBindVertexArray"),
                glGenBuffers: sym!("glGenBuffers"),
                glBindBuffer: sym!("glBindBuffer"),
                glBufferData: sym!("glBufferData"),
                glEnableVertexAttribArray: sym!("glEnableVertexAttribArray"),
                glVertexAttribPointer: sym!("glVertexAttribPointer"),
                glDrawArrays: sym!("glDrawArrays"),
                glActiveTexture: sym!("glActiveTexture"),
                glBindTexture: sym!("glBindTexture"),
            })
        }
    }
}

const BG_VERT: &str = r#"#version 300 es
layout(location = 0) in vec2 aPos;
out vec2 vUv;
void main() {
    vUv = aPos * 0.5 + 0.5;
    gl_Position = vec4(aPos, 0.0, 1.0);
}
"#;

const BG_FRAG: &str = r#"#version 300 es
precision highp float;
in vec2 vUv;
uniform vec2 uRes;
uniform float uTime;
uniform vec4 uAccent;
uniform vec2 uTouch;
uniform float uTouchGlow;
out vec4 FragColor;

float hash12(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

void main() {
    vec2 px = vec2(vUv.x * uRes.x, (1.0 - vUv.y) * uRes.y);
    float aspect = uRes.x / max(uRes.y, 1.0);
    vec2 uv = vec2((vUv.x - 0.5) * aspect, 0.5 - vUv.y);

    // Obsidian base vertical depth
    vec3 base = mix(vec3(0.022, 0.027, 0.048), vec3(0.036, 0.048, 0.082), vUv.y);

    // Top breathing aurora lobe
    vec2 topCenter = vec2(0.14 * sin(uTime * 0.35), -0.34 + 0.03 * cos(uTime * 0.45));
    float dTop = length((uv - topCenter) * vec2(0.85, 1.25));
    float aurora = exp(-dTop * dTop * 4.2) * 0.24;

    // Secondary lower ambient glow
    vec2 botCenter = vec2(-0.18 * cos(uTime * 0.28), 0.28);
    float dBot = length((uv - botCenter) * vec2(0.95, 1.1));
    float lowerGlow = exp(-dBot * dBot * 5.0) * 0.11;

    // Finger-tracking volumetric spotlight
    float dTouch = length((px - uTouch) / max(uRes.x, 1.0));
    float fingerGlow = exp(-dTouch * dTouch * 18.0) * 0.22 * uTouchGlow;

    vec3 col = base + uAccent.rgb * (aurora + lowerGlow + fingerGlow);
    // Subtle secondary indigo tint
    col += vec3(0.32, 0.36, 0.92) * (exp(-dBot * dBot * 3.5) * 0.09);

    // Micro-dither to prevent 8-bit OLED banding
    col += (hash12(gl_FragCoord.xy) - 0.5) / 255.0;
    FragColor = vec4(col, 1.0);
}
"#;

const UI_VERT: &str = r#"#version 300 es
layout(location = 0) in vec2 aPos;
layout(location = 1) in vec2 aLocal;
layout(location = 2) in vec2 aTexUv;
layout(location = 3) in vec2 aSize;
layout(location = 4) in vec4 aParams;   // radius, border, mode, glow
layout(location = 5) in vec4 aFill;
layout(location = 6) in vec4 aBorder;

uniform vec2 uRes;

out vec2 vLocal;
out vec2 vTexUv;
out vec2 vSize;
out vec4 vParams;
out vec4 vFill;
out vec4 vBorder;

void main() {
    vec2 ndc = vec2(
        (aPos.x / uRes.x) * 2.0 - 1.0,
        1.0 - (aPos.y / uRes.y) * 2.0
    );
    gl_Position = vec4(ndc, 0.0, 1.0);
    vLocal = aLocal;
    vTexUv = aTexUv;
    vSize = aSize;
    vParams = aParams;
    vFill = aFill;
    vBorder = aBorder;
}
"#;

const UI_FRAG: &str = r#"#version 300 es
precision highp float;

in vec2 vLocal;
in vec2 vTexUv;
in vec2 vSize;
in vec4 vParams;   // x: radius, y: border, z: mode, w: glow/extra
in vec4 vFill;
in vec4 vBorder;

uniform sampler2D uTexStatic;
uniform sampler2D uTexDyn;

out vec4 FragColor;

float sdRoundBox(vec2 p, vec2 b, float r) {
    vec2 q = abs(p) - b + vec2(r);
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}

void main() {
    int mode = int(vParams.z + 0.5);

    if (mode == 1) {
        // Static atlas sprite / icon / static text
        vec4 t = texture(uTexStatic, vTexUv);
        FragColor = vec4(vFill.rgb, t.a * vFill.a);
        return;
    }
    if (mode == 2) {
        // Dynamic text slot atlas
        vec4 t = texture(uTexDyn, vTexUv);
        FragColor = vec4(vFill.rgb, t.a * vFill.a);
        return;
    }

    vec2 halfSz = vSize * 0.5;
    vec2 p = (vLocal - 0.5) * vSize;
    float r = min(vParams.x, min(halfSz.x, halfSz.y));
    float d = sdRoundBox(p, halfSz - vec2(vParams.w > 0.01 ? 6.0 : 0.8), r);

    if (mode == 3) {
        // Shockwave ripple / radar ring: vParams.x = radius_px, vParams.y = ring_thickness
        float dist = length(p);
        float ring = 1.0 - smoothstep(0.0, max(vParams.y, 1.5), abs(dist - vParams.x));
        float innerFill = smoothstep(vParams.x + 2.0, 0.0, dist) * 0.14;
        float a = clamp(ring + innerFill, 0.0, 1.0) * vFill.a;
        FragColor = vec4(vFill.rgb, a);
        return;
    }

    // mode == 0: SDF Glass Card / Pill / Button
    float aa = 1.1;
    float fillMask = 1.0 - smoothstep(-aa, aa, d);
    float borderW = vParams.y;

    // Subtle vertical glass sheen
    float topGrad = mix(0.055, -0.025, vLocal.y);
    vec3 fillCol = clamp(vFill.rgb + vec3(topGrad), 0.0, 1.0);

    // Top-lit specular border gradient
    float rimLight = mix(1.0, 0.28, vLocal.y);
    vec4 bCol = vec4(vBorder.rgb, vBorder.a * rimLight);

    float borderMask = 0.0;
    if (borderW > 0.05) {
        float outer = 1.0 - smoothstep(-aa, aa, d);
        float inner = 1.0 - smoothstep(-aa, aa, d + borderW);
        borderMask = clamp(outer - inner, 0.0, 1.0);
    }

    // Soft outer glow halo when active/pressed
    float glowAmt = 0.0;
    if (vParams.w > 0.01 && d > -1.0) {
        glowAmt = exp(-max(d, 0.0) * 0.24) * vParams.w * 0.55;
    }

    vec3 outRgb = mix(fillCol, bCol.rgb, borderMask * bCol.a);
    float outA = max(fillMask * vFill.a, borderMask * bCol.a);
    if (glowAmt > 0.002) {
        outRgb = mix(vBorder.rgb, outRgb, clamp(outA, 0.0, 1.0));
        outA = max(outA, glowAmt);
    }
    if (outA < 0.002) discard;
    FragColor = vec4(outRgb, outA);
}
"#;

#[repr(C)]
#[derive(Copy, Clone)]
pub struct UiVertex {
    pub pos: [f32; 2],
    pub local: [f32; 2],
    pub tex_uv: [f32; 2],
    pub size: [f32; 2],
    pub params: [f32; 4], // radius, border, mode, glow
    pub fill: [f32; 4],
    pub border: [f32; 4],
}

pub struct GlRenderer {
    pub gl: GlApi,
    bg_prog: u32,
    ui_prog: u32,
    bg_vao: u32,
    bg_vbo: u32,
    ui_vao: u32,
    ui_vbo: u32,
    u_bg_res: i32,
    u_bg_time: i32,
    u_bg_accent: i32,
    u_bg_touch: i32,
    u_bg_tglow: i32,
    u_ui_res: i32,
    u_ui_tex_static: i32,
    u_ui_tex_dyn: i32,
    pub tex_static: u32,
    pub tex_dyn: u32,
    pub width: f32,
    pub height: f32,
    vertices: Vec<UiVertex>,
    batches: Vec<(Option<Rect>, usize, usize)>, // (scissor, start_vert, count)
    cur_scissor: Option<Rect>,
    batch_start: usize,
}

fn compile_shader(gl: &GlApi, ty: u32, src: &str) -> u32 {
    unsafe {
        let s = (gl.glCreateShader)(ty);
        let c = CString::new(src).unwrap();
        let ptr = c.as_ptr();
        (gl.glShaderSource)(s, 1, &ptr, std::ptr::null());
        (gl.glCompileShader)(s);
        let mut ok = 0i32;
        (gl.glGetShaderiv)(s, GL_COMPILE_STATUS, &mut ok);
        if ok == 0 {
            let mut buf = vec![0u8; 512];
            let mut len = 0i32;
            (gl.glGetShaderInfoLog)(s, 512, &mut len, buf.as_mut_ptr() as *mut c_char);
            let msg = String::from_utf8_lossy(&buf[..(len.max(0) as usize)]);
            crate::jni::log_info(&format!("Shader error: {}", msg));
        }
        s
    }
}

fn link_program(gl: &GlApi, vs: &str, fs: &str) -> u32 {
    unsafe {
        let v = compile_shader(gl, GL_VERTEX_SHADER, vs);
        let f = compile_shader(gl, GL_FRAGMENT_SHADER, fs);
        let p = (gl.glCreateProgram)();
        (gl.glAttachShader)(p, v);
        (gl.glAttachShader)(p, f);
        (gl.glLinkProgram)(p);
        (gl.glDeleteShader)(v);
        (gl.glDeleteShader)(f);
        p
    }
}

impl GlRenderer {
    pub fn new() -> Option<Self> {
        let gl = GlApi::load()?;
        unsafe {
            let bg_prog = link_program(&gl, BG_VERT, BG_FRAG);
            let ui_prog = link_program(&gl, UI_VERT, UI_FRAG);

            let mut bg_vao = 0u32;
            let mut bg_vbo = 0u32;
            (gl.glGenVertexArrays)(1, &mut bg_vao);
            (gl.glGenBuffers)(1, &mut bg_vbo);
            (gl.glBindVertexArray)(bg_vao);
            (gl.glBindBuffer)(GL_ARRAY_BUFFER, bg_vbo);
            let quad: [f32; 12] = [-1.0, -1.0, 1.0, -1.0, 1.0, 1.0, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0];
            (gl.glBufferData)(GL_ARRAY_BUFFER, (quad.len() * 4) as isize, quad.as_ptr() as *const c_void, GL_STATIC_DRAW);
            (gl.glEnableVertexAttribArray)(0);
            (gl.glVertexAttribPointer)(0, 2, GL_FLOAT, GL_FALSE, 8, std::ptr::null());

            let mut ui_vao = 0u32;
            let mut ui_vbo = 0u32;
            (gl.glGenVertexArrays)(1, &mut ui_vao);
            (gl.glGenBuffers)(1, &mut ui_vbo);
            (gl.glBindVertexArray)(ui_vao);
            (gl.glBindBuffer)(GL_ARRAY_BUFFER, ui_vbo);
            let stride = std::mem::size_of::<UiVertex>() as i32;
            (gl.glEnableVertexAttribArray)(0);
            (gl.glVertexAttribPointer)(0, 2, GL_FLOAT, GL_FALSE, stride, 0 as *const c_void);
            (gl.glEnableVertexAttribArray)(1);
            (gl.glVertexAttribPointer)(1, 2, GL_FLOAT, GL_FALSE, stride, 8 as *const c_void);
            (gl.glEnableVertexAttribArray)(2);
            (gl.glVertexAttribPointer)(2, 2, GL_FLOAT, GL_FALSE, stride, 16 as *const c_void);
            (gl.glEnableVertexAttribArray)(3);
            (gl.glVertexAttribPointer)(3, 2, GL_FLOAT, GL_FALSE, stride, 24 as *const c_void);
            (gl.glEnableVertexAttribArray)(4);
            (gl.glVertexAttribPointer)(4, 4, GL_FLOAT, GL_FALSE, stride, 32 as *const c_void);
            (gl.glEnableVertexAttribArray)(5);
            (gl.glVertexAttribPointer)(5, 4, GL_FLOAT, GL_FALSE, stride, 48 as *const c_void);
            (gl.glEnableVertexAttribArray)(6);
            (gl.glVertexAttribPointer)(6, 4, GL_FLOAT, GL_FALSE, stride, 64 as *const c_void);
            (gl.glBindVertexArray)(0);

            macro_rules! uloc {
                ($p:expr, $n:literal) => {
                    (gl.glGetUniformLocation)($p, concat!($n, "\0").as_ptr() as *const c_char)
                };
            }

            Some(Self {
                u_bg_res: uloc!(bg_prog, "uRes"),
                u_bg_time: uloc!(bg_prog, "uTime"),
                u_bg_accent: uloc!(bg_prog, "uAccent"),
                u_bg_touch: uloc!(bg_prog, "uTouch"),
                u_bg_tglow: uloc!(bg_prog, "uTouchGlow"),
                u_ui_res: uloc!(ui_prog, "uRes"),
                u_ui_tex_static: uloc!(ui_prog, "uTexStatic"),
                u_ui_tex_dyn: uloc!(ui_prog, "uTexDyn"),
                gl,
                bg_prog,
                ui_prog,
                bg_vao,
                bg_vbo,
                ui_vao,
                ui_vbo,
                tex_static: 0,
                tex_dyn: 0,
                width: 1080.0,
                height: 2400.0,
                vertices: Vec::with_capacity(4096),
                batches: Vec::with_capacity(32),
                cur_scissor: None,
                batch_start: 0,
            })
        }
    }

    pub fn set_viewport(&mut self, w: i32, h: i32) {
        self.width = w.max(1) as f32;
        self.height = h.max(1) as f32;
        unsafe {
            (self.gl.glViewport)(0, 0, w, h);
        }
    }

    pub fn begin_frame(&mut self, time: f32, accent: Color, touch_x: f32, touch_y: f32, touch_glow: f32) {
        self.vertices.clear();
        self.batches.clear();
        self.cur_scissor = None;
        self.batch_start = 0;

        unsafe {
            (self.gl.glDisable)(GL_SCISSOR_TEST);
            (self.gl.glClearColor)(0.022, 0.027, 0.048, 1.0);
            (self.gl.glClear)(GL_COLOR_BUFFER_BIT);

            (self.gl.glUseProgram)(self.bg_prog);
            (self.gl.glUniform2f)(self.u_bg_res, self.width, self.height);
            (self.gl.glUniform1f)(self.u_bg_time, time);
            (self.gl.glUniform4f)(self.u_bg_accent, accent.r, accent.g, accent.b, accent.a);
            (self.gl.glUniform2f)(self.u_bg_touch, touch_x, touch_y);
            (self.gl.glUniform1f)(self.u_bg_tglow, touch_glow);
            (self.gl.glBindVertexArray)(self.bg_vao);
            (self.gl.glDrawArrays)(GL_TRIANGLES, 0, 6);
        }
    }

    pub fn set_scissor(&mut self, rect: Option<Rect>) {
        let len = self.vertices.len();
        if len > self.batch_start {
            self.batches.push((self.cur_scissor, self.batch_start, len - self.batch_start));
            self.batch_start = len;
        }
        self.cur_scissor = rect;
    }

    #[inline]
    pub fn push_glass_box(
        &mut self,
        rect: Rect,
        radius: f32,
        border_px: f32,
        glow: f32,
        fill: Color,
        border: Color,
    ) {
        let pad = if glow > 0.01 { 6.0 } else { 0.8 };
        let r = Rect::new(rect.x - pad, rect.y - pad, rect.w + pad * 2.0, rect.h + pad * 2.0);
        self.push_raw_quad(r, [0.0, 0.0, 1.0, 1.0], [radius, border_px, 0.0, glow], fill, border);
    }

    #[inline]
    pub fn push_ripple(&mut self, cx: f32, cy: f32, radius: f32, thickness: f32, color: Color) {
        let box_r = radius + thickness + 4.0;
        let rect = Rect::new(cx - box_r, cy - box_r, box_r * 2.0, box_r * 2.0);
        self.push_raw_quad(rect, [0.0, 0.0, 1.0, 1.0], [radius, thickness, 3.0, 0.0], color, Color::TRANSPARENT);
    }

    #[inline]
    pub fn push_sprite(&mut self, rect: Rect, uv: [f32; 4], tint: Color, is_dyn: bool) {
        let mode = if is_dyn { 2.0 } else { 1.0 };
        self.push_raw_quad(rect, uv, [0.0, 0.0, mode, 0.0], tint, Color::TRANSPARENT);
    }

    fn push_raw_quad(&mut self, r: Rect, uv: [f32; 4], params: [f32; 4], fill: Color, border: Color) {
        let f = [fill.r, fill.g, fill.b, fill.a];
        let b = [border.r, border.g, border.b, border.a];
        let sz = [r.w, r.h];
        let (x0, y0, x1, y1) = (r.x, r.y, r.x + r.w, r.y + r.h);
        let (u0, v0, u1, v1) = (uv[0], uv[1], uv[2], uv[3]);

        let v_tl = UiVertex { pos: [x0, y0], local: [0.0, 0.0], tex_uv: [u0, v0], size: sz, params, fill: f, border: b };
        let v_tr = UiVertex { pos: [x1, y0], local: [1.0, 0.0], tex_uv: [u1, v0], size: sz, params, fill: f, border: b };
        let v_br = UiVertex { pos: [x1, y1], local: [1.0, 1.0], tex_uv: [u1, v1], size: sz, params, fill: f, border: b };
        let v_bl = UiVertex { pos: [x0, y1], local: [0.0, 1.0], tex_uv: [u0, v1], size: sz, params, fill: f, border: b };
        self.vertices.extend_from_slice(&[v_tl, v_tr, v_br, v_tl, v_br, v_bl]);
    }

    pub fn end_frame(&mut self) {
        let len = self.vertices.len();
        if len > self.batch_start {
            self.batches.push((self.cur_scissor, self.batch_start, len - self.batch_start));
        }
        if self.vertices.is_empty() {
            return;
        }
        unsafe {
            (self.gl.glEnable)(GL_BLEND);
            (self.gl.glBlendFunc)(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
            (self.gl.glUseProgram)(self.ui_prog);
            (self.gl.glUniform2f)(self.u_ui_res, self.width, self.height);

            (self.gl.glActiveTexture)(GL_TEXTURE0);
            (self.gl.glBindTexture)(GL_TEXTURE_2D, self.tex_static);
            (self.gl.glUniform1i)(self.u_ui_tex_static, 0);

            (self.gl.glActiveTexture)(GL_TEXTURE1);
            (self.gl.glBindTexture)(GL_TEXTURE_2D, self.tex_dyn);
            (self.gl.glUniform1i)(self.u_ui_tex_dyn, 1);

            (self.gl.glBindVertexArray)(self.ui_vao);
            (self.gl.glBindBuffer)(GL_ARRAY_BUFFER, self.ui_vbo);
            (self.gl.glBufferData)(
                GL_ARRAY_BUFFER,
                (self.vertices.len() * std::mem::size_of::<UiVertex>()) as isize,
                self.vertices.as_ptr() as *const c_void,
                GL_DYNAMIC_DRAW,
            );

            for &(sc, start, count) in &self.batches {
                if let Some(r) = sc {
                    (self.gl.glEnable)(GL_SCISSOR_TEST);
                    let sy = (self.height - (r.y + r.h)).max(0.0) as i32;
                    (self.gl.glScissor)(r.x.max(0.0) as i32, sy, r.w.max(0.0) as i32, r.h.max(0.0) as i32);
                } else {
                    (self.gl.glDisable)(GL_SCISSOR_TEST);
                }
                (self.gl.glDrawArrays)(GL_TRIANGLES, start as i32, count as i32);
            }
            (self.gl.glDisable)(GL_SCISSOR_TEST);
            (self.gl.glBindVertexArray)(0);
        }
    }
}
