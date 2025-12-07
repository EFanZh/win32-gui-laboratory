#![allow(clippy::missing_safety_doc)]

pub use crate::contextual_drop::{ContextualDrop, ContextualDropGuard};
pub use crate::event_loop::EventLoop;
pub use crate::scoped_window::{
    ScopedWindowState, ScopedWindowStateData, ScopedWindowStateDataPtr, WindowScope, window_scope,
};
pub use crate::window_event_handler::{
    OwnParamOnCreate, OwnParamOnNonClientCreate, OwnParamStrategy, WindowEventHandler,
};
pub use crate::window_state::{WindowState, WindowStateWith};
use windows::Win32::UI::WindowsAndMessaging::WNDPROC;

pub mod components;
mod contextual_drop;
pub mod errors;
mod event_loop;
mod ffi;
mod linked_list;
mod scoped_window;
mod window_event_handler;
pub mod window_events;
mod window_state;

type WindowProcedure = <WNDPROC as IntoIterator>::Item;
