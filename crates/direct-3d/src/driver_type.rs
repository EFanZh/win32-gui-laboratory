use windows::Win32::Graphics::Direct3D;

#[derive(Clone, Copy)]
#[repr(i32)]
pub enum DriverType {
    Unknown = Direct3D::D3D_DRIVER_TYPE_UNKNOWN.0,
    Hardware = Direct3D::D3D_DRIVER_TYPE_HARDWARE.0,
    Reference = Direct3D::D3D_DRIVER_TYPE_REFERENCE.0,
    Null = Direct3D::D3D_DRIVER_TYPE_NULL.0,
    // Software = Direct3D::D3D_DRIVER_TYPE_SOFTWARE.0,
    Warp = Direct3D::D3D_DRIVER_TYPE_WARP.0,
}

impl DriverType {
    pub fn as_raw(self) -> i32 {
        self as _
    }
}
