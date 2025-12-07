use crate::components::WindowRef;
use crate::ffi;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};

#[derive(Debug)]
pub struct RawEvent {
    pub window: HWND,
    pub message: u32,
    pub w_param: WPARAM,
    pub l_param: LPARAM,
}

impl RawEvent {
    pub unsafe fn new(window: HWND, message: u32, w_param: WPARAM, l_param: LPARAM) -> Self {
        Self {
            window,
            message,
            w_param,
            l_param,
        }
    }

    pub fn window(&self) -> WindowRef<'_> {
        unsafe { WindowRef::from_raw(self.window) }
    }

    pub fn handle_default(&self) -> LRESULT {
        unsafe { ffi::DefWindowProcW(self.window, self.message, self.w_param, self.l_param) }
    }
}
