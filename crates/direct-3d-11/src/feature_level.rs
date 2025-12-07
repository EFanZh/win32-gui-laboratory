use windows::Win32::Graphics::Direct3D;

#[derive(Clone, Copy)]
#[repr(i32)]
pub enum FeatureLevel {
    Level1_0Generic = Direct3D::D3D_FEATURE_LEVEL_1_0_GENERIC.0,
    Level1_0Core = Direct3D::D3D_FEATURE_LEVEL_1_0_CORE.0,
    Level9_1 = Direct3D::D3D_FEATURE_LEVEL_9_1.0,
    Level9_2 = Direct3D::D3D_FEATURE_LEVEL_9_2.0,
    Level9_3 = Direct3D::D3D_FEATURE_LEVEL_9_3.0,
    Level10_0 = Direct3D::D3D_FEATURE_LEVEL_10_0.0,
    Level10_1 = Direct3D::D3D_FEATURE_LEVEL_10_1.0,
    Level11_0 = Direct3D::D3D_FEATURE_LEVEL_11_0.0,
    Level11_1 = Direct3D::D3D_FEATURE_LEVEL_11_1.0,
    Level12_0 = Direct3D::D3D_FEATURE_LEVEL_12_0.0,
    Level12_1 = Direct3D::D3D_FEATURE_LEVEL_12_1.0,
    Level12_2 = Direct3D::D3D_FEATURE_LEVEL_12_2.0,
}
