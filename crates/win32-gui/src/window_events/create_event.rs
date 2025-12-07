use crate::components::{CreateStruct, WindowRef};
use crate::window_events::param_access::{AllowBorrowedParam, AllowOwnedParam};
use crate::window_events::raw_event::RawEvent;
use cwstr::CWStr;
use std::marker::PhantomData;
use std::ptr;
use windows::Win32::Foundation::LRESULT;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(isize)]
pub enum CreateResult {
    Cancel = -1,
    Continue = 0,
}

impl CreateResult {
    pub(crate) fn as_raw(self) -> LRESULT {
        LRESULT(self as _)
    }
}

pub struct CreateEvent<'a, Styles, Param, ParamAccess> {
    _marker: PhantomData<(Styles, Param, ParamAccess)>,
    repr: &'a RawEvent,
}

impl<'a, Styles, Param, ParamAccess> CreateEvent<'a, Styles, Param, ParamAccess>
where
    Styles: 'a,
{
    pub unsafe fn ref_from_raw(raw: &'a RawEvent) -> Self {
        Self {
            _marker: PhantomData,
            repr: raw,
        }
    }

    fn create_struct(&self) -> &'a CreateStruct<Styles> {
        unsafe {
            CreateStruct::ref_from_raw(&*ptr::with_exposed_provenance(
                self.repr.l_param.0.cast_unsigned(),
            ))
        }
    }

    pub fn handle_default(&self) {
        self.repr.handle_default();
    }

    pub fn into_parameter(self) -> Param
    where
        ParamAccess: AllowOwnedParam,
    {
        unsafe {
            (*self.create_struct().create_params().cast::<Option<Param>>())
                .take()
                .unwrap_unchecked()
        }
    }

    pub fn parameter(&self) -> &Param
    where
        ParamAccess: AllowBorrowedParam,
    {
        unsafe {
            (*self.create_struct().create_params().cast::<Option<Param>>())
                .as_ref()
                .unwrap_unchecked()
        }
    }

    pub fn parameter_mut(&mut self) -> &mut Param
    where
        ParamAccess: AllowBorrowedParam,
    {
        unsafe {
            (*self.create_struct().create_params().cast::<Option<Param>>())
                .as_mut()
                .unwrap_unchecked()
        }
    }

    pub fn parent_window(&self) -> Option<WindowRef<'a>> {
        self.create_struct().parent_window()
    }

    pub fn width(&self) -> i32 {
        self.create_struct().width()
    }

    pub fn height(&self) -> i32 {
        self.create_struct().height()
    }

    pub fn x(&self) -> i32 {
        self.create_struct().x()
    }

    pub fn y(&self) -> i32 {
        self.create_struct().y()
    }

    pub fn name(&self) -> &'a CWStr {
        self.create_struct().name()
    }

    pub fn window(&self) -> WindowRef<'a> {
        self.repr.window()
    }
}
