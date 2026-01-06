pub mod spectrum;
pub mod discovery;

#[cfg(test)]
mod tests;

use anyhow::Result;

/// A generic trait for "Brick Road" hardware modules.
pub trait HardwareModule {
    /// Returns the unique ID of the device (e.g., "radar_ld2410", "cam_c925e")
    fn id(&self) -> &str;

    /// Checks if the device is currently connected and responsive.
    fn is_connected(&self) -> bool;

    /// Initializes the device connection.
    fn connect(&mut self) -> Result<()>;
}
