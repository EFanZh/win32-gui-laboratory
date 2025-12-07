use windows::Win32::Graphics::Direct2D;

bitflags::bitflags! {
    #[derive(Clone, Copy)]
    pub struct DeviceContextOptions: i32 {
        const NONE = Direct2D::D2D1_DEVICE_CONTEXT_OPTIONS_NONE.0;
        const ENABLE_MULTITHREADED_OPTIMIZATIONS = Direct2D::D2D1_DEVICE_CONTEXT_OPTIONS_ENABLE_MULTITHREADED_OPTIMIZATIONS.0;
    }
}
