use std::ffi::c_void;
use std::marker::PhantomData;
use std::ptr::NonNull;
use windows::Win32::UI::WindowsAndMessaging::{self, HICON};

#[derive(Clone, Copy)]
pub struct IconRef<'a> {
    _marker: PhantomData<&'a ()>,
    repr: NonNull<c_void>,
}

impl IconRef<'_> {
    pub unsafe fn from_raw(handle: HICON) -> Self {
        Self {
            _marker: PhantomData,
            repr: unsafe { NonNull::new_unchecked(handle.0) },
        }
    }

    pub fn as_raw(self) -> HICON {
        HICON(self.repr.as_ptr())
    }
}

pub struct Icon {
    handle: NonNull<c_void>,
}

impl Icon {
    pub fn as_raw(&self) -> HICON {
        HICON(self.handle.as_ptr())
    }

    pub fn as_ref(&self) -> IconRef<'_> {
        unsafe { IconRef::from_raw(self.as_raw()) }
    }

    pub unsafe fn from_raw(handle: HICON) -> Self {
        Self {
            handle: unsafe { NonNull::new_unchecked(handle.0) },
        }
    }
}

impl Drop for Icon {
    fn drop(&mut self) {
        unsafe { WindowsAndMessaging::DestroyIcon(self.as_raw()) }.unwrap();
    }
}
