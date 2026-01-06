# Brick Road: Modular Hardware Registry (Spectrum-Aligned)

**Brick Road** is the standardized hardware abstraction layer for the Synesthesia workstation. It organizes hardware peripherals into "Bricks" mapped across the electromagnetic and acoustic spectrums, providing a unified interface for both Shield (Pi) and Sword (PC) components.

**Note:** All hardware drivers (including the Seeed Studio MR60FDA1 port) belong in this crate, keeping `shield` (UI/Cyberdeck) and `whirlwind` (Fan Control) lean and focused.

## Spectrum Organization

Hardware is categorized by its operational frequency and function:

| Category | Function | Examples |
| :--- | :--- | :--- |
| **`spectrum::optical`** | Visual & Light | C925e Webcam, Laser Transmitters |
| **`spectrum::radar`** | Radio Detection | HLK-LD2410, Seeed MR60 |
| **`spectrum::sonar`** | Acoustic Ranging | Ultrasonic sensors |
| **`spectrum::vlf`** | Very Low Frequency | Telephone Coil, VLF Audio Array |
| **`spectrum::elf`** | Extremely Low Frequency | Magnetic Field Sensors |

## Supported Hardware ("Bricks")

| Device Name | Category | Driver Module | Standard Path |
| :--- | :--- | :--- | :--- |
| **HLK-LD2410** | `radar` | `spectrum::radar::ld2410` | `/dev/brick_road/radar_ld2410` |
| **Logitech C925e** | `optical` | `spectrum::optical::c925e` | `/dev/brick_road/cam_c925e` |
| **Seeed mmWave** | `radar` | `*Pending Port*` | `/dev/brick_road/radar_seeed` |
| **Pluto+** | `sdr` | `*Pending*` | `/dev/brick_road/sdr_pluto` |

## Architecture

*   **`HardwareModule` Trait:** All devices implement this trait, providing a unified API for connection status (`is_connected()`) and identification (`id()`).
*   **Discovery:** The `discovery` module checks for the presence of standardized symlinks in `/dev/brick_road/`.
*   **Udev Rules:** A set of system rules (`scripts/setup_rules.sh`) identifies devices by Vendor/Product ID and creates the stable symlinks.

## Usage

```rust
use brick_road::{discovery, spectrum::radar::ld2410::Ld2410, HardwareModule};

if discovery::is_radar_present() {
    let mut radar = Ld2410::new(discovery::PATH_RADAR_LD2410);
    radar.connect()?;
    println!("Connected to: {}", radar.id());
}
```
