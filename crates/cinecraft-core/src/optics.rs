//! Центральная запись и проекция точки камеры без отсечения.
//! Контракт и оценки ошибок см. в specs/003-virtual-camera/optics.md.
mod exact;

pub const SENSORS: [(&str, [f64; 2]); 5] = [
    ("full_frame", [36., 24.]),
    ("super_35", [24.89, 18.66]),
    ("aps_c", [23.6, 15.7]),
    ("micro_four_thirds", [17.3, 13.]),
    ("super_16", [12.52, 7.41]),
];
pub const LENSES: [u16; 22] = [
    8, 12, 14, 16, 18, 20, 24, 28, 32, 35, 40, 50, 65, 75, 85, 100, 135, 150, 200, 300, 400, 600,
];
pub const FORMATS: [(&str, [u32; 2]); 7] = [
    ("wide", [16, 9]),
    ("classic", [4, 3]),
    ("square", [1, 1]),
    ("portrait", [9, 16]),
    ("flat", [37, 20]),
    ("scope", [239, 100]),
    ("two", [2, 1]),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    Sensor,
    Recording,
    Focal,
    Ratio,
    Size,
    Mismatch,
    NonFinitePoint,
}

pub fn valid_size([x, y]: [u32; 2]) -> bool {
    (1..=4096).contains(&x) && (1..=4096).contains(&y) && u64::from(x) * u64::from(y) <= 8_388_608
}

/// Сокращённая пропорция с хотя бы одним допустимым растром.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ratio([u32; 2]);
impl Ratio {
    pub fn new([a, b]: [u32; 2]) -> Result<Self, Error> {
        if a == 0 || b == 0 {
            return Err(Error::Ratio);
        }
        let (mut x, mut y) = (a, b);
        while y != 0 {
            (x, y) = (y, x % y);
        }
        let pair = [a / x, b / x];
        valid_size(pair).then_some(Self(pair)).ok_or(Error::Ratio)
    }
    pub fn pair(self) -> [u32; 2] {
        self.0
    }
    pub fn preset(self) -> Option<&'static str> {
        FORMATS.into_iter().find(|p| p.1 == self.0).map(|p| p.0)
    }
    pub fn preview(self) -> [u32; 2] {
        let [a, b] = self.0;
        let k = (640 / a.max(b)).max(1);
        [a * k, b * k]
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Optics {
    sensor: [f64; 2],
    recording: [f64; 2],
    focal: f64,
}
impl Optics {
    pub fn new(sensor: [f64; 2], recording: [f64; 2], focal: f64) -> Result<Self, Error> {
        if !sensor.iter().all(|n| (1.0..=1000.).contains(n)) {
            return Err(Error::Sensor);
        }
        if !recording
            .into_iter()
            .zip(sensor)
            .all(|(n, max)| (1.0..=max).contains(&n))
        {
            return Err(Error::Recording);
        }
        if !(1.0..=2000.).contains(&focal) {
            return Err(Error::Focal);
        }
        Ok(Self {
            sensor,
            recording,
            focal,
        })
    }
    pub fn open_gate(sensor: [f64; 2], focal: f64) -> Result<Self, Error> {
        Self::new(sensor, sensor, focal)
    }
    /// Проверка v1/v2 до вычисления производных углов.
    pub fn legacy(focal: f64) -> Result<Self, Error> {
        super::scene::check_focal(focal, super::SENSOR_MM[0]).map_err(|_| Error::Focal)?;
        Ok(Self {
            sensor: super::SENSOR_MM,
            recording: super::SENSOR_MM,
            focal,
        })
    }
    pub fn sensor_mm(self) -> [f64; 2] {
        self.sensor
    }
    pub fn recording_mm(self) -> [f64; 2] {
        self.recording
    }
    pub fn focal_mm(self) -> f64 {
        self.focal
    }
    pub fn sensor_preset(self) -> &'static str {
        SENSORS
            .into_iter()
            .find(|p| p.1 == self.sensor)
            .map_or("custom", |p| p.0)
    }
    pub fn lens_mm(self) -> Option<u16> {
        LENSES.into_iter().find(|&n| f64::from(n) == self.focal)
    }

    /// Окно зависит только от записи и формата. Один F для обеих осей.
    pub fn evaluate(self, ratio: Ratio, size: Option<[u32; 2]>) -> Result<Geometry, Error> {
        let [a, b] = ratio.0;
        if !(1.0..=2000.).contains(&self.focal) && [a, b] != [16, 9] {
            return Err(Error::Focal);
        }
        let [nx, ny] = size.unwrap_or_else(|| ratio.preview());
        if !valid_size([nx, ny]) {
            return Err(Error::Size);
        }
        if u64::from(nx) * u64::from(b) != u64::from(ny) * u64::from(a) {
            return Err(Error::Mismatch);
        }
        let [w, h] = self.recording;
        let (window, n, side) = if exact::width_limits(w, b, h, a) {
            ([w, w * f64::from(b) / f64::from(a)], nx, w)
        } else {
            ([h * f64::from(a) / f64::from(b), h], ny, h)
        };
        let f = self.focal;
        // B-12: сдвиги сохраняют оба округления и исключают переполнение N*f.
        let scale = if n > 640 && f >= f64::from_bits(2035_u64 << 52) {
            (f64::from(n) * (f / 8.) / side) * 8.
        } else {
            f64::from(n) * f / side
        };
        let angle = |l| super::angle(f, l).map_err(|_| Error::Focal);
        Ok(Geometry {
            size: [nx, ny],
            window,
            scale,
            angles: [angle(window[0])?, angle(window[1])?],
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geometry {
    size: [u32; 2],
    window: [f64; 2],
    scale: f64,
    angles: [f64; 2],
}
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Projection {
    Projected([f64; 2]),
    NonpositiveDepth,
    Unrepresentable,
}
impl Geometry {
    pub fn viewport(self) -> [u32; 4] {
        [0, 0, self.size[0], self.size[1]]
    }
    pub fn center_px(self) -> [f64; 2] {
        self.size.map(|n| f64::from(n) / 2.)
    }
    pub fn window_mm(self) -> [f64; 2] {
        self.window
    }
    pub fn focal_px(self) -> f64 {
        self.scale
    }
    pub fn fov_deg(self) -> [f64; 2] {
        self.angles
    }
    /// Вход в координатах камеры (м), результат от левого верхнего угла (px).
    pub fn project(self, [x, y, z]: [f64; 3]) -> Result<Projection, Error> {
        if ![x, y, z].into_iter().all(f64::is_finite) {
            return Err(Error::NonFinitePoint);
        }
        if z >= 0. {
            return Ok(Projection::NonpositiveDepth);
        }
        let [cx, cy] = self.center_px();
        let uv = [
            exact::coordinate(cx, self.scale, x, -z),
            exact::coordinate(cy, self.scale, -y, -z),
        ];
        Ok(if uv.into_iter().all(f64::is_finite) {
            Projection::Projected(uv)
        } else {
            Projection::Unrepresentable
        })
    }
}
