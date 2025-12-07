use std::marker::PhantomData;
use windows::Win32::Graphics::Direct3D11::ID3D11DeviceContext4;

#[repr(transparent)]
pub struct DeviceContext {
    _marker: PhantomData<*const ()>, // Not `Send` or `Sync`.
    inner: ID3D11DeviceContext4,
}
