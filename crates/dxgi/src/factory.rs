use crate::Adapter;
use windows::Win32::Graphics::Dxgi::{self, DXGI_CREATE_FACTORY_FLAGS, IDXGIFactory7};
use windows::core::{Interface, Result};

bitflags::bitflags! {
    #[derive(Clone, Copy, Debug)]
    pub struct CreateFactoryFlags: u32 {
        const DEBUG = Dxgi::DXGI_CREATE_FACTORY_DEBUG.0;
    }
}

#[repr(transparent)]
pub struct Factory {
    inner: IDXGIFactory7,
}

impl Factory {
    pub fn new(flags: CreateFactoryFlags) -> Result<Self> {
        unsafe { Dxgi::CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(flags.bits())) }
            .map(|inner| Self { inner })
    }

    pub fn enum_adapters(&self, adapter: u32) -> Result<Adapter> {
        Ok(Adapter::from_inner(
            unsafe { self.inner.EnumAdapters1(adapter) }?.cast()?,
        ))
    }
}
