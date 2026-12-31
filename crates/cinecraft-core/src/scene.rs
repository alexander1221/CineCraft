//! Модель SPEC-001 и инварианты контрольной постановки (ADR-0001–0003).
use super::{CoreError, SENSOR_MM, WIDTH, angle, project_point, render_cube};

const ORIGIN: [f64; 3] = [0.; 3];
const CENTER: [f64; 3] = [0., 0., -2.5];
pub(super) const SIDE: f64 = 1.;

#[derive(Debug, Clone)]
pub struct Camera {
    pub id: String,
    pub position_m: [f64; 3],
    pub sensor_mm: [f64; 2],
    pub focal_mm: f64,
}

impl Camera {
    fn check_geometry(&self) -> Result<(), CoreError> {
        if self.position_m != ORIGIN || self.sensor_mm != SENSOR_MM {
            return Err(CoreError::InvalidCamera);
        }
        Ok(())
    }

    /// Проверяет фиксированную камеру обеих версий и канонизирует нули.
    pub fn validated(mut self) -> Result<Self, CoreError> {
        if self.id.trim().is_empty() {
            return Err(CoreError::InvalidId);
        }
        self.check_geometry()?;
        check_focal(self.focal_mm, self.sensor_mm[0])?;
        self.position_m = ORIGIN;
        Ok(self)
    }

    pub fn set_focal(&mut self, value: f64) -> Result<(), CoreError> {
        check_focal(value, self.sensor_mm[0])?;
        self.focal_mm = value;
        Ok(())
    }
}

#[derive(Debug, Clone)]
pub struct Cube {
    pub id: String,
    pub center_m: [f64; 3],
    pub side_m: f64,
}

/// Проверенная сцена. Параметры доступны только для чтения вне модели.
#[derive(Debug, Clone)]
pub struct Scene {
    camera: Camera,
    cube: Cube,
}

impl Scene {
    pub fn control() -> Self {
        Self {
            camera: Camera {
                id: "camera-1".into(),
                position_m: ORIGIN,
                sensor_mm: SENSOR_MM,
                focal_mm: 18.,
            },
            cube: Cube {
                id: "cube-1".into(),
                center_m: CENTER,
                side_m: SIDE,
            },
        }
    }

    /// Проверяет кандидата целиком и канонизирует оба знака нуля.
    pub fn new(mut camera: Camera, mut cube: Cube) -> Result<Self, CoreError> {
        if camera.id.trim().is_empty() || cube.id.trim().is_empty() || camera.id == cube.id {
            return Err(CoreError::InvalidId);
        }
        camera.check_geometry()?;
        if cube.center_m != CENTER || cube.side_m != SIDE {
            return Err(CoreError::InvalidCube);
        }
        check_focal(camera.focal_mm, camera.sensor_mm[0])?;
        camera.position_m = ORIGIN;
        cube.center_m = CENTER;
        Ok(Self { camera, cube })
    }

    pub fn camera(&self) -> &Camera {
        &self.camera
    }
    pub fn cube(&self) -> &Cube {
        &self.cube
    }

    pub fn set_focal(&mut self, value: f64) -> Result<(), CoreError> {
        self.camera.set_focal(value)
    }

    fn camera_space_center(&self) -> [f64; 3] {
        // Identity rotation in SPEC-001.
        std::array::from_fn(|i| self.cube.center_m[i] - self.camera.position_m[i])
    }
    pub fn horizontal_fov_deg(&self) -> Result<f64, CoreError> {
        angle(self.camera.focal_mm, self.camera.sensor_mm[0])
    }
    pub fn center_px(&self) -> Result<[f64; 2], CoreError> {
        project_point(
            self.camera.focal_mm,
            self.camera.sensor_mm[0],
            self.camera_space_center(),
        )
    }
    pub fn render(&self) -> Result<Vec<u8>, CoreError> {
        render_cube(
            self.camera.focal_mm,
            self.camera.sensor_mm[0],
            self.camera_space_center(),
            self.cube.side_m,
        )
    }
}

pub(super) fn check_focal(value: f64, sensor_width: f64) -> Result<(), CoreError> {
    let degrees = angle(value, sensor_width)?;
    if !(0. < degrees && degrees < 180. && (WIDTH as f64 * value).is_finite()) {
        return Err(CoreError::InvalidFocal);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projection_and_render_use_the_same_geometry() {
        // Internal probe only. Scene::new still rejects this pose in v1.
        let mut scene = Scene::control();
        scene.camera.position_m = [0.25, 0., 0.];
        scene.camera.sensor_mm = [72., 40.5];
        scene.cube.center_m = [0.5, 0., -3.];
        scene.cube.side_m = 2.;
        // F = 160 px, center depth 3 m, near face depth 2 m.
        assert_eq!(scene.center_px().unwrap(), [320. + 40. / 3., 180.]);
        let frame = scene.render().unwrap();
        for (i, &rgb) in frame.as_chunks::<3>().0.iter().enumerate() {
            let inside = (260..420).contains(&(i % 640)) && (100..260).contains(&(i / 640));
            assert_eq!(rgb, [if inside { 255 } else { 0 }; 3]);
        }
    }

    #[test]
    fn invalid_candidates_have_distinct_errors() {
        let scene = Scene::control();
        let camera = scene.camera();
        let cube = scene.cube();
        let mut duplicate = cube.clone();
        duplicate.id = camera.id.clone();
        assert_eq!(
            Scene::new(camera.clone(), duplicate).unwrap_err(),
            CoreError::InvalidId
        );
        let mut bad_sensor = camera.clone();
        bad_sensor.sensor_mm[1] = f64::NAN;
        assert_eq!(
            Scene::new(bad_sensor, cube.clone()).unwrap_err(),
            CoreError::InvalidCamera
        );
        let mut bad_cube = cube.clone();
        bad_cube.side_m = 2.;
        assert_eq!(
            Scene::new(camera.clone(), bad_cube).unwrap_err(),
            CoreError::InvalidCube
        );
    }
}
