use crate::errors::{Error, Result};
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use windows::Win32::UI::WindowsAndMessaging;

pub struct EventLoop {
    _marker: PhantomData<()>,
}

impl EventLoop {
    pub fn new() -> Self {
        Self {
            _marker: PhantomData,
        }
    }

    pub fn post_quit_message(exit_code: i32) {
        unsafe { WindowsAndMessaging::PostQuitMessage(exit_code) };
    }

    pub fn run(&self) -> Result<i32> {
        loop {
            let mut msg = MaybeUninit::uninit();

            let get_message_result =
                unsafe { WindowsAndMessaging::GetMessageW(msg.as_mut_ptr(), None, 0, 0) };

            if get_message_result.0 == -1 {
                return Err(Error::from_thread());
            }

            if get_message_result.0 == 0 {
                return Ok(unsafe { msg.assume_init_ref() }.wParam.0 as _);
            }

            unsafe {
                _ = WindowsAndMessaging::TranslateMessage(msg.as_ptr());
                WindowsAndMessaging::DispatchMessageW(msg.as_ptr());
            }
        }
    }
}

impl Default for EventLoop {
    fn default() -> Self {
        Self::new()
    }
}
