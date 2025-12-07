use crate::components::window::WindowRef;
use crate::contextual_drop::ContextualDrop;
use std::ffi::c_void;
use std::marker::PhantomData;
use std::ptr::NonNull;
use windows::Win32::Graphics::Gdi::{self, HDC};

#[derive(Clone, Copy)]
pub struct DeviceContextRef<'a> {
    _marker: PhantomData<&'a ()>,
    repr: NonNull<c_void>,
}

impl DeviceContextRef<'_> {
    pub unsafe fn from_raw(handle: HDC) -> Self {
        Self {
            _marker: PhantomData,
            repr: unsafe { NonNull::new_unchecked(handle.0) },
        }
    }

    pub fn as_raw(self) -> HDC {
        HDC(self.repr.as_ptr())
    }
}

pub struct DeviceContext {
    handle: NonNull<c_void>,
}

impl DeviceContext {
    pub fn as_raw(&self) -> HDC {
        HDC(self.handle.as_ptr())
    }

    pub fn as_ref(&self) -> DeviceContextRef<'_> {
        unsafe { DeviceContextRef::from_raw(self.as_raw()) }
    }

    pub unsafe fn from_raw(handle: HDC) -> Self {
        Self {
            handle: unsafe { NonNull::new_unchecked(handle.0) },
        }
    }
}

impl<'a> ContextualDrop<WindowRef<'a>> for DeviceContext {
    fn drop(&mut self, context: WindowRef<'a>) {
        unsafe { Gdi::ReleaseDC(Some(context.as_raw()), self.as_raw()) };
    }
}
