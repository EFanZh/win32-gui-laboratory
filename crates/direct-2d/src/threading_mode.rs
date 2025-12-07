use dxgi::{MultiThreaded, SingleThreaded};
use windows::Win32::Graphics::Direct2D::{self, D2D1_THREADING_MODE};

pub trait Sealed {
    const THREADING_MODE: D2D1_THREADING_MODE;
}

pub trait ThreadingMode: Sealed {}

impl Sealed for SingleThreaded {
    const THREADING_MODE: D2D1_THREADING_MODE = Direct2D::D2D1_THREADING_MODE_SINGLE_THREADED;
}

impl ThreadingMode for SingleThreaded {}

impl Sealed for MultiThreaded {
    const THREADING_MODE: D2D1_THREADING_MODE = Direct2D::D2D1_THREADING_MODE_MULTI_THREADED;
}

impl ThreadingMode for MultiThreaded {}
