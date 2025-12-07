use crate::WindowProcedure;

pub trait Sealed {
    fn window_procedure() -> WindowProcedure;
}

pub trait WindowState: Sealed {}

pub mod parameter {
    use std::ffi::c_void;

    pub trait Sealed<Styles, Param, ParamAccessStrategy> {
        fn prepare_creating_window<W, E>(
            self,
            parameter: Param,
            f: impl FnOnce(*const c_void) -> Result<W, E>,
        ) -> Result<W, E>;
    }
}

pub trait WindowStateWith<Style, Param, ParamAccessStrategy>:
    WindowState + parameter::Sealed<Style, Param, ParamAccessStrategy>
{
}
