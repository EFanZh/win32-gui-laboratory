pub use self::own_param_strategy::{OwnParamOnCreate, OwnParamOnNonClientCreate, OwnParamStrategy};
use crate::components::CommonWindowStyles;
use crate::window_events::{
    CloseEvent, CreateEvent, CreateResult, DestroyEvent, NonClientCreateEvent,
    NonClientCreateResult, PaintEvent, SizeEvent,
};

mod param_access {}

mod own_param_strategy {
    use crate::window_events::{BorrowedParamAccess, NoParamAccess, OwnedParamAccess};
    use std::convert::Infallible;

    pub trait Sealed {}

    pub trait OwnParamStrategy: Sealed {
        type NonClientCreateParamAccess;
        type CreateParamAccess;
    }

    pub struct OwnParamOnNonClientCreate {
        _never: Infallible,
    }

    impl Sealed for OwnParamOnNonClientCreate {}

    impl OwnParamStrategy for OwnParamOnNonClientCreate {
        type NonClientCreateParamAccess = OwnedParamAccess;
        type CreateParamAccess = NoParamAccess;
    }

    pub struct OwnParamOnCreate {
        _never: Infallible,
    }

    impl Sealed for OwnParamOnCreate {}

    impl OwnParamStrategy for OwnParamOnCreate {
        type NonClientCreateParamAccess = BorrowedParamAccess;
        type CreateParamAccess = OwnedParamAccess;
    }
}

#[expect(unused_variables, reason = "by design")]
pub trait WindowEventHandler<Styles = CommonWindowStyles, Param = (), OPS = OwnParamOnCreate>
where
    OPS: OwnParamStrategy,
{
    #[inline(always)]
    fn on_close(&self, event: CloseEvent<'_>) -> Option<()> {
        None
    }

    #[inline(always)]
    fn on_create(
        &self,
        event: CreateEvent<'_, Styles, Param, OPS::CreateParamAccess>,
    ) -> Option<CreateResult> {
        None
    }

    #[inline(always)]
    fn on_destroy(&self, event: DestroyEvent<'_>) -> Option<()> {
        None
    }

    #[inline(always)]
    fn on_non_client_create(
        &self,
        event: NonClientCreateEvent<'_, Styles, Param, OPS::NonClientCreateParamAccess>,
    ) -> Option<NonClientCreateResult> {
        None
    }

    #[inline(always)]
    fn on_paint(&self, event: PaintEvent<'_>) -> Option<()> {
        None
    }

    #[inline(always)]
    fn on_resize(&self, event: SizeEvent<'_>) -> Option<()> {
        None
    }
}
