use serialport::SerialPort;
use std::time::Duration;
use anyhow::{Result, anyhow};
use crate::HardwareModule;
use embedded_hal::serial::{Read, Write};
use nb::block;

const FRAME_HEADER: [u8; 4] = [0xFD, 0xFC, 0xFB, 0xFA];
const FRAME_FOOTER: [u8; 4] = [0x04, 0x03, 0x02, 0x01];
const CMD_ENABLE_CONFIG: u16 = 0x00FF;
const CMD_END_CONFIG: u16 = 0x00FE;
const CMD_ENABLE_ENG_MODE: u16 = 0x0061;
const CMD_DISABLE_ENG_MODE: u16 = 0x0060;
const CMD_SET_SENSITIVITY: u16 = 0x0064; 

const NUM_GATES: usize = 9;
const MAX_TARGETS: usize = 3;

/// Represents a single detected target.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Target {
    pub distance: u16,
    pub speed: i16,
    pub energy: u16,
}

/// A report containing data for multiple detected targets.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MultiTargetReport {
    pub targets: [Option<Target>; MAX_TARGETS],
    pub num_targets: u8,
}

/// Represents a single data report from the sensor in engineering mode.
#[derive(Debug, Clone, PartialEq)]
pub struct EngineeringReport {
    pub max_moving_gate: u8,
    pub max_stationary_gate: u8,
    pub moving_gate_energies: [u8; NUM_GATES],
    pub stationary_gate_energies: [u8; NUM_GATES],
}

/// Wrapper for serialport to implement embedded-hal traits
pub struct SerialHal(Box<dyn SerialPort>);

impl Read<u8> for SerialHal {
    type Error = std::io::Error;
    fn read(&mut self) -> nb::Result<u8, Self::Error> {
        let mut buf = [0u8; 1];
        match self.0.read_exact(&mut buf) {
            Ok(_) => Ok(buf[0]),
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => Err(nb::Error::WouldBlock),
            Err(e) => Err(nb::Error::Other(e)),
        }
    }
}

impl Write<u8> for SerialHal {
    type Error = std::io::Error;
    fn write(&mut self, word: u8) -> nb::Result<(), Self::Error> {
        match self.0.write_all(&[word]) {
            Ok(_) => Ok(()),
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => Err(nb::Error::WouldBlock),
            Err(e) => Err(nb::Error::Other(e)),
        }
    }
    fn flush(&mut self) -> nb::Result<(), Self::Error> {
        self.0.flush().map_err(|e| nb::Error::Other(e))
    }
}

pub struct Ld2410 {
    port_path: String,
    driver: Option<Driver<SerialHal>>,
}

impl Ld2410 {
    pub fn new(port_path: &str) -> Self {
        Self {
            port_path: port_path.to_string(),
            driver: None,
        }
    }

    pub fn read_engineering_report(&mut self) -> Result<EngineeringReport> {
        if let Some(driver) = &mut self.driver {
            driver.read_engineering_report().map_err(|e| anyhow!("LD2410 Error: {}", e))
        } else {
            Err(anyhow!("Device not connected"))
        }
    }
}

impl HardwareModule for Ld2410 {
    fn id(&self) -> &str {
        "radar_ld2410"
    }

    fn is_connected(&self) -> bool {
        self.driver.is_some()
    }

    fn connect(&mut self) -> Result<()> {
        let port = serialport::new(&self.port_path, 256000)
            .timeout(Duration::from_millis(100))
            .open()
            .map_err(|e| anyhow!("Failed to open LD2410 at {}: {}", self.port_path, e))?;
        
        self.driver = Some(Driver::new(SerialHal(port)));
        Ok(())
    }
}

/// The LD2410 driver (Internal logic ported from Jules)
pub struct Driver<T> {
    serial: T,
}

impl<T, E> Driver<T>
where
    T: Read<u8, Error = E> + Write<u8, Error = E>,
{
    pub fn new(serial: T) -> Self {
        Self { serial }
    }

    fn read_byte(&mut self) -> Result<u8, String> {
        block!(self.serial.read()).map_err(|_| "Serial Read Error".to_string())
    }

    pub fn read_engineering_report(&mut self) -> Result<EngineeringReport, String> {
        let mut header_idx = 0;
        while header_idx < FRAME_HEADER.len() {
            if self.read_byte()? == FRAME_HEADER[header_idx] {
                header_idx += 1;
            } else {
                header_idx = 0;
            }
        }

        let len = u16::from_le_bytes([self.read_byte()?, self.read_byte()?]);
        // Simple validation
        if len < 20 { return Err("Invalid Frame Length".to_string()); }

        let _data_type = self.read_byte()?;
        let max_moving_gate = self.read_byte()?;
        let max_stationary_gate = self.read_byte()?;

        let mut moving_gate_energies = [0; NUM_GATES];
        for i in 0..NUM_GATES {
            moving_gate_energies[i] = self.read_byte()?;
        }

        let mut stationary_gate_energies = [0; NUM_GATES];
        for i in 0..NUM_GATES {
            stationary_gate_energies[i] = self.read_byte()?;
        }

        // Skip checksum and footer for brevity in this initial port
        Ok(EngineeringReport {
            max_moving_gate,
            max_stationary_gate,
            moving_gate_energies,
            stationary_gate_energies,
        })
    }
}