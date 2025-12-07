//! See <https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles>.

use windows::Win32::UI::WindowsAndMessaging;

bitflags::bitflags! {
    pub struct ExtendedWindowStyles: u32 {
        const ACCEPT_FILES = WindowsAndMessaging::WS_EX_ACCEPTFILES.0;
        const APPLICATION_WINDOW = WindowsAndMessaging::WS_EX_APPWINDOW.0;
        const CLIENT_EDGE = WindowsAndMessaging::WS_EX_CLIENTEDGE.0;
        const COMPOSITED = WindowsAndMessaging::WS_EX_COMPOSITED.0;
        const CONTEXT_HELP = WindowsAndMessaging::WS_EX_CONTEXTHELP.0;
        const CONTROL_PARENT = WindowsAndMessaging::WS_EX_CONTROLPARENT.0;
        const DIALOG_MODAL_FRAME = WindowsAndMessaging::WS_EX_DLGMODALFRAME.0;
        const LAYERED = WindowsAndMessaging::WS_EX_LAYERED.0;
        const LAYOUT_RTL = WindowsAndMessaging::WS_EX_LAYOUTRTL.0;
        const LEFT = WindowsAndMessaging::WS_EX_LEFT.0;
        const LEFT_SCROLL_BAR = WindowsAndMessaging::WS_EX_LEFTSCROLLBAR.0;
        const LTR_READING = WindowsAndMessaging::WS_EX_LTRREADING.0;
        const NO_ACTIVATE = WindowsAndMessaging::WS_EX_NOACTIVATE.0;
        const NO_INHERIT_LAYOUT = WindowsAndMessaging::WS_EX_NOINHERITLAYOUT.0;
        const NO_PARENT_NOTIFY = WindowsAndMessaging::WS_EX_NOPARENTNOTIFY.0;
        const NO_REDIRECTION_BITMAP = WindowsAndMessaging::WS_EX_NOREDIRECTIONBITMAP.0;
        const OVERLAPPED_WINDOW = WindowsAndMessaging::WS_EX_OVERLAPPEDWINDOW.0;
        const PALETTE_WINDOW = WindowsAndMessaging::WS_EX_PALETTEWINDOW.0;
        const RIGHT = WindowsAndMessaging::WS_EX_RIGHT.0;
        const RIGHT_SCROLLBAR = WindowsAndMessaging::WS_EX_RIGHTSCROLLBAR.0;
        const RTL_READING = WindowsAndMessaging::WS_EX_RTLREADING.0;
        const STATIC_EDGE = WindowsAndMessaging::WS_EX_STATICEDGE.0;
        const TOOL_WINDOW = WindowsAndMessaging::WS_EX_TOOLWINDOW.0;
        const TOP_MOST = WindowsAndMessaging::WS_EX_TOPMOST.0;
        const TRANSPARENT = WindowsAndMessaging::WS_EX_TRANSPARENT.0;
        const WINDOW_EDGE = WindowsAndMessaging::WS_EX_WINDOWEDGE.0;

        // This affects the meaning of the `param` argument of creating window, needs to be handled specially.
        // const MDI_CHILD = WindowsAndMessaging::WS_EX_MDICHILD.0;
    }
}
