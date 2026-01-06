use std::path::Path;

/// Constants for the Brick Road standardized paths
pub const PATH_RADAR_LD2410: &str = "/dev/brick_road/radar_ld2410";
pub const PATH_CAM_C925E: &str = "/dev/brick_road/cam_c925e";

pub fn is_radar_present() -> bool {
    Path::new(PATH_RADAR_LD2410).exists()
}

pub fn is_camera_present() -> bool {
    Path::new(PATH_CAM_C925E).exists()
}
