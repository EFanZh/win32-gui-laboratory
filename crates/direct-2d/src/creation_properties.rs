use crate::debug_level::DebugLevel;
use crate::device_context_options::DeviceContextOptions;
use crate::threading_mode::ThreadingMode;
use std::marker::PhantomData;
use windows::Win32::Graphics::Direct2D::{D2D1_CREATION_PROPERTIES, D2D1_DEVICE_CONTEXT_OPTIONS};

#[repr(transparent)]
pub struct CreationProperties<T> {
    _marker: PhantomData<fn() -> T>,
    inner: D2D1_CREATION_PROPERTIES,
}

impl<T> CreationProperties<T> {
    pub fn new(debug_level: DebugLevel, options: DeviceContextOptions) -> Self
    where
        T: ThreadingMode,
    {
        Self {
            _marker: PhantomData,
            inner: D2D1_CREATION_PROPERTIES {
                threadingMode: T::THREADING_MODE,
                debugLevel: debug_level.as_raw(),
                options: D2D1_DEVICE_CONTEXT_OPTIONS(options.bits()),
            },
        }
    }

    pub(crate) fn as_raw(&self) -> *const D2D1_CREATION_PROPERTIES {
        &self.inner
    }
}
