use crate::components::{WindowRef, WindowStyles};
use cwstr::CWStr;
use std::ffi::c_void;
use std::marker::PhantomData;
use std::mem;
use windows::Win32::UI::WindowsAndMessaging::{CREATESTRUCTW, WINDOW_STYLE};

#[repr(transparent)]
pub struct CreateStruct<Styles> {
    _marker: PhantomData<Styles>,
    inner: CREATESTRUCTW,
}

impl<Styles> CreateStruct<Styles> {
    pub unsafe fn ref_from_raw(raw: &CREATESTRUCTW) -> &Self {
        unsafe { mem::transmute(raw) }
    }

    pub fn create_params(&self) -> *mut c_void {
        self.inner.lpCreateParams
    }

    pub fn parent_window(&self) -> Option<WindowRef<'_>> {
        self.inner
            .hwndParent
            .is_invalid()
            .then(|| unsafe { WindowRef::from_raw(self.inner.hwndParent) })
    }

    pub fn width(&self) -> i32 {
        self.inner.cx
    }

    pub fn height(&self) -> i32 {
        self.inner.cy
    }

    pub fn x(&self) -> i32 {
        self.inner.x
    }

    pub fn y(&self) -> i32 {
        self.inner.y
    }

    pub fn styles(&self) -> Styles
    where
        Styles: WindowStyles,
    {
        unsafe { Styles::from_raw(WINDOW_STYLE(self.inner.style.cast_unsigned())) }
    }

    pub fn name(&self) -> &CWStr {
        unsafe { CWStr::from_raw(self.inner.lpszName) }
    }
}
