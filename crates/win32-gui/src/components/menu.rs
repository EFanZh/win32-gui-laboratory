use std::ffi::c_void;
use std::marker::PhantomData;
use std::ptr::NonNull;
use windows::Win32::UI::WindowsAndMessaging::{self, HMENU};

#[derive(Clone, Copy)]
pub struct MenuRef<'a> {
    _marker: PhantomData<&'a Menu>,
    inner: NonNull<c_void>,
}

impl MenuRef<'_> {
    pub unsafe fn from_raw(handle: HMENU) -> Self {
        Self {
            _marker: PhantomData,
            inner: unsafe { NonNull::new_unchecked(handle.0) },
        }
    }

    pub fn as_raw(self) -> HMENU {
        HMENU(self.inner.as_ptr())
    }
}

pub struct Menu {
    handle: NonNull<c_void>,
}

impl Menu {
    pub fn as_raw(&self) -> HMENU {
        HMENU(self.handle.as_ptr())
    }

    pub fn as_ref(&self) -> MenuRef<'_> {
        unsafe { MenuRef::from_raw(self.as_raw()) }
    }

    pub unsafe fn from_raw(handle: HMENU) -> Self {
        Self {
            handle: unsafe { NonNull::new_unchecked(handle.0) },
        }
    }
}

impl Drop for Menu {
    fn drop(&mut self) {
        unsafe { WindowsAndMessaging::DestroyMenu(self.as_raw()) }.unwrap();
    }
}
