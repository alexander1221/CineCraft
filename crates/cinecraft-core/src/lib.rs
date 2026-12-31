//! Контрольная сцена SPEC-001 и структура леса SPEC-002.

pub mod graph;
pub mod optics;
pub mod world;

mod scene;
pub use scene::{Camera, Cube, Scene};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoreError {
    InvalidId,
    InvalidCamera,
    InvalidCube,
    InvalidFocal,
    NonFiniteCoordinates,
    BehindCamera,
    ProjectionOverflow,
}

pub const WIDTH: usize = 640;
pub const HEIGHT: usize = 360;
const SENSOR_MM: [f64; 2] = [36., 20.25];
const CX: f64 = WIDTH as f64 / 2.0;
const CY: f64 = HEIGHT as f64 / 2.0;

fn validate_focal(focal_mm: f64) -> Result<(), CoreError> {
    if focal_mm.is_finite() && focal_mm > 0.0 {
        Ok(())
    } else {
        Err(CoreError::InvalidFocal)
    }
}

// Square pixels and fixed 16:9 sensor in SPEC-001 give the same scale on both axes.
fn camera_scale(focal_mm: f64, sensor_width: f64, xyz: [f64; 3]) -> Result<f64, CoreError> {
    validate_focal(focal_mm)?;
    if !xyz.into_iter().all(f64::is_finite) {
        return Err(CoreError::NonFiniteCoordinates);
    }
    let scale = WIDTH as f64 * focal_mm / sensor_width;
    if !scale.is_finite() {
        return Err(CoreError::InvalidFocal);
    }
    Ok(scale)
}

/// Горизонтальный угол в градусах для сенсора шириной 36 мм.
pub fn fov_deg(focal_mm: f64) -> Result<f64, CoreError> {
    angle(focal_mm, SENSOR_MM[0])
}

fn angle(focal_mm: f64, sensor_width: f64) -> Result<f64, CoreError> {
    validate_focal(focal_mm)?;
    let half_angle = (sensor_width / 2.0 / focal_mm).atan();
    Ok(2.0 * half_angle * 180.0 / std::f64::consts::PI)
}

/// Проекция точки в метрах на кадр без обрезки. Камера смотрит вдоль −Z.
pub fn project(focal_mm: f64, point: [f64; 3]) -> Result<[f64; 2], CoreError> {
    project_point(focal_mm, SENSOR_MM[0], point)
}

fn project_point(focal_mm: f64, sensor_width: f64, point: [f64; 3]) -> Result<[f64; 2], CoreError> {
    let scale = camera_scale(focal_mm, sensor_width, point)?;
    let [x, y, z] = point;
    if z >= 0.0 {
        return Err(CoreError::BehindCamera);
    }
    let uv = [CX + scale * x / -z, CY - scale * y / -z];
    if !uv.into_iter().all(f64::is_finite) {
        return Err(CoreError::ProjectionOverflow);
    }
    Ok(uv)
}

// Пересечение положительного луча из начала координат с тремя слоями куба.
fn hits_cube(ray: [f64; 3], center: [f64; 3], half_side: f64) -> bool {
    let mut enter = 0.0_f64;
    let mut exit = f64::INFINITY;
    for (direction, c) in ray.into_iter().zip(center) {
        if direction == 0.0 {
            if c.abs() > half_side {
                return false;
            }
            continue;
        }
        let a = (c - half_side) / direction;
        let b = (c + half_side) / direction;
        enter = enter.max(a.min(b));
        exit = exit.min(a.max(b));
        if exit < enter {
            return false;
        }
    }
    exit > 0.0
}

/// Белый единичный куб на чёрном фоне. Центр задан в метрах.
/// Возвращает RGB8 640 × 360 построчно от верхнего левого угла.
pub fn render(focal_mm: f64, center: [f64; 3]) -> Result<Vec<u8>, CoreError> {
    render_cube(focal_mm, SENSOR_MM[0], center, scene::SIDE)
}

fn render_cube(
    focal_mm: f64,
    sensor_width: f64,
    center: [f64; 3],
    side: f64,
) -> Result<Vec<u8>, CoreError> {
    let scale = camera_scale(focal_mm, sensor_width, center)?;
    Ok(sample_frame(scale, |ray| hits_cube(ray, center, side / 2.)))
}

fn sample_frame(scale: f64, hits: impl Fn([f64; 3]) -> bool) -> Vec<u8> {
    let mut frame = vec![0; WIDTH * HEIGHT * 3];
    for (index, rgb) in frame.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        let dx = (index % WIDTH) as f64 + 0.5 - CX;
        let dy = CY - ((index / WIDTH) as f64 + 0.5);
        if hits([dx, dy, -scale]) {
            rgb.fill(255);
        }
    }
    frame
}

#[cfg(test)]
mod tests {
    fn hits_cube(ray: [f64; 3], center: [f64; 3]) -> bool {
        super::hits_cube(ray, center, 0.5)
    }

    #[test]
    fn parallel_inside_behind_and_tangent() {
        let forward = [-0.0, 0.0, -1.0];
        assert!(hits_cube(forward, [0.0, 0.0, -2.5]));
        assert!(!hits_cube(forward, [1.0, 0.0, -2.5]));
        assert!(hits_cube(forward, [0.0; 3]));
        assert!(!hits_cube(forward, [0.0, 0.0, 2.5]));
        assert!(hits_cube([1.0, 0.0, -4.0], [0.0, 0.0, -2.5]));
    }
}
