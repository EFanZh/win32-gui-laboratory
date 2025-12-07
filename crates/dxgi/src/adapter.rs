use std::ffi::c_void;
use windows::Win32::Graphics::Dxgi::IDXGIAdapter4;
use windows::core::Interface;

pub struct Adapter {
    inner: IDXGIAdapter4,
}

impl Adapter {
    pub(crate) fn from_inner(inner: IDXGIAdapter4) -> Self {
        Self { inner }
    }

    pub fn as_raw(&self) -> *mut c_void {
        self.inner.as_raw()
    }
}
