pub use self::create_device_result::CreateDeviceResult;
use crate::create_device_flags::CreateDeviceFlags;
use crate::feature_level::FeatureLevel;
use crate::threading_mode::ThreadingMode;
use direct_3d::DriverType;
use dxgi::Adapter;
use std::marker::PhantomData;
use std::ptr;
use std::slice;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE;
use windows::Win32::Graphics::Direct3D11::{self, D3D11_CREATE_DEVICE_FLAG, ID3D11Device5};
use windows::Win32::Graphics::Dxgi::{IDXGIAdapter, IDXGIDevice4};
use windows::core::{Interface, Result};

mod create_device_result {
    use super::Device;
    use crate::device_context::DeviceContext;
    use direct_3d::FeatureLevel;
    use std::mem::MaybeUninit;
    use std::ptr;

    #[allow(clippy::missing_safety_doc)]
    pub unsafe trait Sealed<T> {
        type Uninit;

        fn uninit() -> Self::Uninit;

        fn get_args(
            uninit: &mut Self::Uninit,
        ) -> (*mut Device<T>, *mut FeatureLevel, *mut DeviceContext);

        unsafe fn assume_init(uninit: Self::Uninit) -> Self;
    }

    pub trait CreateDeviceResult<T>: Sealed<T> {}

    unsafe impl<T> Sealed<T> for Device<T> {
        type Uninit = MaybeUninit<Self>;

        fn uninit() -> Self::Uninit {
            MaybeUninit::uninit()
        }

        fn get_args(
            uninit: &mut Self::Uninit,
        ) -> (*mut Device<T>, *mut FeatureLevel, *mut DeviceContext) {
            (uninit.as_mut_ptr(), ptr::null_mut(), ptr::null_mut())
        }

        unsafe fn assume_init(uninit: Self::Uninit) -> Self {
            unsafe { uninit.assume_init() }
        }
    }

    impl<T> CreateDeviceResult<T> for Device<T> {}
}

#[repr(transparent)]
pub struct Device<T> {
    _marker: PhantomData<T>,
    inner: ID3D11Device5,
}

impl<T> Device<T> {
    #[allow(clippy::new_ret_no_self)]
    pub fn new<R>(
        adapter: Option<&Adapter>,
        driver_type: DriverType,
        flags: CreateDeviceFlags,
        feature_levels: Option<&[FeatureLevel]>,
    ) -> Result<R>
    where
        T: ThreadingMode,
        R: CreateDeviceResult<T>,
    {
        let mut result = R::uninit();
        let (out_device, out_feature_level, out_immediate_context) = R::get_args(&mut result);

        unsafe {
            Direct3D11::D3D11CreateDevice::<Option<&IDXGIAdapter>>(
                IDXGIAdapter::from_raw_borrowed(&adapter.map_or(ptr::null_mut(), Adapter::as_raw)),
                D3D_DRIVER_TYPE(driver_type.as_raw()),
                HMODULE(ptr::null_mut()),
                D3D11_CREATE_DEVICE_FLAG(flags.bits()) | T::CREATE_DEVICE_FLAGS,
                feature_levels.map(|feature_levels| {
                    slice::from_raw_parts(feature_levels.as_ptr().cast(), feature_levels.len())
                }),
                Direct3D11::D3D11_SDK_VERSION,
                Some(out_device.cast()),
                Some(out_feature_level.cast()),
                Some(out_immediate_context.cast()),
            )
            .map(|()| R::assume_init(result))
        }
    }

    pub fn as_dxgi_device(&self) -> dxgi::Device<T> {
        let result = self.inner.cast::<IDXGIDevice4>().unwrap();

        unsafe { dxgi::Device::from_raw(result.into_raw()) }
    }
}
