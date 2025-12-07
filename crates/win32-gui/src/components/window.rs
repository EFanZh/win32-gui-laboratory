use crate::components::device_context::DeviceContextRef;
use crate::components::instance::InstanceRef;
use crate::components::window_class::WindowClassRef;
use crate::components::{ExtendedWindowStyles, MenuRef, WindowStyles};
use crate::errors::Result;
use crate::window_state::WindowStateWith;
use cwstr::CWStr;
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, Win32WindowHandle, WindowHandle,
};
use std::ffi::c_void;
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::num::NonZeroIsize;
use std::ptr::{self, NonNull};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{self, BLENDFUNCTION};
use windows::Win32::UI::WindowsAndMessaging::{
    self, HMENU, LAYERED_WINDOW_ATTRIBUTES_FLAGS, SHOW_WINDOW_CMD, UPDATE_LAYERED_WINDOW_FLAGS,
    WINDOW_EX_STYLE, WINDOW_STYLE,
};
use windows::core::{BOOL, PCWSTR};

#[derive(Clone, Copy)]
pub struct WindowRef<'a> {
    _marker: PhantomData<&'a ()>,
    handle: NonNull<c_void>,
}

impl WindowRef<'_> {
    pub unsafe fn from_raw(handle: HWND) -> Self {
        Self {
            _marker: PhantomData,
            handle: unsafe { NonNull::new_unchecked(handle.0) },
        }
    }

    pub fn as_raw(self) -> HWND {
        HWND(self.handle.as_ptr())
    }

    pub fn begin_paint_with<R>(
        self,
        f: impl FnOnce(DeviceContextRef, bool, RECT) -> R,
    ) -> Option<R> {
        unsafe {
            let mut paint_struct = MaybeUninit::uninit();
            let dc = Gdi::BeginPaint(self.as_raw(), paint_struct.as_mut_ptr());

            if dc.0.is_null() {
                return None;
            }

            let paint_struct = paint_struct.assume_init();

            scopeguard::defer! { let _ = Gdi::EndPaint(self.as_raw(), &paint_struct); }

            Some(f(
                DeviceContextRef::from_raw(dc),
                paint_struct.fErase.0 != 0,
                paint_struct.rcPaint,
            ))
        }
    }

    pub fn instance(&self) -> InstanceRef<'_> {
        unsafe {
            let handle = WindowsAndMessaging::GetWindowLongPtrW(
                self.as_raw(),
                WindowsAndMessaging::GWLP_HINSTANCE,
            );

            InstanceRef::from_raw(HINSTANCE(handle as _))
        }
    }

    pub fn set_layered_window_attributes(
        self,
        key: COLORREF,
        alpha: u8,
        flags: LAYERED_WINDOW_ATTRIBUTES_FLAGS,
    ) -> Result<()> {
        unsafe { WindowsAndMessaging::SetLayeredWindowAttributes(self.as_raw(), key, alpha, flags) }
    }

    #[expect(clippy::too_many_arguments, reason = "by design")]
    pub fn update_layered_window(
        self,
        destination_dc: Option<DeviceContextRef>,
        destination_position: Option<&POINT>,
        size: Option<&SIZE>,
        source_dc: Option<DeviceContextRef>,
        source_position: Option<&POINT>,
        key: COLORREF,
        blend: Option<&BLENDFUNCTION>,
        flags: UPDATE_LAYERED_WINDOW_FLAGS,
    ) -> Result<()> {
        unsafe {
            WindowsAndMessaging::UpdateLayeredWindow(
                self.as_raw(),
                destination_dc.map(DeviceContextRef::as_raw),
                destination_position.map(ptr::from_ref),
                size.map(ptr::from_ref),
                source_dc.map(DeviceContextRef::as_raw),
                source_position.map(ptr::from_ref),
                key,
                blend.map(ptr::from_ref),
                flags,
            )
        }
    }

    pub fn show_window(self, command: SHOW_WINDOW_CMD) -> BOOL {
        unsafe { WindowsAndMessaging::ShowWindow(self.as_raw(), command) }
    }
}

impl HasDisplayHandle for WindowRef<'_> {
    fn display_handle(&self) -> Result<DisplayHandle<'_>, HandleError> {
        Ok(DisplayHandle::windows())
    }
}

impl HasWindowHandle for WindowRef<'_> {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        unsafe {
            let mut raw_handle =
                Win32WindowHandle::new(NonZeroIsize::new_unchecked(self.handle.as_ptr() as _));

            raw_handle.hinstance =
                Some(NonZeroIsize::new_unchecked(self.instance().as_raw().0 as _));

            Ok(WindowHandle::borrow_raw(raw_handle.into()))
        }
    }
}

pub struct Window<'a> {
    _marker: PhantomData<&'a ()>,
    handle: NonNull<c_void>,
}

impl<'a> Window<'a> {
    pub const USE_DEFAULT: i32 = WindowsAndMessaging::CW_USEDEFAULT;

    #[allow(clippy::too_many_arguments)]
    unsafe fn new_inner<Styles, Param, ParamAccessStrategy, State>(
        extended_styles: ExtendedWindowStyles,
        class: WindowClassRef<'a, State>,
        name: &CWStr,
        styles: Styles,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Option<WindowRef<'a>>,
        menu_or_id: HMENU,
        state: State,
        parameter: Param,
        forced_styles: WINDOW_STYLE,
    ) -> Result<Window<'a>>
    where
        Styles: WindowStyles,
        State: WindowStateWith<Styles, Param, ParamAccessStrategy> + 'a,
    {
        state.prepare_creating_window(parameter, |parameter| unsafe {
            WindowsAndMessaging::CreateWindowExW(
                WINDOW_EX_STYLE(extended_styles.bits()),
                PCWSTR(class.as_raw() as _),
                name.as_raw(),
                styles.into_raw() | forced_styles,
                x,
                y,
                width,
                height,
                parent.map(WindowRef::as_raw),
                Some(menu_or_id),
                Some(InstanceRef::current().as_raw()),
                Some(parameter),
            )
            .map(|handle| Window::from_raw(handle))
        })
    }

    #[expect(clippy::too_many_arguments)]
    pub fn new_with<Styles, Param, ParamAccessStrategy, State>(
        extended_styles: ExtendedWindowStyles,
        class: WindowClassRef<'a, State>,
        name: &CWStr,
        styles: Styles,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Option<WindowRef<'a>>,
        menu: Option<MenuRef<'a>>,
        state: State,
        parameter: Param,
    ) -> Result<Window<'a>>
    where
        Styles: WindowStyles,
        State: WindowStateWith<Styles, Param, ParamAccessStrategy> + 'a,
    {
        unsafe {
            Self::new_inner(
                extended_styles,
                class,
                name,
                styles,
                x,
                y,
                width,
                height,
                parent,
                menu.map_or(HMENU::default(), MenuRef::as_raw),
                state,
                parameter,
                WINDOW_STYLE(0),
            )
        }
    }

    #[expect(clippy::too_many_arguments)]
    pub fn new<Styles, Param, ParamAccessStrategy, State>(
        extended_styles: ExtendedWindowStyles,
        class: WindowClassRef<'a, State>,
        name: &CWStr,
        styles: Styles,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: Option<WindowRef<'a>>,
        menu: Option<MenuRef<'a>>,
        state: State,
    ) -> Result<Window<'a>>
    where
        Styles: WindowStyles,
        Param: Default,
        State: WindowStateWith<Styles, Param, ParamAccessStrategy> + 'a,
    {
        Self::new_with(
            extended_styles,
            class,
            name,
            styles,
            x,
            y,
            width,
            height,
            parent,
            menu,
            state,
            Param::default(),
        )
    }

    #[expect(clippy::too_many_arguments)]
    pub fn new_child_with<Styles, Param, ParamAccessStrategy, State>(
        extended_styles: ExtendedWindowStyles,
        class: WindowClassRef<'a, State>,
        name: &CWStr,
        styles: Styles,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: WindowRef<'a>,
        id: u16,
        state: State,
        parameter: Param,
    ) -> Result<Window<'a>>
    where
        Styles: WindowStyles,
        State: WindowStateWith<Styles, Param, ParamAccessStrategy> + 'a,
    {
        unsafe {
            Self::new_inner(
                extended_styles,
                class,
                name,
                styles,
                x,
                y,
                width,
                height,
                Some(parent),
                HMENU(ptr::with_exposed_provenance_mut(usize::from(id))),
                state,
                parameter,
                WindowsAndMessaging::WS_CHILD,
            )
        }
    }

    #[expect(clippy::too_many_arguments)]
    pub fn new_child<State, Styles, Param, ParamAccessStrategy>(
        extended_styles: ExtendedWindowStyles,
        class: WindowClassRef<'a, State>,
        name: &CWStr,
        styles: Styles,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        parent: WindowRef<'a>,
        id: u16,
        state: State,
    ) -> Result<Window<'a>>
    where
        Styles: WindowStyles,
        Param: Default,
        State: WindowStateWith<Styles, Param, ParamAccessStrategy> + 'a,
    {
        Self::new_child_with(
            extended_styles,
            class,
            name,
            styles,
            x,
            y,
            width,
            height,
            parent,
            id,
            state,
            Param::default(),
        )
    }

    pub unsafe fn from_raw(handle: HWND) -> Self {
        Self {
            _marker: PhantomData,
            handle: unsafe { NonNull::new_unchecked(handle.0) },
        }
    }

    pub fn as_raw(&self) -> HWND {
        HWND(self.handle.as_ptr())
    }

    pub fn as_ref(&self) -> WindowRef<'_> {
        unsafe { WindowRef::from_raw(self.as_raw()) }
    }
}

impl Drop for Window<'_> {
    fn drop(&mut self) {
        unsafe { WindowsAndMessaging::DestroyWindow(self.as_raw()) }.unwrap();
    }
}
