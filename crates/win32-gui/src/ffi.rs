use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::core;

core::link!("user32.dll" "system" fn DefWindowProcW(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT);
