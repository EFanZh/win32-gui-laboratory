use crate::components::WindowRef;
use crate::window_events::raw_event::RawEvent;

pub struct CloseEvent<'a> {
    repr: &'a RawEvent,
}

impl<'a> CloseEvent<'a> {
    pub(crate) unsafe fn ref_from_raw(raw: &'a RawEvent) -> Self {
        Self { repr: raw }
    }

    pub fn window(&self) -> WindowRef<'a> {
        self.repr.window()
    }
}
