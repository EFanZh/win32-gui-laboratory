use self::private::Sealed;
use crate::WindowProcedure;
use crate::components::CommonWindowStyles;
use crate::errors::Result;
use crate::ffi;
use crate::linked_list::{Link, LinkedList};
use crate::window_event_handler::{OwnParamStrategy, WindowEventHandler};
use crate::window_events::{
    CloseEvent, CreateEvent, DestroyEvent, NonClientCreateEvent, PaintEvent, RawEvent, SizeEvent,
};
use crate::window_state::{WindowState, WindowStateWith};
use atl_thunk::AtlThunk;
use std::cell::Cell;
use std::ffi::c_void;
use std::marker::{PhantomData, PhantomPinned};
use std::mem::MaybeUninit;
use std::pin::Pin;
use std::ptr::{self, NonNull};
use std::{mem, pin};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging;

mod private {
    use super::{ScopedWindowStateData, ScopedWindowStateDataHeader};
    use stable_deref_trait::StableDeref;
    use std::ops::DerefMut;
    use std::pin::Pin;
    use std::ptr::NonNull;

    pub trait Sealed:
        StableDeref<Target = ScopedWindowStateData<Self::EventHandler>> + DerefMut + Sized
    {
        type EventHandler;

        unsafe fn from_raw(ptr: NonNull<ScopedWindowStateDataHeader>) -> Pin<Self>;

        unsafe fn ref_from_raw<'a>(
            ptr: NonNull<ScopedWindowStateDataHeader>,
        ) -> Pin<&'a ScopedWindowStateData<Self::EventHandler>>;

        fn into_raw(this: Pin<Self>) -> NonNull<ScopedWindowStateDataHeader>;
    }
}

thread_local! { static CREATING_WINDOW_STATE: Cell<Option<NonNull<ScopedWindowStateDataHeader>>> = const { Cell::new(None) }; }

pub struct ScopedWindowStateDataHeader {
    thunk: AtlThunk,         // Stores event handler.
    window: HWND,            // Window handle.
    link: MaybeUninit<Link>, // Stores linked list node of the owning window scope.
    _marker: PhantomPinned, // `thunk` will store a pointer to `self`, making this type self-referential.
}

impl ScopedWindowStateDataHeader {
    unsafe fn ref_from_link_ptr<'a>(ptr: NonNull<Link>) -> &'a Self {
        unsafe { ptr.cast().byte_sub(mem::offset_of!(Self, link)).as_ref() }
    }

    pub fn try_new() -> Result<Self> {
        Ok(Self {
            _marker: PhantomPinned,
            thunk: AtlThunk::try_new()?,
            window: HWND::default(),
            link: MaybeUninit::uninit(),
        })
    }

    unsafe fn init_thunk(mut ptr: NonNull<Self>, window_procedure: WindowProcedure) {
        unsafe {
            ptr.as_mut()
                .thunk
                .set_data(window_procedure, HWND(ptr.as_ptr().cast()))
        }
    }

    fn link_ptr(&self) -> NonNull<Link> {
        // Avoid creating references to `Link` to preserve pointer provenance.
        unsafe { NonNull::new_unchecked((&raw const self.link).cast_mut()).cast() }
    }
}

#[repr(C)] // For deterministic memory layout.
pub struct ScopedWindowStateData<H> {
    header: ScopedWindowStateDataHeader,
    event_handler: H,
}

impl<H> ScopedWindowStateData<H> {
    pub fn try_new(event_handler: H) -> Result<Self> {
        Ok(Self {
            header: ScopedWindowStateDataHeader::try_new()?,
            event_handler,
        })
    }

    unsafe fn init_thunk(self: Pin<&mut Self>, window_procedure: WindowProcedure) {
        unsafe {
            ScopedWindowStateDataHeader::init_thunk(
                NonNull::from(Pin::into_inner_unchecked(self)).cast(),
                window_procedure,
            )
        };
    }
}

pub trait ScopedWindowStateDataPtr: Sealed {}

impl<H> Sealed for &'_ mut ScopedWindowStateData<H> {
    type EventHandler = H;

    unsafe fn from_raw(ptr: NonNull<ScopedWindowStateDataHeader>) -> Pin<Self> {
        unsafe { mem::transmute(ptr) }
    }

    unsafe fn ref_from_raw<'a>(
        ptr: NonNull<ScopedWindowStateDataHeader>,
    ) -> Pin<&'a ScopedWindowStateData<Self::EventHandler>> {
        unsafe { mem::transmute(ptr) }
    }

    fn into_raw(this: Pin<Self>) -> NonNull<ScopedWindowStateDataHeader> {
        unsafe { mem::transmute(this) }
    }
}

impl<H> ScopedWindowStateDataPtr for &'_ mut ScopedWindowStateData<H> {}

impl<H> Sealed for Box<ScopedWindowStateData<H>> {
    type EventHandler = H;

    unsafe fn from_raw(ptr: NonNull<ScopedWindowStateDataHeader>) -> Pin<Self> {
        unsafe { mem::transmute(ptr) }
    }

    unsafe fn ref_from_raw<'a>(
        ptr: NonNull<ScopedWindowStateDataHeader>,
    ) -> Pin<&'a ScopedWindowStateData<Self::EventHandler>> {
        unsafe { mem::transmute(ptr) }
    }

    fn into_raw(this: Pin<Self>) -> NonNull<ScopedWindowStateDataHeader> {
        unsafe { mem::transmute(this) }
    }
}

impl<H> ScopedWindowStateDataPtr for Box<ScopedWindowStateData<H>> {}

pub struct ScopedWindowState<'scope, T>
where
    T: 'scope,
{
    _marker: PhantomData<&'scope ()>,
    data: Pin<T>,
}

impl<S> crate::window_state::Sealed for ScopedWindowState<'_, S>
where
    S: ScopedWindowStateDataPtr,
{
    fn window_procedure() -> WindowProcedure {
        initial_window_procedure
    }
}

impl<Styles, Param, OPS, State> crate::window_state::parameter::Sealed<Styles, Param, OPS>
    for ScopedWindowState<'_, State>
where
    State: ScopedWindowStateDataPtr<EventHandler: WindowEventHandler<Styles, Param, OPS>>,
    OPS: OwnParamStrategy,
{
    fn prepare_creating_window<W, E>(
        mut self,
        parameter: Param,
        f: impl FnOnce(*const c_void) -> Result<W, E>,
    ) -> Result<W, E> {
        unsafe {
            self.data
                .as_mut()
                .init_thunk(window_procedure::<State, Styles, Param, OPS>)
        };

        CREATING_WINDOW_STATE.set(Some(State::into_raw(self.data)));

        let cleanup = scopeguard::guard((), |()| {
            if let Some(state_ptr) = CREATING_WINDOW_STATE.take() {
                drop(unsafe { State::from_raw(state_ptr) });
            }
        });

        let mut parameter = Some(parameter);
        let result = f(ptr::from_mut(&mut parameter).cast());

        if result.is_ok() {
            mem::forget(cleanup);
        }

        result
    }
}

impl<H> WindowState for ScopedWindowState<'_, &'_ mut ScopedWindowStateData<H>> {}

impl<Param, OPS, H> WindowStateWith<CommonWindowStyles, Param, OPS>
    for ScopedWindowState<'_, &'_ mut ScopedWindowStateData<H>>
where
    H: WindowEventHandler<CommonWindowStyles, Param, OPS>,
    OPS: OwnParamStrategy,
{
}

impl<H> WindowState for ScopedWindowState<'_, Box<ScopedWindowStateData<H>>> {}

impl<Param, OPS, H> WindowStateWith<CommonWindowStyles, Param, OPS>
    for ScopedWindowState<'_, Box<ScopedWindowStateData<H>>>
where
    H: WindowEventHandler<CommonWindowStyles, Param, OPS>,
    OPS: OwnParamStrategy,
{
}

unsafe fn set_window_procedure(window: HWND, procedure: WindowProcedure) {
    unsafe {
        #[expect(clippy::transmutes_expressible_as_ptr_casts, reason = "by design")]
        WindowsAndMessaging::SetWindowLongPtrW(
            window,
            WindowsAndMessaging::GWLP_WNDPROC,
            mem::transmute::<WindowProcedure, isize>(procedure),
        )
    };
}

unsafe extern "system" fn initial_window_procedure(
    window: HWND,
    message: u32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    unsafe {
        let window_context_header = CREATING_WINDOW_STATE.take().unwrap_unchecked().as_mut();

        window_context_header.window = window;

        Link::link_to_prev(window_context_header.link_ptr());

        let working_window_procedure = window_context_header.thunk.as_window_procedure();

        set_window_procedure(window, working_window_procedure);

        working_window_procedure(
            window, // This value will be replaced by the state stored in the thunk, so any value will do here.
            message, w_param, l_param,
        )
    }
}

unsafe extern "system" fn window_procedure<State, Styles, Param, OPS>(
    state: HWND,
    message: u32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT
where
    State: ScopedWindowStateDataPtr<EventHandler: WindowEventHandler<Styles, Param, OPS>>,
    OPS: OwnParamStrategy,
{
    let state_ptr = unsafe { mem::transmute::<HWND, NonNull<ScopedWindowStateDataHeader>>(state) };
    let state = unsafe { State::ref_from_raw(state_ptr) };
    let raw_event = unsafe { RawEvent::new(state.header.window, message, w_param, l_param) };

    match message {
        WindowsAndMessaging::WM_CLOSE => {
            state
                .event_handler
                .on_close(unsafe { CloseEvent::ref_from_raw(&raw_event) });

            // We do not use the default handler because it will destroy the window, but the ownership of the window
            // either belong to its parent window, or the its owning `Window` object.

            return LRESULT(0);
        }
        WindowsAndMessaging::WM_CREATE => {
            if let Some(result) = state
                .event_handler
                .on_create(unsafe { CreateEvent::ref_from_raw(&raw_event) })
            {
                return result.as_raw();
            }
        }
        WindowsAndMessaging::WM_DESTROY => {
            if let Some(()) = state
                .event_handler
                .on_destroy(unsafe { DestroyEvent::ref_from_raw(&raw_event) })
            {
                return LRESULT(0);
            }
        }
        WindowsAndMessaging::WM_NCCREATE => {
            if let Some(result) = state
                .event_handler
                .on_non_client_create(unsafe { NonClientCreateEvent::ref_from_raw(&raw_event) })
            {
                return result.as_raw();
            }
        }
        WindowsAndMessaging::WM_NCDESTROY => {
            unsafe {
                Link::unlink(NonNull::new_unchecked(
                    state.header.link.as_ptr().cast_mut(),
                ));
            }

            drop(unsafe { State::from_raw(state_ptr) });

            return LRESULT(0);
        }
        WindowsAndMessaging::WM_PAINT => {
            if let Some(()) = state
                .event_handler
                .on_paint(unsafe { PaintEvent::ref_from_raw(&raw_event) })
            {
                return LRESULT(0);
            }
        }
        WindowsAndMessaging::WM_SIZE => {
            if let Some(()) = state
                .event_handler
                .on_resize(unsafe { SizeEvent::ref_from_raw(&raw_event) })
            {
                return LRESULT(0);
            }
        }
        _ => {}
    }

    raw_event.handle_default()
}

pub struct WindowScope<'scope, 'env>
where
    'env: 'scope,
{
    _marker: PhantomData<fn(&'scope &'env ())>,
    windows: LinkedList,
}

impl<'scope, 'env> WindowScope<'scope, 'env> {
    fn windows(&self) -> Pin<&LinkedList> {
        unsafe { Pin::new_unchecked(&self.windows) }
    }

    pub fn new_state<T>(&self, mut data: Pin<T>) -> ScopedWindowState<'scope, T>
    where
        T: ScopedWindowStateDataPtr + 'scope,
    {
        // SAFETY: We are not moving the window.
        unsafe { data.as_mut().get_unchecked_mut() }
            .header
            .link
            .write(self.windows().new_link());

        ScopedWindowState {
            _marker: PhantomData,
            data,
        }
    }
}

pub fn window_scope<'env, F, R>(f: F) -> R
where
    F: for<'scope> FnOnce(&'scope WindowScope<'scope, 'env>) -> R,
{
    let scope = pin::pin!(WindowScope {
        _marker: PhantomData,
        windows: LinkedList::new(),
    });

    let cleanup = || {
        let windows = scope.windows();

        while let Some(link) = unsafe { windows.pop_front() } {
            let window = unsafe { ScopedWindowStateDataHeader::ref_from_link_ptr(link) }.window;

            // We need to leak the window states because there might be cyclic ownership of windows through window
            // states. Calling destructors might cause double destroy of windows.
            unsafe { set_window_procedure(window, ffi::DefWindowProcW) };

            _ = unsafe { WindowsAndMessaging::DestroyWindow(window) };
        }
    };

    scopeguard::defer! { cleanup() };

    f(&scope)
}
