use windows::Win32::Graphics::Direct2D::{self, D2D1_DEBUG_LEVEL};

#[repr(i32)]
pub enum DebugLevel {
    None = Direct2D::D2D1_DEBUG_LEVEL_NONE.0,
    Error = Direct2D::D2D1_DEBUG_LEVEL_ERROR.0,
    Warning = Direct2D::D2D1_DEBUG_LEVEL_WARNING.0,
    Information = Direct2D::D2D1_DEBUG_LEVEL_INFORMATION.0,
}

impl DebugLevel {
    #[allow(clippy::wrong_self_convention)]
    pub(crate) fn as_raw(self) -> D2D1_DEBUG_LEVEL {
        D2D1_DEBUG_LEVEL(self as _)
    }
}
