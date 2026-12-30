use js_sys::Date;
use std::{cell::RefCell, rc::Rc};
use sun_fit::*;
use wasm_bindgen::{prelude::*, JsCast};
use web_sys::{
    CanvasRenderingContext2d, Event, HtmlCanvasElement, HtmlElement, HtmlInputElement,
    HtmlSelectElement, PointerEvent, WheelEvent, Window,
};
mod render;
use render::{Camera, HitMap, Renderer, View};

fn window() -> Window {
    web_sys::window().unwrap()
}
fn get<T: JsCast>(id: &str) -> T {
    window()
        .document()
        .unwrap()
        .get_element_by_id(id)
        .unwrap()
        .unchecked_into()
}
fn el(id: &str) -> HtmlElement {
    get(id)
}
fn put(id: &str, value: &str) {
    el(id).set_text_content(Some(value));
}
fn input(id: &str) -> HtmlInputElement {
    get(id)
}
fn active(id: &str, on: bool) {
    let node = el(id);
    node.set_class_name(if on { "active" } else { "" });
    let _ = node.set_attribute("aria-pressed", if on { "true" } else { "false" });
}
fn pen(canvas: &HtmlCanvasElement) -> CanvasRenderingContext2d {
    canvas.get_context("2d").unwrap().unwrap().unchecked_into()
}
fn clock(t: u16) -> String {
    format!("{:02}:{:02}", t / 60, t % 60)
}
fn duration(t: u16) -> String {
    match (t / 60, t % 60) {
        (0, m) => format!("{m}분"),
        (h, 0) => format!("{h}시간"),
        (h, m) => format!("{h}시간 {m}분"),
    }
}
fn notify(msg: &str) {
    put("status", msg);
    let clear = Closure::once_into_js(|| put("status", ""));
    let _ =
        window().set_timeout_with_callback_and_timeout_and_arguments_0(clear.unchecked_ref(), 2600);
}
fn snapshot() -> Snapshot {
    let mut scene = Scene::default();
    scene.blocks.push(Building {
        distance: 32.,
        height: 37.,
        width: 25.,
        offset: 16.,
    });
    Snapshot {
        scene,
        date: 0,
        time: 750,
        pin: None,
    }
}
fn restore() -> Snapshot {
    let hash = window().location().hash().unwrap_or_default();
    Snapshot::decode(&hash).unwrap_or_else(|| {
        if !hash.is_empty() {
            notify("공유 주소가 올바르지 않아 기본값을 표시해요.");
        }
        snapshot()
    })
}
struct Drag {
    x: f64,
    y: f64,
    yaw: f64,
    pitch: f64,
    block: Option<(usize, f64, Building)>,
    frame: render::Projection,
}
struct App {
    scene: Scene,
    pin: Option<Scene>,
    date: u8,
    today: u16,
    time: u16,
    report: Report,
    camera: Camera,
    renderer: Option<Renderer>,
    hits: HitMap,
    drag: Option<Drag>,
    playing: bool,
}
impl App {
    fn day(&self) -> u16 {
        [WINTER, 80, 172, self.today][self.date as usize]
    }
    fn load(&mut self, snap: Snapshot) {
        self.scene = snap.scene;
        self.pin = snap.pin;
        self.date = snap.date;
        self.time = snap.time;
        self.camera = Camera::default();
        self.play(false);
        let idx = CITIES
            .iter()
            .position(|c| *c == (self.scene.lat, self.scene.lon))
            .unwrap_or(5);
        get::<HtmlSelectElement>("city").set_selected_index(idx as i32);
        el("coords").set_hidden(idx != 5);
        self.build_blocks();
        self.refresh(true);
    }
    fn build_blocks(&self) {
        let mut html = String::new();
        for i in 0..self.scene.blocks.len() {
            html.push_str(&format!(r#"<div class="block"><h3><b>#{} </b> 앞동 <button class="remove" id="remove{i}">삭제 ×</button></h3>"#,i+1));
            for (j, (key, title, unit, min, max)) in [
                ("distance", "거리", "m", 5, 200),
                ("bh", "높이", "m", 1, 300),
                ("bw", "너비", "m", 2, 200),
                ("offset", "방위각 차", "°", -85, 85),
            ]
            .iter()
            .enumerate()
            {
                if j % 2 == 0 {
                    html.push_str(r#"<div class="pair">"#);
                }
                html.push_str(&format!(r#"<label>{title}<span class="field"><input id="{key}{i}" type="number" min="{min}" max="{max}" step="any" inputmode="decimal"><i>{unit}</i></span></label>"#));
                if j % 2 == 1 {
                    html.push_str("</div>");
                }
            }
            html.push_str("</div>");
        }
        el("blocks").set_inner_html(&html);
        put("count", &format!("{} / 3", self.scene.blocks.len()));
        if self.scene.blocks.len() == 3 {
            let _ = el("add").set_attribute("disabled", "");
        } else {
            let _ = el("add").remove_attribute("disabled");
        }
    }
    fn fields(&self) {
        let s = &self.scene;
        for (k, v) in [
            ("lat", s.lat),
            ("lon", s.lon),
            ("floor", s.floor as f64),
            ("storey", s.storey),
            ("az", s.az),
            ("width", s.width),
            ("height", s.height),
        ] {
            input(k).set_value_as_number(v);
        }
        input("height").set_max(&s.storey.to_string());
        for (i, b) in s.blocks.iter().enumerate() {
            for (k, v) in [
                ("distance", b.distance),
                ("bh", b.height),
                ("bw", b.width),
                ("offset", b.offset),
            ] {
                input(&format!("{k}{i}")).set_value_as_number(v);
            }
        }
    }
    fn edit(&mut self, id: &str, commit: bool) {
        if id == "time" {
            self.time = input("time").value_as_number() as u16;
            self.play(false);
            self.draw();
            return;
        }
        let s = &mut self.scene;
        if id == "city" {
            let k = get::<HtmlSelectElement>("city").selected_index() as usize;
            if let Some(&(lat, lon)) = CITIES.get(k) {
                s.lat = lat;
                s.lon = lon;
            }
            el("coords").set_hidden(k != 5);
        } else {
            let v = input(id).value_as_number();
            if !v.is_finite() {
                if commit {
                    self.fields();
                }
                return;
            }
            match id {
                "lat" => s.lat = v,
                "lon" => s.lon = v,
                "floor" => s.floor = v.round() as u8,
                "storey" => s.storey = v,
                "az" | "compass" => s.az = v,
                "width" => s.width = v,
                "height" => s.height = v,
                _ => {
                    for (i, b) in s.blocks.iter_mut().enumerate() {
                        if id == format!("distance{i}") {
                            b.distance = v;
                        }
                        if id == format!("bh{i}") {
                            b.height = v;
                        }
                        if id == format!("bw{i}") {
                            b.width = v;
                        }
                        if id == format!("offset{i}") {
                            b.offset = v;
                        }
                    }
                }
            }
        }
        self.refresh(commit || id == "city" || id == "compass");
    }
    fn refresh(&mut self, fields: bool) {
        self.scene.normalize();
        if fields {
            self.fields();
        }
        let s = &self.scene;
        input("compass").set_value_as_number(s.az);
        put(
            "bearing",
            [
                "북향",
                "북동향",
                "동향",
                "남동향",
                "남향",
                "남서향",
                "서향",
                "북서향",
            ][((s.az + 22.5) / 45.) as usize % 8],
        );
        for i in 0..4 {
            active(&format!("date{i}"), self.date == i);
        }
        put(
            "selected",
            ["동지 · 12.21", "춘분 · 03.21", "하지 · 06.21", "오늘"][self.date as usize],
        );
        let winter = simulate(s, WINTER);
        let r = &winter;
        put("verdict", r.verdict());
        el("assessment").set_class_name(if r.passes() { "panel" } else { "panel low" });
        put(
            "reason",
            &format!(
                "연속 {} · 누적 {} · {}",
                duration(r.continuous),
                duration(r.total),
                if r.passes() {
                    "기준 충족"
                } else {
                    "기준 미달"
                }
            ),
        );
        let tip = match mitigation(s, r) {
            Some((floor, trial)) => format!(
                "{floor}층으로 올리면 누적 {} (+{}분)",
                duration(trial.total),
                trial.total - r.total
            ),
            None if r.total == 480 => "8시간 모두 햇빛이 들어와요. 더 늘릴 시간이 없어요.".into(),
            None => "현재 조건에서 층수로 개선할 방법을 찾지 못했어요.".into(),
        };
        put("tip", &tip);
        active("pin", self.pin.is_some());
        put(
            "pinText",
            if self.pin.is_some() {
                "A 해제"
            } else {
                "A 고정"
            },
        );
        el("comparison").set_hidden(self.pin.is_none());
        if let Some(a) = &self.pin {
            let old = simulate(a, WINTER);
            let mut rows = String::new();
            for (name, l, r) in [
                (
                    "층 / 방향",
                    format!("{}층 / {}°", a.floor, a.az),
                    format!("{}층 / {}°", s.floor, s.az),
                ),
                ("연속", duration(old.continuous), duration(r.continuous)),
                ("누적", duration(old.total), duration(r.total)),
            ] {
                rows.push_str(&format!("<tr><td>{name}</td><td>{l}</td><td>{r}</td></tr>"));
            }
            el("compareRows").set_inner_html(&rows);
        }
        self.report = if self.date == 0 {
            winter
        } else {
            simulate(s, self.day())
        };
        let r = &self.report;
        put("riseValue", &clock(r.rise));
        put("setValue", &clock(r.set));
        put("sunValue", &format!("{:.1}°", r.transit_alt));
        put("continuous", &duration(r.continuous));
        put("total", &duration(r.total));
        put("full", &format!("하루 {}", duration(r.full())));
        let intervals = r
            .intervals
            .iter()
            .map(|&(a, b)| format!("<span>{} – {}</span>", clock(a), clock(b)))
            .collect::<String>();
        el("intervals").set_inner_html(if intervals.is_empty() {
            "없음"
        } else {
            &intervals
        });
        let h = el("hourly");
        let scroll = h.scroll_top();
        let rows = r.hourly.iter().enumerate().map(|(i, cause)| {
            let alt = sun(s, self.day(), (i * 60) as f64).alt;
            let class = if *cause == Cause::Direct { "lit" } else { "" };
            format!(
                r#"<button id="hour{i}">{i:02}:00<span>{alt:.1}°</span><span class="dot {class}">{}</span></button>"#,
                cause.label()
            )
        }).collect::<String>();
        h.set_inner_html(&rows);
        h.set_scroll_top(scroll);
        let bands: HtmlCanvasElement = get("bands");
        bands.set_width(1440);
        bands.set_height(10);
        let p = pen(&bands);
        p.set_fill_style_str("#cbd7e3");
        p.fill_rect(0., 0., 1440., 10.);
        p.set_fill_style_str("#ffdf9c");
        p.fill_rect(r.rise.into(), 0., (r.set - r.rise).into(), 10.);
        p.set_fill_style_str("#ff9d17");
        for &(a, b) in &r.intervals {
            p.fill_rect(a.into(), 0., (b - a).into(), 10.);
        }
        self.draw();
    }
    fn draw(&mut self) {
        let now = sun(&self.scene, self.day(), self.time.into());
        self.hits = render::paint(self, now);
        let cause = exposure(&self.scene, now);
        put("beam", &cause.label());
        el("beam").set_class_name(if cause == Cause::Direct { "lit" } else { "" });
        put(
            "position",
            &format!("고도 {:.1}°  ·  방위 {:.0}°", now.alt, now.az),
        );
        put("clock", &clock(self.time));
        input("time").set_value_as_number(self.time.into());
        for (id, view) in [
            ("perspective", View::Perspective),
            ("top", View::Top),
            ("sun", View::Sun),
        ] {
            active(id, self.camera.view == view);
        }
        for i in 0..24 {
            el(&format!("hour{i}")).set_class_name(if self.time / 60 == i { "active" } else { "" });
        }
    }
    fn play(&mut self, on: bool) {
        self.playing = on;
        el("play").set_class_name(if on { "dark running" } else { "dark" });
        let _ = el("play").set_attribute("aria-label", if on { "일시정지" } else { "재생" });
    }
    fn share(&self) {
        let hash = Snapshot {
            scene: self.scene.clone(),
            pin: self.pin.clone(),
            date: self.date,
            time: self.time,
        }
        .encode();
        let _ = window()
            .history()
            .unwrap()
            .replace_state_with_url(&JsValue::NULL, "", Some(&hash));
        let nav = window().navigator();
        if window().is_secure_context() && !nav.clipboard().is_undefined() {
            let promise = nav
                .clipboard()
                .write_text(&window().location().href().unwrap_or_default());
            let ok = Closure::once_into_js(|_: JsValue| notify("공유 링크를 복사했어요."));
            let err =
                Closure::once_into_js(|_: JsValue| notify("주소창에서 공유 링크를 복사해 주세요."));
            let then = js_sys::Reflect::get(&promise, &"then".into())
                .unwrap()
                .unchecked_into::<js_sys::Function>();
            let _ = then.call2(&promise, &ok, &err);
        } else {
            notify("주소창에서 공유 링크를 복사해 주세요.");
        }
    }
    fn csv(&self) {
        let mut data = String::from(
            "\u{feff}일차,KST,고도(도),방위각(도),일조 상태,연속(분 09-15),누적(분 08-16)\r\n",
        );
        for t in 0..1440 {
            let pos = sun(&self.scene, self.day(), t.into());
            data.push_str(&format!(
                "{},{},{:.2},{:.2},{},{},{}\r\n",
                self.day(),
                clock(t),
                pos.alt,
                pos.az,
                exposure(&self.scene, pos).label(),
                self.report.continuous,
                self.report.total
            ));
        }
        let parts = js_sys::Array::new();
        parts.push(&data.into());
        if let Ok(blob) = web_sys::Blob::new_with_str_sequence(&parts) {
            if let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) {
                let a = window()
                    .document()
                    .unwrap()
                    .create_element("a")
                    .unwrap()
                    .unchecked_into::<web_sys::HtmlAnchorElement>();
                a.set_href(&url);
                a.set_download("sun-fit.csv");
                a.click();
                let _ = web_sys::Url::revoke_object_url(&url);
            }
        }
    }
    fn zoom(&mut self, factor: f64) {
        self.camera.zoom = (self.camera.zoom * factor).clamp(0.35, 4.);
        self.draw();
    }
    fn click(&mut self, id: &str) {
        match id {
            "reset" => {
                let _ = window().history().unwrap().replace_state_with_url(
                    &JsValue::NULL,
                    "",
                    Some(&window().location().pathname().unwrap_or_default()),
                );
                self.load(snapshot());
            }
            "settings" | "close" | "backdrop" => {
                let open = id == "settings";
                el("inputs").set_class_name(if open { "panel open" } else { "panel" });
                el("backdrop").set_hidden(!open);
            }
            "play" => self.play(!self.playing),
            "pin" => {
                self.pin = if self.pin.is_some() {
                    None
                } else {
                    Some(self.scene.clone())
                };
                self.refresh(true);
            }
            "share" => self.share(),
            "csv" => self.csv(),
            "plus" => self.zoom(1.2),
            "minus" => self.zoom(1. / 1.2),
            "perspective" | "top" | "sun" => {
                self.camera.view = match id {
                    "top" => View::Top,
                    "sun" => View::Sun,
                    _ => View::Perspective,
                };
                self.draw();
            }
            "add" if self.scene.blocks.len() < 3 => {
                let n = self.scene.blocks.len();
                self.scene.blocks.push(Building {
                    distance: 35.,
                    height: 32.,
                    width: 20.,
                    offset: [0., -32., 55.][n],
                });
                self.build_blocks();
                self.refresh(true);
                el("inputs").set_scroll_top(el("inputs").scroll_height());
            }
            _ if id.starts_with("remove") => {
                if let Ok(i) = id[6..].parse::<usize>() {
                    self.scene.blocks.remove(i);
                    self.build_blocks();
                    self.refresh(true);
                }
            }
            _ if id.starts_with("date") => {
                if let Ok(i) = id[4..].parse() {
                    self.date = i;
                    self.refresh(true);
                }
            }
            _ if id.starts_with("hour") => {
                if let Ok(i) = id[4..].parse::<u16>() {
                    self.time = i * 60;
                    self.play(false);
                    self.draw();
                }
            }
            _ => {}
        }
    }
    fn pointer(&mut self, e: &PointerEvent) {
        let rect = el("overlay").get_bounding_client_rect();
        let x = e.client_x() as f64 - rect.left();
        let y = e.client_y() as f64 - rect.top();
        match e.type_().as_str() {
            "pointerdown" => {
                let _ = el("overlay").set_pointer_capture(e.pointer_id());
                self.drag = Some(Drag {
                    x,
                    y,
                    yaw: self.camera.yaw,
                    pitch: self.camera.pitch,
                    frame: self.hits.frame,
                    block: self
                        .hits
                        .pick(x, y)
                        .map(|(i, h)| (i, h, self.scene.blocks[i])),
                });
            }
            "pointermove" => {
                if let Some(d) = &self.drag {
                    if let Some((i, h, b)) = d.block {
                        let a = d.frame.ground(d.x, d.y, h);
                        let z = d.frame.ground(x, y, h);
                        let (sin, cos) = b.offset.to_radians().sin_cos();
                        let dx = z[0] - a[0] - sin * (b.distance + DEPTH / 2.);
                        let dz = z[2] - a[2] + cos * (b.distance + DEPTH / 2.);
                        let block = &mut self.scene.blocks[i];
                        block.distance = ((dx.hypot(dz) - DEPTH / 2.) * 10.).round() / 10.;
                        block.offset = (-dx).atan2(dz).to_degrees().round();
                        self.refresh(true);
                    } else if self.camera.view == View::Perspective {
                        self.camera.yaw = d.yaw - (x - d.x) * 0.45;
                        self.camera.pitch = (d.pitch + (y - d.y) * 0.4).clamp(8., 85.);
                        self.draw();
                    }
                }
            }
            _ => self.drag = None,
        }
    }
}

pub fn start() {
    put("status", "");
    let now = Date::new(&JsValue::from_f64(Date::now() + 9. * 3_600_000.));
    let today = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334]
        [now.get_utc_month() as usize]
        + now.get_utc_date() as u16;
    let renderer = Renderer::new(&get("gl"));
    el("fallback").set_hidden(renderer.is_some());
    el("gl").set_hidden(renderer.is_none());
    el("views").set_hidden(renderer.is_none());
    let app = Rc::new(RefCell::new(App {
        today,
        scene: Scene::default(),
        pin: None,
        date: 0,
        time: 0,
        report: Report::default(),
        camera: Camera::default(),
        renderer,
        hits: HitMap::default(),
        playing: false,
        drag: None,
    }));
    app.borrow_mut().load(restore());
    el("hourly").set_scroll_top(el("hour8").offset_height() * 7);
    for kind in [
        "click",
        "input",
        "change",
        "pointerdown",
        "pointermove",
        "pointerup",
        "pointercancel",
        "wheel",
        "resize",
        "hashchange",
        "webglcontextlost",
    ] {
        let state = app.clone();
        let cb = Closure::<dyn FnMut(Event)>::new(move |evt: Event| {
            let Ok(mut a) = state.try_borrow_mut() else {
                return;
            };
            match kind {
                "resize" => a.draw(),
                "hashchange" => a.load(restore()),
                "webglcontextlost" => {
                    a.renderer = None;
                    el("gl").set_hidden(true);
                    el("views").set_hidden(true);
                    el("fallback").set_hidden(false);
                    a.draw();
                }
                "wheel" => {
                    evt.prevent_default();
                    a.zoom(if evt.unchecked_ref::<WheelEvent>().delta_y() < 0. {
                        1.1
                    } else {
                        1. / 1.1
                    });
                }
                "input" | "change" => {
                    if let Some(node) = evt.target() {
                        a.edit(
                            &node.unchecked_into::<web_sys::Element>().id(),
                            kind == "change",
                        );
                    }
                }
                "click" => {
                    if let Some(node) = evt.target() {
                        if let Ok(Some(button)) = node
                            .unchecked_into::<web_sys::Element>()
                            .closest("button,#backdrop")
                        {
                            a.click(&button.id());
                        }
                    }
                }
                _ => a.pointer(evt.unchecked_ref()),
            }
        });
        let target: web_sys::EventTarget = match kind {
            "wheel" | "pointerdown" | "pointermove" | "pointerup" | "pointercancel" => {
                el("overlay").into()
            }
            "webglcontextlost" => el("gl").into(),
            _ => window().into(),
        };
        target
            .add_event_listener_with_callback(kind, cb.as_ref().unchecked_ref())
            .unwrap();
        cb.forget();
    }
    let tick = Closure::<dyn FnMut()>::new(move || {
        let mut a = app.borrow_mut();
        if a.playing {
            a.time = (a.time + 5) % 1440;
            a.draw();
        }
    });
    let _ = window()
        .set_interval_with_callback_and_timeout_and_arguments_0(tick.as_ref().unchecked_ref(), 100);
    tick.forget();
}
