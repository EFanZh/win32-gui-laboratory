use crate::creation_properties::CreationProperties;
use crate::threading_mode::ThreadingMode;
use std::ffi::c_void;
use std::marker::PhantomData;
use windows::Win32::Graphics::Direct2D::{self, ID2D1Device7};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::core::{Interface, Result};

#[repr(transparent)]
pub struct Device<T> {
    _marker: PhantomData<T>,
    inner: ID2D1Device7,
}

impl<T> Device<T> {
    pub fn new(
        dxgi_device: &dxgi::Device<T>, // TODO: Can this threading mode be different than the one in `CreationProperties`?
        creation_properties: Option<&CreationProperties<T>>,
    ) -> Result<Self>
    where
        T: ThreadingMode,
    {
        let inner = unsafe {
            Direct2D::D2D1CreateDevice(
                IDXGIDevice::from_raw_borrowed(&dxgi_device.as_raw()).unwrap(),
                creation_properties.map(CreationProperties::as_raw),
            )
        }?
        .cast()?;

        Ok(Self {
            _marker: PhantomData,
            inner,
        })
    }

    pub fn as_raw(&self) -> *mut c_void {
        self.inner.as_raw()
    }
}
