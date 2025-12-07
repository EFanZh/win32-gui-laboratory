use dxgi::{MultiThreaded, SingleThreaded};
use windows::Win32::Graphics::Direct3D11::{self, D3D11_CREATE_DEVICE_FLAG};

pub trait Sealed {
    const CREATE_DEVICE_FLAGS: D3D11_CREATE_DEVICE_FLAG;
}

pub trait ThreadingMode: Sealed {}

impl Sealed for SingleThreaded {
    const CREATE_DEVICE_FLAGS: D3D11_CREATE_DEVICE_FLAG =
        Direct3D11::D3D11_CREATE_DEVICE_SINGLETHREADED;
}

impl ThreadingMode for SingleThreaded {}

impl Sealed for MultiThreaded {
    const CREATE_DEVICE_FLAGS: D3D11_CREATE_DEVICE_FLAG = D3D11_CREATE_DEVICE_FLAG(0);
}

impl ThreadingMode for MultiThreaded {}
