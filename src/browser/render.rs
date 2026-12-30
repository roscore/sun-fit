use super::*;
use web_sys::{CanvasRenderingContext2d as Pen, WebGl2RenderingContext as Gl, WebGlProgram};
type V = [f64; 3];
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn add(a: V, b: V, t: f64) -> V {
    std::array::from_fn(|i| a[i] + b[i] * t)
}
fn axis(deg: f64) -> V {
    let (s, c) = deg.to_radians().sin_cos();
    [-s, 0., c]
}
const UP: V = [0., 1., 0.];

#[derive(Clone, Copy)]
struct Tower {
    base: V,
    side: V,
    out: V,
    w: f64,
    h: f64,
}
impl Tower {
    fn point(self, x: f64, y: f64, z: f64) -> V {
        add(add(add(self.base, self.side, x), UP, y), self.out, z)
    }
    fn center(self) -> V {
        self.point(0., self.h / 2., DEPTH / 2.)
    }
    fn corners(self) -> [V; 8] {
        std::array::from_fn(|i| {
            self.point(
                if i & 1 == 0 {
                    self.w / 2.
                } else {
                    -self.w / 2.
                },
                if i & 2 == 0 { 0. } else { self.h },
                if i & 4 == 0 { 0. } else { DEPTH },
            )
        })
    }
}
fn towers(s: &Scene, rotation: f64) -> Vec<Tower> {
    let home = Building {
        distance: -DEPTH,
        offset: 0.,
        width: 20.,
        height: (s.floor as f64 + 1.) * s.storey,
    };
    std::iter::once(&home)
        .chain(&s.blocks)
        .map(|b| {
            let a = b.offset + rotation;
            let out = axis(a);
            Tower {
                base: add([0.; 3], out, b.distance),
                side: axis(a - 90.),
                out,
                w: b.width,
                h: b.height,
            }
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
pub enum View {
    Perspective,
    Top,
    Sun,
}
pub struct Camera {
    pub view: View,
    pub yaw: f64,
    pub pitch: f64,
    pub zoom: f64,
}
impl Default for Camera {
    fn default() -> Self {
        Self {
            view: View::Perspective,
            yaw: 56.,
            pitch: 25.,
            zoom: 1.,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Projection {
    target: V,
    right: V,
    up: V,
    eye: V,
    scale: f64,
    inv: f64,
    span: f64,
    w: f64,
    h: f64,
}
impl Projection {
    fn fit(cam: &Camera, objects: &[Tower], s: &Scene, sun: Sun, w: f64, h: f64) -> Self {
        let (yaw, pitch) = match cam.view {
            View::Perspective => (cam.yaw, cam.pitch),
            View::Top => (s.az - 180., 90.),
            View::Sun => (s.az - sun.az, sun.alt.max(2.)),
        };
        let (a, b) = yaw.to_radians().sin_cos();
        let (c, d) = pitch.to_radians().sin_cos();
        let (right, up, eye) = ([b, 0., -a], [-a * c, d, -b * c], [a * d, c, b * d]);
        let range = |dir| {
            objects
                .iter()
                .flat_map(|t| t.corners())
                .map(|p| dot(dir, p))
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| {
                    (lo.min(v), hi.max(v))
                })
        };
        let (x0, x1) = range(right);
        let (y0, y1) = range(up);
        let (z0, z1) = range(eye);
        let span = (x1 - x0).max(y1 - y0).max(z1 - z0);
        let scale = (0.77 * w / (x1 - x0)).min(0.66 * h / (y1 - y0)) * cam.zoom;
        let target = add(
            add(
                add([0.; 3], right, (x0 + x1) / 2.),
                up,
                (y0 + y1) / 2. + h * 0.044 / scale,
            ),
            eye,
            (z0 + z1) / 2.,
        );
        Self {
            target,
            right,
            up,
            eye,
            scale,
            inv: if cam.view == View::Perspective {
                0.32 / span
            } else {
                0.
            },
            span,
            w,
            h,
        }
    }
    fn project(self, p: V) -> (f64, f64) {
        let d = add(p, self.target, -1.);
        let k = self.scale / (1. - self.inv * dot(d, self.eye));
        (
            self.w / 2. + dot(d, self.right) * k,
            self.h / 2. - dot(d, self.up) * k,
        )
    }
    pub fn ground(self, x: f64, y: f64, height: f64) -> V {
        let delta = add(
            add([0.; 3], self.right, (x - self.w / 2.) / self.scale),
            self.up,
            (self.h / 2. - y) / self.scale,
        );
        let v = add(self.eye, delta, -self.inv);
        let base = add(self.target, delta, 1.);
        add(base, v, (height - base[1]) / v[1].max(0.04))
    }
}

pub struct Renderer {
    gl: Gl,
    program: WebGlProgram,
}
impl Renderer {
    pub fn new(canvas: &HtmlCanvasElement) -> Option<Self> {
        let gl = canvas.get_context("webgl2").ok()??.dyn_into::<Gl>().ok()?;
        let program = gl.create_program()?;
        for (kind, source) in [
            (Gl::VERTEX_SHADER, include_str!("vertex.glsl")),
            (Gl::FRAGMENT_SHADER, include_str!("fragment.glsl")),
        ] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(&shader, source);
            gl.compile_shader(&shader);
            if gl
                .get_shader_parameter(&shader, Gl::COMPILE_STATUS)
                .as_bool()
                != Some(true)
            {
                web_sys::console::error_1(&gl.get_shader_info_log(&shader)?.into());
                return None;
            }
            gl.attach_shader(&program, &shader);
        }
        gl.link_program(&program);
        if gl
            .get_program_parameter(&program, Gl::LINK_STATUS)
            .as_bool()
            != Some(true)
        {
            return None;
        }
        gl.use_program(Some(&program));
        gl.bind_buffer(Gl::ARRAY_BUFFER, Some(&gl.create_buffer()?));
        for i in 0..3 {
            gl.enable_vertex_attrib_array(i);
            gl.vertex_attrib_pointer_with_i32(i, 3, Gl::FLOAT, false, 36, i as i32 * 12);
        }
        gl.enable(Gl::DEPTH_TEST);
        gl.blend_func_separate(
            Gl::SRC_ALPHA,
            Gl::ONE_MINUS_SRC_ALPHA,
            Gl::ONE,
            Gl::ONE_MINUS_SRC_ALPHA,
        );
        Some(Self { gl, program })
    }
    fn mesh(&self, list: &[Tower], span: f64, ghost: bool) {
        let g = &self.gl;
        let mut vertices = Vec::new();
        let mut quad = |points: [V; 4], n: V, w: f64, h: f64, code: f64| {
            for k in [0, 1, 2, 0, 2, 3] {
                let u = if k == 1 || k == 2 { w } else { 0. };
                let v = if k >= 2 { h } else { 0. };
                vertices.extend(
                    points[k]
                        .into_iter()
                        .chain(n)
                        .chain([u, v, code])
                        .map(|x| x as f32),
                );
            }
        };
        if !ghost {
            let m = span * 12.;
            quad(
                [[-m, 0., -m], [m, 0., -m], [m, 0., m], [-m, 0., m]],
                UP,
                0.,
                0.,
                0.,
            );
        }
        for (i, t) in list.iter().enumerate() {
            let code = if i == 0 { 1. } else { 2. };
            let corners = t.corners();
            for (ids, n, w) in [
                ([1, 0, 2, 3], add([0.; 3], t.out, -1.), t.w),
                ([5, 4, 6, 7], t.out, t.w),
                ([0, 4, 6, 2], t.side, DEPTH),
                ([1, 5, 7, 3], add([0.; 3], t.side, -1.), DEPTH),
            ] {
                quad(ids.map(|k| corners[k]), n, w, t.h, code);
            }
            quad([3, 2, 6, 7].map(|k| corners[k]), UP, t.w, DEPTH, code);
        }
        let data = js_sys::Float32Array::from(vertices.as_slice());
        g.buffer_data_with_array_buffer_view(Gl::ARRAY_BUFFER, &data, Gl::DYNAMIC_DRAW);
        g.draw_arrays(Gl::TRIANGLES, 0, (vertices.len() / 9) as i32);
    }
    fn draw(&self, f: Projection, list: &[Tower], old: &[Tower], s: &Scene, sun: Sun) {
        let g = &self.gl;
        let loc = |name: &str| g.get_uniform_location(&self.program, name);
        g.viewport(0, 0, g.drawing_buffer_width(), g.drawing_buffer_height());
        g.clear_color(0., 0., 0., 0.);
        g.clear(Gl::COLOR_BUFFER_BIT | Gl::DEPTH_BUFFER_BIT);
        for (key, v) in [
            ("target", f.target),
            ("rightAxis", f.right),
            ("upAxis", f.up),
            ("eye", f.eye),
            ("light", sun.direction(s.az)),
        ] {
            g.uniform3fv_with_f32_array(loc(key).as_ref(), &v.map(|x| x as f32));
        }
        g.uniform4f(
            loc("lens").as_ref(),
            (2. * f.scale / f.w) as f32,
            (2. * f.scale / f.h) as f32,
            f.inv as f32,
            (0.45 / f.span) as f32,
        );
        g.uniform4f(
            loc("windowRect").as_ref(),
            s.eye() as f32,
            s.width as f32,
            s.height as f32,
            s.storey as f32,
        );
        g.uniform1i(
            loc("lit").as_ref(),
            (exposure(s, sun) == Cause::Direct) as i32,
        );
        g.uniform1i(loc("count").as_ref(), list.len() as i32);
        g.uniform1f(loc("span").as_ref(), f.span as f32);
        let mut heights = [0.; 4];
        for (i, t) in list.iter().enumerate() {
            g.uniform4f(
                loc(&format!("boxes[{i}]")).as_ref(),
                -t.out[0] as f32,
                t.out[2] as f32,
                dot(t.base, t.out) as f32,
                t.w as f32,
            );
            heights[i] = t.h as f32;
        }
        g.uniform4fv_with_f32_array(loc("heights").as_ref(), &heights);
        g.uniform1i(loc("ghost").as_ref(), 0);
        self.mesh(list, f.span, false);
        if !old.is_empty() {
            g.uniform1i(loc("ghost").as_ref(), 1);
            g.enable(Gl::BLEND);
            g.depth_mask(false);
            g.disable(Gl::DEPTH_TEST);
            self.mesh(old, f.span, true);
            g.depth_mask(true);
            g.enable(Gl::DEPTH_TEST);
            g.disable(Gl::BLEND);
        }
    }
}

fn line(p: &Pen, a: (f64, f64), b: (f64, f64), color: &str, width: f64) {
    p.set_stroke_style_str(color);
    p.set_line_width(width);
    p.begin_path();
    p.move_to(a.0, a.1);
    p.line_to(b.0, b.1);
    p.stroke();
}
fn dot_at(p: &Pen, x: f64, y: f64, r: f64, color: &str) {
    p.begin_path();
    p.set_fill_style_str(color);
    let _ = p.arc(x, y, r, 0., std::f64::consts::TAU);
    p.fill();
}
fn label(p: &Pen, x: f64, y: f64, t: &str, color: &str) {
    p.set_text_align("center");
    p.set_fill_style_str(color);
    p.set_font("bold 12px system-ui, sans-serif");
    let _ = p.fill_text(t, x, y + 4.);
}
fn path(p: &Pen, points: &[(f64, f64)], color: &str) {
    p.begin_path();
    for &(x, y) in points {
        p.line_to(x, y);
    }
    p.close_path();
    p.set_fill_style_str(color);
    p.fill();
}
fn compass(p: &Pen, f: Projection, s: &Scene) {
    let x = f.w - 39.;
    let y = 40.;
    dot_at(p, x, y, 24., "#ffffffcf");
    let north = axis(-s.az);
    let a = dot(north, f.right).atan2(dot(north, f.up));
    p.save();
    let _ = p.translate(x, y);
    let _ = p.rotate(a);
    path(p, &[(0., -13.), (-5., 2.), (5., 2.)], "#e6613e");
    path(p, &[(0., 14.), (-5., 2.), (5., 2.)], "#425c74");
    p.restore();
    label(p, x + 21. * a.sin(), y - 21. * a.cos(), "N", "#293e52");
}
fn arc(p: &Pen, f: Projection, s: &Scene, day: u16, r: &Report, time: u16) {
    // Project the solar direction on a schematic celestial sphere above the model.
    let center = add(f.target, f.up, 0.20 * f.h / f.scale);
    let radius = (0.37 * f.w).min(0.29 * f.h) / f.scale;
    let point = |t: u16| {
        let direction = sun(s, day, t.into()).direction(s.az);
        f.project(add(center, direction, radius))
    };
    let mut prev = point(r.rise);
    for i in 1..=100 {
        let pos = point(r.rise + ((r.set - r.rise) as u32 * i / 100) as u16);
        if i % 2 == 0 {
            line(p, prev, pos, "#f89a23", 2.);
        }
        prev = pos;
    }
    if (r.rise..=r.set).contains(&time) {
        let (x, y) = point(time);
        for (radius, c) in [
            (28., "#ffcc4229"),
            (20., "#ffd44055"),
            (14., "#fff7cd"),
            (11., "#ffb320"),
        ] {
            dot_at(p, x, y, radius, c);
        }
    }
}

type Area = ([(f64, f64); 8], (f64, f64), f64);
#[derive(Default)]
pub struct HitMap {
    pub frame: Projection,
    areas: Vec<Area>,
}
impl HitMap {
    pub fn pick(&self, x: f64, y: f64) -> Option<(usize, f64)> {
        self.areas
            .iter()
            .enumerate()
            .rev()
            .find_map(|(i, (pts, badge, height))| {
                let inside = |ids: [usize; 4]| {
                    let mut signs = [false; 2];
                    for k in 0..4 {
                        let (ax, ay) = pts[ids[k]];
                        let (bx, by) = pts[ids[(k + 1) % 4]];
                        let cross = (bx - ax) * (y - ay) - (by - ay) * (x - ax);
                        if cross.abs() > 0.001 {
                            signs[(cross > 0.) as usize] = true;
                        }
                    }
                    signs[0] != signs[1]
                };
                let hit = (x - badge.0).hypot(y - badge.1) < 19.
                    || [
                        [0, 1, 3, 2],
                        [4, 5, 7, 6],
                        [1, 5, 7, 3],
                        [0, 4, 6, 2],
                        [2, 3, 7, 6],
                        [0, 1, 5, 4],
                    ]
                    .into_iter()
                    .any(inside);
                hit.then_some((i, *height))
            })
    }
}

fn fallback(p: &Pen, f: Projection, list: &[Tower], s: &Scene, sun: Sun, ghost: bool) {
    let color = |i| {
        if ghost {
            "#66748455"
        } else if i == 0 {
            "#385c82"
        } else {
            "#94adc2"
        }
    };
    let win = if exposure(s, sun) == Cause::Direct {
        "#ffcb1f"
    } else {
        "#409eff"
    };
    let mid = f.w;
    let base = f.h * 0.77;
    let k = ((mid - 38.) / (f.span + DEPTH))
        .min((base - 84.) / f.span)
        .max(0.05);
    if !ghost {
        line(p, (mid, 54.), (mid, base + 5.), "#acc2d2", 1.);
        line(p, (mid + 10., base), (2. * mid - 15., base), "#7891aa", 1.);
        label(p, mid / 2., 62., "평면 · 창 앞 ↓", "#405a72");
        label(p, mid * 1.5, 62., "단면 · 앞동 거리", "#405a72");
    }
    let origin = mid + 16. + k * DEPTH;
    for (i, t) in list.iter().enumerate() {
        let pts = t.corners().map(|v| f.project(v));
        path(p, &[pts[0], pts[1], pts[5], pts[4]], color(i));
        let x = origin + dot(t.base, t.out) * k;
        p.set_fill_style_str(color(i));
        p.fill_rect(x, base - t.h * k, k * DEPTH, k * t.h);
        if i > 0 {
            label(
                p,
                x + 4.5 * k,
                base - k * t.h - 9.,
                &format!("#{i}"),
                "#44576b",
            );
        }
    }
    if !ghost {
        line(
            p,
            f.project([-s.width / 2., 0., 0.]),
            f.project([s.width / 2., 0., 0.]),
            win,
            5.,
        );
        let y = base - k * s.eye();
        line(p, (origin, y - 4.), (origin, y + 4.), win, 5.);
        if sun.alt > 0. {
            let d = sun.direction(s.az);
            line(
                p,
                f.project([0.; 3]),
                f.project(add([0.; 3], d, f.span * 0.4)),
                "#f29920",
                2.,
            );
            let len = (2. * mid - origin - 15.)
                .min((y - 66.) / sun.alt.to_radians().tan())
                .max(0.);
            line(
                p,
                (origin, y),
                (origin + len, y - len * sun.alt.to_radians().tan()),
                "#f29920",
                2.,
            );
        }
    }
}

pub fn paint(app: &App, sun_now: Sun) -> HitMap {
    let s = &app.scene;
    let overlay: HtmlCanvasElement = get("overlay");
    let gl: HtmlCanvasElement = get("gl");
    let (w, h) = (
        overlay.client_width().max(1) as f64,
        overlay.client_height().max(1) as f64,
    );
    let ratio = window().device_pixel_ratio().clamp(1.5, 2.);
    for c in [&overlay, &gl] {
        let (a, b) = ((w * ratio) as u32, (h * ratio) as u32);
        if c.width() != a || c.height() != b {
            c.set_width(a);
            c.set_height(b);
        }
    }
    let p = pen(&overlay);
    let _ = p.set_transform(ratio, 0., 0., ratio, 0., 0.);
    p.clear_rect(0., 0., w, h);
    let list = towers(s, 0.);
    let old = app
        .pin
        .as_ref()
        .map(|a| towers(a, a.az - s.az))
        .unwrap_or_default();
    // Preserve a common scale even when the currently selected floor is much lower.
    let bounds: Vec<_> = list.iter().chain(&old).copied().collect();
    let mut f = Projection::fit(&app.camera, &bounds, s, sun_now, w, h);
    if let Some(renderer) = &app.renderer {
        renderer.draw(f, &list, &old, s, sun_now);
        if app.camera.view == View::Perspective {
            arc(&p, f, s, app.day(), &app.report, app.time);
        }
        compass(&p, f, s);
    } else {
        f = Projection::fit(
            &Camera {
                view: View::Top,
                ..Camera::default()
            },
            &bounds,
            &Scene::default(),
            sun_now,
            w / 2.,
            h,
        );
        f.scale *= if h < 320. { 0.68 } else { 0.85 } * app.camera.zoom;
        if !old.is_empty() {
            fallback(&p, f, &old, s, sun_now, true);
        }
        fallback(&p, f, &list, s, sun_now, false);
    }
    let mut hits = HitMap {
        frame: f,
        areas: vec![],
    };
    for (i, t) in list.iter().enumerate() {
        let (x, y) = f.project(t.point(0., t.h, DEPTH / 2.));
        let min_y = if app.renderer.is_none() { 88. } else { 60. };
        let y = (y - 17.).max(min_y);
        let text = if i == 0 {
            format!("우리 집 · {}층", s.floor)
        } else {
            format!("#{i}")
        };
        let width = if i == 0 { 87. } else { 34. };
        let col = if i == 0 { "#1e405c" } else { "#536c85" };
        if i > 0 {
            hits.areas
                .push((t.corners().map(|v| f.project(v)), (x, y), t.center()[1]));
        }
        p.begin_path();
        p.set_fill_style_str(col);
        let _ = p.round_rect_with_f64(x - width / 2., y - 11., width, 22., 7.);
        p.fill();
        label(&p, x, y, &text, "white");
    }
    hits
}
