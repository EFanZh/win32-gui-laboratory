use std::ffi::c_void;
use std::marker::PhantomData;
use windows::Win32::Graphics::Dxgi::IDXGIDevice4;
use windows::core::Interface;

#[repr(transparent)]
pub struct Device<T> {
    _marker: PhantomData<T>,
    inner: IDXGIDevice4,
}

impl<T> Device<T> {
    /// # Safety
    ///
    /// `ptr` must point to a valid pointer to an `IDXGIDevice4` object.
    pub unsafe fn from_raw(ptr: *mut c_void) -> Self {
        Self {
            _marker: PhantomData,
            inner: unsafe { IDXGIDevice4::from_raw(ptr) },
        }
    }

    pub fn as_raw(&self) -> *mut c_void {
        self.inner.as_raw()
    }
}
