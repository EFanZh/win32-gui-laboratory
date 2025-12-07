use std::ffi::c_void;
use std::marker::PhantomData;
use std::ptr::NonNull;
use windows::Win32::UI::WindowsAndMessaging::{self, HCURSOR};

#[derive(Clone, Copy)]
pub struct CursorRef<'a> {
    _marker: PhantomData<&'a ()>,
    repr: NonNull<c_void>,
}

impl CursorRef<'_> {
    pub unsafe fn from_raw(handle: HCURSOR) -> Self {
        Self {
            _marker: PhantomData,
            repr: unsafe { NonNull::new_unchecked(handle.0) },
        }
    }

    pub fn as_raw(self) -> HCURSOR {
        HCURSOR(self.repr.as_ptr())
    }
}

pub struct Cursor {
    handle: NonNull<c_void>,
}

impl Cursor {
    pub fn as_raw(&self) -> HCURSOR {
        HCURSOR(self.handle.as_ptr())
    }

    pub fn as_ref(&self) -> CursorRef<'_> {
        unsafe { CursorRef::from_raw(self.as_raw()) }
    }

    pub unsafe fn from_raw(handle: HCURSOR) -> Self {
        Self {
            handle: unsafe { NonNull::new_unchecked(handle.0) },
        }
    }
}

impl Drop for Cursor {
    fn drop(&mut self) {
        unsafe { WindowsAndMessaging::DestroyCursor(self.as_raw()) }.unwrap();
    }
}
