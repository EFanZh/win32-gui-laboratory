//! See <https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-wndclassexw>.

use crate::components::WindowClassStyles;
use crate::components::brush::BackgroundBrush;
use crate::components::cursor::CursorRef;
use crate::components::icon::IconRef;
use crate::components::instance::InstanceRef;
use crate::errors::Result;
use crate::window_state::WindowState;
use cwstr::CWStr;
use std::marker::PhantomData;
use std::num::NonZeroU16;
use std::{mem, ptr};
use windows::Win32::Foundation;
use windows::Win32::Graphics::Gdi::HBRUSH;
use windows::Win32::UI::WindowsAndMessaging::{
    self, HCURSOR, HICON, WNDCLASS_STYLES, WNDCLASSEXW, WNDPROC,
};
use windows::core::PCWSTR;

pub struct WindowClassRef<'a, S> {
    _marker: PhantomData<&'a S>,
    repr: NonZeroU16,
}

impl<'a, S> WindowClassRef<'a, S> {
    unsafe fn from_raw(handle: u16) -> Self {
        Self {
            _marker: PhantomData,
            repr: unsafe { NonZeroU16::new_unchecked(handle) },
        }
    }

    pub fn as_raw(self) -> u16 {
        self.repr.get()
    }
}

impl<S> Clone for WindowClassRef<'_, S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S> Copy for WindowClassRef<'_, S> {}

pub struct WindowClass<'a, S> {
    repr: WindowClassRef<'a, S>,
}

impl<'a, S> WindowClass<'a, S> {
    pub fn as_raw(&self) -> u16 {
        self.repr.as_raw()
    }

    pub fn as_ref(&self) -> WindowClassRef<'_, S> {
        unsafe { WindowClassRef::from_raw(self.as_raw()) }
    }
}

impl<'a, S> WindowClass<'a, S>
where
    S: WindowState,
{
    #[expect(clippy::too_many_arguments)]
    pub fn new<B>(
        styles: WindowClassStyles,
        class_extra: i32,
        window_extra: i32,
        icon: Option<IconRef<'a>>,
        cursor: Option<CursorRef<'a>>,
        background: Option<B>,
        menu_name: Option<&CWStr>,
        class_name: &CWStr,
        small_icon: Option<IconRef<'a>>,
    ) -> Result<Self>
    where
        B: BackgroundBrush,
    {
        #[expect(clippy::too_many_arguments)]
        unsafe fn inner(
            styles: WindowClassStyles,
            window_procedure: WNDPROC,
            class_extra: i32,
            window_extra: i32,
            icon: Option<IconRef<'_>>,
            cursor: Option<CursorRef<'_>>,
            background: HBRUSH,
            menu_name: Option<&CWStr>,
            class_name: &CWStr,
            small_icon: Option<IconRef<'_>>,
        ) -> Result<NonZeroU16> {
            let handle = unsafe {
                WindowsAndMessaging::RegisterClassExW(&WNDCLASSEXW {
                    cbSize: size_of::<WNDCLASSEXW>() as _,
                    style: WNDCLASS_STYLES(styles.bits()),
                    lpfnWndProc: window_procedure,
                    cbClsExtra: class_extra,
                    cbWndExtra: window_extra,
                    hInstance: InstanceRef::current().as_raw(),
                    hIcon: icon.map_or(HICON::default(), IconRef::as_raw),
                    hCursor: cursor.map_or(HCURSOR::default(), CursorRef::as_raw),
                    hbrBackground: background,
                    lpszMenuName: menu_name.map_or(PCWSTR::null(), CWStr::as_raw),
                    lpszClassName: class_name.as_raw(),
                    hIconSm: small_icon.map_or(HICON::default(), IconRef::as_raw),
                })
            };

            NonZeroU16::new(handle).ok_or_else(|| unsafe { Foundation::GetLastError() }.into())
        }

        unsafe {
            inner(
                styles,
                Some(S::window_procedure()),
                class_extra,
                window_extra,
                icon,
                cursor,
                background.as_ref().map_or(HBRUSH::default(), B::as_raw),
                menu_name,
                class_name,
                small_icon,
            )
            .map(|handle| {
                mem::forget(background); // The window will take ownership of the background brush on success.

                Self {
                    repr: WindowClassRef::from_raw(handle.get()),
                }
            })
        }
    }
}

impl<S> Drop for WindowClass<'_, S> {
    fn drop(&mut self) {
        unsafe {
            _ = WindowsAndMessaging::UnregisterClassW(
                PCWSTR(ptr::without_provenance(usize::from(self.as_raw()))),
                Some(InstanceRef::current().as_raw()),
            );
        }
    }
}
