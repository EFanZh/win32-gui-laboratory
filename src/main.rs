// #![windows_subsystem = "windows"]

use direct_2d::CreationProperties;

use dxgi::SingleThreaded;
use std::pin;
use win32_gui::components::{
    CommonWindowStyles, ExtendedWindowStyles, SystemColorBrush, Window, WindowClass,
    WindowClassStyles,
};
use win32_gui::errors::Result;
use win32_gui::window_events::CloseEvent;
use win32_gui::{EventLoop, ScopedWindowStateData, WindowEventHandler};

struct MainWindowHandler;

impl WindowEventHandler for MainWindowHandler {
    fn on_close(&self, _: CloseEvent) -> Option<()> {
        EventLoop::post_quit_message(0);

        Some(())
    }
}

fn main() -> Result<()> {
    let dxgi_factory = dxgi::Factory::new(dxgi::CreateFactoryFlags::empty())?;
    let adapter = dxgi_factory.enum_adapters(0)?;

    println!("w");

    let device = direct_3d_11::Device::new::<direct_3d_11::Device<SingleThreaded>>(
        Some(&adapter),
        direct_3d::DriverType::Unknown,
        direct_3d_11::CreateDeviceFlags::BGRA_SUPPORT,
        None,
    )?;

    println!("x");

    let dxgi_device = device.as_dxgi_device();

    println!("y");

    let direct_2d_device = direct_2d::Device::new(
        &dxgi_device,
        Some(&CreationProperties::<SingleThreaded>::new(
            direct_2d::DebugLevel::None,
            direct_2d::DeviceContextOptions::NONE,
        )),
    )?;

    let direct_composition_device = direct_composition::device::Device::new(&direct_2d_device)?;

    let class = WindowClass::new(
        WindowClassStyles::HORIZONTAL_REDRAW | WindowClassStyles::VERTICAL_REDRAW,
        0,
        0,
        None,
        None,
        Some(SystemColorBrush::WindowText),
        None,
        cwstr::w!("Demo"),
        None,
    )?;

    let window_state_data = pin::pin!(ScopedWindowStateData::try_new(MainWindowHandler)?);

    win32_gui::window_scope(|scope| {
        let _window_1 = Window::new(
            ExtendedWindowStyles::OVERLAPPED_WINDOW,
            class.as_ref(),
            cwstr::w!("Demo"),
            CommonWindowStyles::OVERLAPPED_WINDOW | CommonWindowStyles::VISIBLE,
            Window::USE_DEFAULT,
            Window::USE_DEFAULT,
            Window::USE_DEFAULT,
            Window::USE_DEFAULT,
            None,
            None,
            scope.new_state(window_state_data),
        )?;

        EventLoop::new().run()
    })?;

    Ok(())
}
