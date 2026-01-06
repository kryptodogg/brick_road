#[cfg(test)]
mod tests {
    use crate::HardwareModule;
    use crate::spectrum::radar::ld2410::Ld2410;
    use crate::spectrum::optical::c925e::C925e;

    #[test]
    fn test_device_ids() {
        let radar = Ld2410::new("/dev/null");
        assert_eq!(radar.id(), "radar_ld2410");

        let cam = C925e::new("/dev/null");
        assert_eq!(cam.id(), "cam_c925e");
    }
}