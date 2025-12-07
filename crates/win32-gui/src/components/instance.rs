use std::ffi::c_void;
use std::marker::PhantomData;
use std::ptr::{self, NonNull};
use windows::Win32::Foundation::HINSTANCE;
use windows::Win32::System::SystemServices::IMAGE_DOS_HEADER;

pub struct InstanceRef<'a> {
    _marker: PhantomData<&'a ()>,
    inner: NonNull<c_void>,
}

impl<'a> InstanceRef<'a> {
    pub unsafe fn from_raw(handle: HINSTANCE) -> Self {
        Self {
            _marker: PhantomData,
            inner: unsafe { NonNull::new_unchecked(handle.0) },
        }
    }

    pub fn as_raw(&self) -> HINSTANCE {
        HINSTANCE(self.inner.as_ptr())
    }

    pub fn current() -> Self {
        unsafe extern "C" {
            static __ImageBase: IMAGE_DOS_HEADER;
        }

        unsafe {
            Self {
                _marker: PhantomData,
                inner: NonNull::new_unchecked(
                    ptr::from_ref(&__ImageBase).cast::<c_void>().cast_mut(),
                ),
            }
        }
    }
}
