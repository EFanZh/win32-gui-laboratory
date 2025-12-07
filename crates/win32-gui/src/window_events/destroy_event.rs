use crate::components::WindowRef;
use crate::window_events::raw_event::RawEvent;

pub struct DestroyEvent<'a> {
    repr: &'a RawEvent,
}

impl<'a> DestroyEvent<'a> {
    pub(crate) unsafe fn ref_from_raw(raw: &'a RawEvent) -> Self {
        Self { repr: raw }
    }

    pub fn handle_default(&self) {
        self.repr.handle_default();
    }

    pub fn window(&self) -> WindowRef<'a> {
        self.repr.window()
    }
}
