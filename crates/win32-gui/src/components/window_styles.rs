//! See <https://learn.microsoft.com/en-us/windows/win32/winmsg/window-styles>.

use windows::Win32::UI::WindowsAndMessaging::{self, WINDOW_STYLE};

pub trait Sealed {
    unsafe fn from_raw(raw: WINDOW_STYLE) -> Self;
    fn into_raw(self) -> WINDOW_STYLE;
}

pub trait WindowStyles: Sealed {}

bitflags::bitflags! {
    pub struct CommonWindowStyles: u32 {
        const BORDER = WindowsAndMessaging::WS_BORDER.0;
        const CAPTION = WindowsAndMessaging::WS_CAPTION.0;
        const CLIP_CHILDREN = WindowsAndMessaging::WS_CLIPCHILDREN.0;
        const CLIP_SIBLINGS = WindowsAndMessaging::WS_CLIPSIBLINGS.0;
        const DIALOG_FRAME = WindowsAndMessaging::WS_DLGFRAME.0;
        const DISABLED = WindowsAndMessaging::WS_DISABLED.0;
        const GROUP = WindowsAndMessaging::WS_GROUP.0;
        const HORIZONTAL_SCROLL = WindowsAndMessaging::WS_HSCROLL.0;
        const MAXIMIZE = WindowsAndMessaging::WS_MAXIMIZE.0;
        const MAXIMIZE_BOX = WindowsAndMessaging::WS_MAXIMIZEBOX.0;
        const MINIMIZE = WindowsAndMessaging::WS_MINIMIZE.0;
        const MINIMIZE_BOX = WindowsAndMessaging::WS_MINIMIZEBOX.0;
        const OVERLAPPED = WindowsAndMessaging::WS_OVERLAPPED.0;
        const OVERLAPPED_WINDOW = WindowsAndMessaging::WS_OVERLAPPEDWINDOW.0;
        const POPUP = WindowsAndMessaging::WS_POPUP.0;
        const POPUP_WINDOW = WindowsAndMessaging::WS_POPUPWINDOW.0;
        const SIZE_BOX = WindowsAndMessaging::WS_SIZEBOX.0;
        const SYSTEM_MENU = WindowsAndMessaging::WS_SYSMENU.0;
        const TAB_STOP = WindowsAndMessaging::WS_TABSTOP.0;
        const VERTICAL_SCROLL = WindowsAndMessaging::WS_VSCROLL.0;
        const VISIBLE = WindowsAndMessaging::WS_VISIBLE.0;

        // This affects the meaning of the `menu` argument of creating window, needs to be handled specially.
        // const CHILD = WindowsAndMessaging::WS_CHILD.0;

        // const CHILD_WINDOW = WindowsAndMessaging::WS_CHILDWINDOW.0; // Same as `CHILD`.
        // const ICONIC = WindowsAndMessaging::WS_ICONIC.0;            // Same as `MAXIMIZE`.
        // const TILED = WindowsAndMessaging::WS_TILED.0;              // Same as `OVERLAPPED`.
        // const THICK_FRAME = WindowsAndMessaging::WS_THICKFRAME.0;   // Same as `SIZE_BOX`.
        // const TILED_WINDOW = WindowsAndMessaging::WS_TILEDWINDOW.0; // Same as `OVERLAPPED_WINDOW`.
    }
}

impl Sealed for CommonWindowStyles {
    unsafe fn from_raw(raw: WINDOW_STYLE) -> Self {
        Self::from_bits_truncate(raw.0)
    }

    fn into_raw(self) -> WINDOW_STYLE {
        WINDOW_STYLE(self.bits())
    }
}

impl WindowStyles for CommonWindowStyles {}
