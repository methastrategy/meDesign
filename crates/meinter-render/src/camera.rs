use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Camera {
    pub pan_x: f32,
    pub pan_y: f32,
    pub zoom: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            pan_x: 0.0,
            pan_y: 0.0,
            zoom: 1.0,
        }
    }
}

impl Camera {
    pub const MIN_ZOOM: f32 = 0.05;
    pub const MAX_ZOOM: f32 = 16.0;

    /// Screen coordinates and pan are in CSS pixels, independent of DPR.
    pub fn screen_to_world(&self, x: f32, y: f32) -> [f32; 2] {
        [(x - self.pan_x) / self.zoom, (y - self.pan_y) / self.zoom]
    }

    pub fn world_to_screen(&self, x: f32, y: f32) -> [f32; 2] {
        [x * self.zoom + self.pan_x, y * self.zoom + self.pan_y]
    }

    pub fn zoom_at(&mut self, x: f32, y: f32, factor: f32) {
        if !factor.is_finite() || factor <= 0.0 || !x.is_finite() || !y.is_finite() {
            return;
        }
        let [world_x, world_y] = self.screen_to_world(x, y);
        self.zoom = (self.zoom * factor).clamp(Self::MIN_ZOOM, Self::MAX_ZOOM);
        self.pan_x = x - world_x * self.zoom;
        self.pan_y = y - world_y * self.zoom;
    }

    pub fn pan(&mut self, dx: f32, dy: f32) {
        let [x, y] = [self.pan_x + dx, self.pan_y + dy];
        if x.is_finite() && y.is_finite() {
            self.pan_x = x;
            self.pan_y = y;
        }
    }
}
