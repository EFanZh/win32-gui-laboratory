pub use self::rendering_device::{NullRenderingDevice, RenderingDevice};
use std::marker::PhantomData;
use windows;
use windows::Win32::Graphics::DirectComposition::{self, IDCompositionDevice};
use windows::core::{IUnknown, Interface, Result};

pub mod rendering_device {
    use std::ffi::c_void;
    use std::ptr;

    pub struct NullRenderingDevice;

    pub trait Sealed {
        fn as_raw(&self) -> *mut c_void;
    }

    pub trait RenderingDevice: Sealed {}

    impl Sealed for NullRenderingDevice {
        fn as_raw(&self) -> *mut c_void {
            ptr::null_mut()
        }
    }

    impl RenderingDevice for NullRenderingDevice {}

    impl<T> Sealed for dxgi::Device<T> {
        fn as_raw(&self) -> *mut c_void {
            self.as_raw()
        }
    }

    impl<T> RenderingDevice for dxgi::Device<T> {}

    impl<T> Sealed for direct_2d::Device<T> {
        fn as_raw(&self) -> *mut c_void {
            self.as_raw()
        }
    }

    impl<T> RenderingDevice for direct_2d::Device<T> {}
}

#[repr(transparent)]
pub struct Device<D> {
    _marker: PhantomData<D>,
    inner: IDCompositionDevice,
}

impl<D> Device<D> {
    pub fn new(rendering_device: &D) -> Result<Self>
    where
        D: RenderingDevice,
    {
        unsafe {
            DirectComposition::DCompositionCreateDevice3(IUnknown::from_raw_borrowed(
                &rendering_device.as_raw(),
            ))
        }
        .map(|inner| Self {
            _marker: PhantomData,
            inner,
        })
    }
}
