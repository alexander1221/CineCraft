//! SPEC-001. Контрольная камера и CPU-рендер по ADR-0001 и ADR-0002.

const WIDTH: usize = 640;
const HEIGHT: usize = 360;
const SENSOR_MM: f64 = 36.0;
const CX: f64 = WIDTH as f64 / 2.0;
const CY: f64 = HEIGHT as f64 / 2.0;

fn validate_focal(focal_mm: f64) -> Result<(), &'static str> {
    if focal_mm.is_finite() && focal_mm > 0.0 {
        Ok(())
    } else {
        Err("focal_mm must be finite and positive")
    }
}

fn camera_scale(focal_mm: f64, xyz: [f64; 3]) -> Result<f64, &'static str> {
    validate_focal(focal_mm)?;
    if !xyz.into_iter().all(f64::is_finite) {
        return Err("coordinates must be finite");
    }
    let scale = WIDTH as f64 * focal_mm / SENSOR_MM;
    if !scale.is_finite() {
        return Err("focal_mm exceeds camera range");
    }
    Ok(scale)
}

/// Горизонтальный угол в градусах для сенсора шириной 36 мм.
pub fn fov_deg(focal_mm: f64) -> Result<f64, &'static str> {
    validate_focal(focal_mm)?;
    let half_angle = (SENSOR_MM / 2.0 / focal_mm).atan();
    Ok(2.0 * half_angle * 180.0 / std::f64::consts::PI)
}

/// Проекция точки в метрах на кадр без обрезки. Камера смотрит вдоль −Z.
pub fn project(focal_mm: f64, point: [f64; 3]) -> Result<[f64; 2], &'static str> {
    let scale = camera_scale(focal_mm, point)?;
    let [x, y, z] = point;
    if z >= 0.0 {
        return Err("point must be in front of camera");
    }
    let uv = [CX + scale * x / -z, CY - scale * y / -z];
    if !uv.into_iter().all(f64::is_finite) {
        return Err("projection exceeds numeric range");
    }
    Ok(uv)
}

// Пересечение положительного луча из начала координат с тремя слоями куба.
fn hits_cube(ray: [f64; 3], center: [f64; 3]) -> bool {
    let mut enter = 0.0_f64;
    let mut exit = f64::INFINITY;
    for (direction, c) in ray.into_iter().zip(center) {
        if direction == 0.0 {
            if c.abs() > 0.5 {
                return false;
            }
            continue;
        }
        let a = (c - 0.5) / direction;
        let b = (c + 0.5) / direction;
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
pub fn render(focal_mm: f64, center: [f64; 3]) -> Result<Vec<u8>, &'static str> {
    let scale = camera_scale(focal_mm, center)?;
    let mut frame = vec![0; WIDTH * HEIGHT * 3];
    for (index, rgb) in frame.as_chunks_mut::<3>().0.iter_mut().enumerate() {
        let dx = (index % WIDTH) as f64 + 0.5 - CX;
        let dy = CY - ((index / WIDTH) as f64 + 0.5);
        if hits_cube([dx, dy, -scale], center) {
            rgb.fill(255);
        }
    }
    Ok(frame)
}

#[cfg(test)]
mod tests {
    use super::hits_cube;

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
