//! See <https://learn.microsoft.com/en-us/windows/win32/winmsg/window-class-styles>.

use windows::Win32::UI::WindowsAndMessaging;

bitflags::bitflags! {
    pub struct WindowClassStyles: u32 {
        const BYTE_ALIGN_CLIENT = WindowsAndMessaging::CS_BYTEALIGNCLIENT.0;
        const BYTE_ALIGN_WINDOW = WindowsAndMessaging::CS_BYTEALIGNWINDOW.0;
        const CLASS_DEVICE_CONTEXT = WindowsAndMessaging::CS_CLASSDC.0;
        const DOUBLE_CLICKS = WindowsAndMessaging::CS_DBLCLKS.0;
        const DROP_SHADOW = WindowsAndMessaging::CS_DROPSHADOW.0;
        const GLOBAL_CLASS = WindowsAndMessaging::CS_GLOBALCLASS.0;
        const HORIZONTAL_REDRAW = WindowsAndMessaging::CS_HREDRAW.0;
        const NO_CLOSE = WindowsAndMessaging::CS_NOCLOSE.0;
        const OWN_DEVICE_CONTEXT = WindowsAndMessaging::CS_OWNDC.0;
        const PARENT_DEVICE_CONTEXT = WindowsAndMessaging::CS_PARENTDC.0;
        const SAVE_BITS = WindowsAndMessaging::CS_SAVEBITS.0;
        const VERTICAL_REDRAW = WindowsAndMessaging::CS_VREDRAW.0;
    }
}
