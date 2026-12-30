//! KST daylight model. Distances in metres, bearings clockwise from north.
use std::f64::consts::TAU;

#[cfg(test)]
mod tests;

pub const WINTER: u16 = 355;
pub const DEPTH: f64 = 9.;
pub const CITIES: [(f64, f64); 5] = [
    (37.5665, 126.978),
    (35.1796, 129.0756),
    (36.3504, 127.3845),
    (35.1595, 126.8526),
    (33.4996, 126.5312),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Building {
    pub distance: f64,
    pub height: f64,
    pub width: f64,
    pub offset: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub lat: f64,
    pub lon: f64,
    pub floor: u8,
    pub storey: f64,
    pub az: f64,
    pub width: f64,
    pub height: f64,
    pub blocks: Vec<Building>,
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            lat: CITIES[0].0,
            lon: CITIES[0].1,
            floor: 7,
            storey: 3.,
            az: 180.,
            width: 4.,
            height: 2.,
            blocks: vec![],
        }
    }
}

fn bound(x: f64, min: f64, max: f64) -> f64 {
    if x.is_finite() {
        x.clamp(min, max)
    } else {
        min
    }
}
impl Scene {
    pub fn normalize(&mut self) {
        self.lat = bound(self.lat, 20., 50.);
        self.lon = bound(self.lon, 110., 150.);
        self.floor = self.floor.clamp(1, 80);
        self.storey = bound(self.storey, 2., 6.);
        self.az = bound(self.az, 0., 360.);
        self.width = bound(self.width, 0.5, 12.);
        self.height = bound(self.height, 0.5, self.storey);
        self.blocks.truncate(3);
        for b in &mut self.blocks {
            b.distance = bound(b.distance, 5., 200.);
            b.width = bound(b.width, 2., 200.);
            b.height = bound(b.height, 1., 300.);
            b.offset = bound(b.offset, -85., 85.);
        }
    }
    pub fn eye(&self) -> f64 {
        self.floor.saturating_sub(1) as f64 * self.storey
            + (self.storey - self.height).min(0.7)
            + self.height / 2.
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Sun {
    pub az: f64,
    pub alt: f64,
}
impl Sun {
    // Window coordinates: x across facade, y up, z out of the window.
    pub fn direction(self, az: f64) -> [f64; 3] {
        let (s, c) = (self.az - az).to_radians().sin_cos();
        let (h, r) = self.alt.to_radians().sin_cos();
        [-s * r, h, c * r]
    }
}
struct Orbit {
    lat: f64,
    dec: f64,
    noon: f64,
}
impl Orbit {
    fn new(s: &Scene, day: u16) -> Self {
        // NOAA fractional year evaluated at local noon, on a 365-day calendar.
        let g = TAU * (day.clamp(1, 365) - 1) as f64 / 365.;
        let (s1, c1) = g.sin_cos();
        let (s2, c2) = (2. * g).sin_cos();
        let (s3, c3) = (3. * g).sin_cos();
        let eot =
            229.18 * (0.000075 + 0.001868 * c1 - 0.032077 * s1 - 0.014615 * c2 - 0.040849 * s2);
        let dec = 0.006918 - 0.399912 * c1 + 0.070257 * s1 - 0.006758 * c2 + 0.000907 * s2
            - 0.002697 * c3
            + 0.00148 * s3;
        Self {
            lat: bound(s.lat, 20., 50.).to_radians(),
            dec,
            noon: 720. + 4. * (135. - bound(s.lon, 110., 150.)) - eot,
        }
    }
    fn at(&self, t: f64) -> Sun {
        let (sh, ch) = ((t - self.noon) / 4.).to_radians().sin_cos();
        let (sl, cl) = self.lat.sin_cos();
        let (sd, cd) = self.dec.sin_cos();
        Sun {
            alt: (sl * sd + cl * cd * ch).clamp(-1., 1.).asin().to_degrees(),
            az: (180. + sh.atan2(ch * sl - self.dec.tan() * cl).to_degrees()).rem_euclid(360.),
        }
    }
}
pub fn sun(s: &Scene, day: u16, t: f64) -> Sun {
    Orbit::new(s, day).at(bound(t, 0., 1440.))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Horizon,
    Angle,
    Block(usize),
    Direct,
}
impl Cause {
    pub fn label(self) -> String {
        match self {
            Self::Horizon => "지평선 아래".into(),
            Self::Angle => "창 각도".into(),
            Self::Block(i) => format!("앞동 #{}", i + 1),
            Self::Direct => "직사광".into(),
        }
    }
}

// Intersect the ray with a finite oriented box using slab intervals.
impl Building {
    fn hit(&self, x: f64, y: f64, d: [f64; 3]) -> Option<f64> {
        let (s, c) = self.offset.to_radians().sin_cos();
        let mut lo: f64 = 0.;
        let mut hi = f64::INFINITY;
        for (p, v, half) in [
            (x * c, d[0] * c + d[2] * s, self.width / 2.),
            (
                -x * s - self.distance - DEPTH / 2.,
                -d[0] * s + d[2] * c,
                DEPTH / 2.,
            ),
            (y - self.height / 2., d[1], self.height / 2.),
        ] {
            if v.abs() < 1e-9 {
                if p.abs() > half {
                    return None;
                }
            } else {
                let a = (-half - p) / v;
                let b = (half - p) / v;
                lo = lo.max(a.min(b));
                hi = hi.min(a.max(b));
            }
            if lo > hi {
                return None;
            }
        }
        Some(lo)
    }
}

pub fn exposure(s: &Scene, sun: Sun) -> Cause {
    if sun.alt <= 0. {
        return Cause::Horizon;
    }
    let d = sun.direction(s.az);
    if d[2] <= 1e-9 {
        return Cause::Angle;
    }
    let mut counts = [0; 3];
    let mut lit = 0;
    for i in -1..=1 {
        for j in -1..=1 {
            let x = i as f64 * s.width / 3.;
            let y = s.eye() + j as f64 * s.height / 3.;
            let first = s
                .blocks
                .iter()
                .take(3)
                .enumerate()
                .filter_map(|(k, b)| Some((k, b.hit(x, y, d)?)))
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((k, _)) = first {
                counts[k] += 1;
            } else {
                lit += 1;
            }
        }
    }
    if lit >= 5 {
        Cause::Direct
    } else {
        Cause::Block((0..3).max_by_key(|&k| counts[k]).unwrap_or(0))
    }
}

#[derive(Default, Clone)]
pub struct Report {
    pub transit_alt: f64,
    pub rise: u16,
    pub set: u16,
    pub continuous: u16,
    pub total: u16,
    pub intervals: Vec<(u16, u16)>,
    pub hourly: Vec<Cause>,
}
impl Report {
    pub fn passes(&self) -> bool {
        self.continuous >= 120 || self.total >= 240
    }
    pub fn verdict(&self) -> &'static str {
        if !self.passes() {
            "해가 부족해요"
        } else if self.continuous >= 150 || self.total >= 270 {
            "해 잘 들어요"
        } else {
            "아슬아슬"
        }
    }
    pub fn full(&self) -> u16 {
        self.intervals.iter().map(|(a, b)| b - a).sum()
    }
    fn record(&mut self, a: u16, b: u16) {
        self.intervals.push((a, b));
        self.continuous = self.continuous.max(b.min(900).saturating_sub(a.max(540)));
        self.total += b.min(960).saturating_sub(a.max(480));
    }
}
pub fn simulate(s: &Scene, day: u16) -> Report {
    let mut s = s.clone();
    s.normalize();
    let orbit = Orbit::new(&s, day);
    let ha = ((-0.833_f64.to_radians().sin() - orbit.lat.sin() * orbit.dec.sin())
        / (orbit.lat.cos() * orbit.dec.cos()))
    .clamp(-1., 1.)
    .acos()
    .to_degrees()
        * 4.;
    let mut r = Report {
        rise: (orbit.noon - ha).round() as u16,
        set: (orbit.noon + ha).round() as u16,
        transit_alt: orbit.at(orbit.noon).alt,
        ..Report::default()
    };
    let mut start = None;
    for t in 0..1440 {
        let alt = orbit.at(t as f64);
        if t % 60 == 0 {
            r.hourly.push(exposure(&s, alt));
        }
        if exposure(&s, alt) == Cause::Direct {
            start.get_or_insert(t);
        } else if let Some(a) = start.take() {
            r.record(a, t);
        }
    }
    if let Some(a) = start {
        r.record(a, 1440);
    }
    r
}

/// Only offer a floor actually simulated, improving the reference period.
/// Skip identical blocked floors by binary search (raising all samples is monotonic).
pub fn mitigation(s: &Scene, r: &Report) -> Option<(u8, Report)> {
    if s.floor >= 80 || s.blocks.is_empty() || r.total == 480 {
        return None;
    }
    let mut trial = s.clone();
    trial.floor = 80;
    let best = simulate(&trial, WINTER);
    if best.total <= r.total {
        return None;
    }
    let target = if r.passes() {
        (r.total + 30).min(best.total)
    } else {
        best.total
    };
    let qualifies = |test: &Report| {
        if !r.passes() && best.passes() {
            test.passes()
        } else {
            test.total >= target
        }
    };
    let (mut low, mut high) = (s.floor + 1, 80);
    while low < high {
        trial.floor = (low + high) / 2;
        if qualifies(&simulate(&trial, WINTER)) {
            high = trial.floor;
        } else {
            low = trial.floor + 1;
        }
    }
    trial.floor = low;
    Some((low, simulate(&trial, WINTER)))
}

/// Numeric, versioned fragment. Parse strictly before replacing the active model.
#[derive(Debug, PartialEq)]
pub struct Snapshot {
    pub scene: Scene,
    pub pin: Option<Scene>,
    pub date: u8,
    pub time: u16,
}
impl Snapshot {
    pub fn encode(&self) -> String {
        fn fields(s: &Scene) -> String {
            let mut v = format!(
                "{},{},{},{},{},{},{}",
                s.lat, s.lon, s.floor, s.storey, s.az, s.width, s.height
            );
            for b in &s.blocks {
                v.push_str(&format!(
                    ",{},{},{},{}",
                    b.distance, b.height, b.width, b.offset
                ));
            }
            v
        }
        format!(
            "#v1;{};{};{};{}",
            self.date,
            self.time,
            fields(&self.scene),
            self.pin.as_ref().map(fields).unwrap_or_default()
        )
    }
    pub fn decode(hash: &str) -> Option<Self> {
        fn parse(t: &str) -> Option<Scene> {
            let mut v = t.split(',');
            let mut s = Scene {
                lat: v.next()?.parse().ok()?,
                lon: v.next()?.parse().ok()?,
                floor: v.next()?.parse().ok()?,
                storey: v.next()?.parse().ok()?,
                az: v.next()?.parse().ok()?,
                width: v.next()?.parse().ok()?,
                height: v.next()?.parse().ok()?,
                blocks: vec![],
            };
            while let Some(d) = v.next() {
                s.blocks.push(Building {
                    distance: d.parse().ok()?,
                    height: v.next()?.parse().ok()?,
                    width: v.next()?.parse().ok()?,
                    offset: v.next()?.parse().ok()?,
                });
            }
            let mut clean = s.clone();
            clean.normalize();
            (s == clean).then_some(s)
        }
        if hash.len() > 1024 {
            return None;
        }
        let mut parts = hash.split(';');
        if parts.next()? != "#v1" {
            return None;
        }
        let date = parts.next()?.parse().ok()?;
        let time = parts.next()?.parse().ok()?;
        let scene = parse(parts.next()?)?;
        let pin = match parts.next()? {
            "" => None,
            t => Some(parse(t)?),
        };
        (parts.next().is_none() && date < 4 && time < 1440).then_some(Self {
            date,
            time,
            scene,
            pin,
        })
    }
}
