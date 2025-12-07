use self::private::Sealed;
use std::ffi::c_void;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ptr::{self, NonNull};
use windows::Win32::Graphics::Gdi::{self, HBRUSH, HGDIOBJ};

mod private {
    use windows::Win32::Graphics::Gdi::HBRUSH;

    pub trait Sealed {
        fn as_raw(&self) -> HBRUSH;
    }
}

pub trait BackgroundBrush: Sealed {}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(usize)]
pub enum SystemColorBrush {
    ActiveBorder = Gdi::COLOR_ACTIVEBORDER.0 as usize + 1,
    ActiveCaption = Gdi::COLOR_ACTIVECAPTION.0 as usize + 1,
    ApplicationWorkspace = Gdi::COLOR_APPWORKSPACE.0 as usize + 1,
    Background = Gdi::COLOR_BACKGROUND.0 as usize + 1,
    ButtonFace = Gdi::COLOR_BTNFACE.0 as usize + 1,
    ButtonShadow = Gdi::COLOR_BTNSHADOW.0 as usize + 1,
    ButtonText = Gdi::COLOR_BTNTEXT.0 as usize + 1,
    CaptionText = Gdi::COLOR_CAPTIONTEXT.0 as usize + 1,
    GrayText = Gdi::COLOR_GRAYTEXT.0 as usize + 1,
    Highlight = Gdi::COLOR_HIGHLIGHT.0 as usize + 1,
    HighlightText = Gdi::COLOR_HIGHLIGHTTEXT.0 as usize + 1,
    InactiveBorder = Gdi::COLOR_INACTIVEBORDER.0 as usize + 1,
    InactiveCaption = Gdi::COLOR_INACTIVECAPTION.0 as usize + 1,
    Menu = Gdi::COLOR_MENU.0 as usize + 1,
    MenuText = Gdi::COLOR_MENUTEXT.0 as usize + 1,
    ScrollBar = Gdi::COLOR_SCROLLBAR.0 as usize + 1,
    Window = Gdi::COLOR_WINDOW.0 as usize + 1,
    WindowFrame = Gdi::COLOR_WINDOWFRAME.0 as usize + 1,
    WindowText = Gdi::COLOR_WINDOWTEXT.0 as usize + 1,
}

impl Sealed for SystemColorBrush {
    fn as_raw(&self) -> HBRUSH {
        HBRUSH(ptr::with_exposed_provenance_mut(*self as usize))
    }
}

impl BackgroundBrush for SystemColorBrush {}

#[derive(Clone, Copy)]
pub struct BrushRef<'a> {
    _marker: PhantomData<&'a ()>,
    repr: NonNull<c_void>,
}

impl BrushRef<'_> {
    pub unsafe fn from_raw(handle: HBRUSH) -> Self {
        Self {
            _marker: PhantomData,
            repr: unsafe { NonNull::new_unchecked(handle.0) },
        }
    }

    pub fn as_raw(self) -> HBRUSH {
        HBRUSH(self.repr.as_ptr())
    }
}

pub struct Brush {
    handle: NonNull<c_void>,
}

impl Brush {
    pub fn as_raw(&self) -> HBRUSH {
        HBRUSH(self.handle.as_ptr())
    }

    pub fn as_ref(&self) -> BrushRef<'_> {
        unsafe { BrushRef::from_raw(self.as_raw()) }
    }

    pub unsafe fn from_raw(handle: HBRUSH) -> Self {
        Self {
            handle: unsafe { NonNull::new_unchecked(handle.0) },
        }
    }

    pub fn into_raw(self) -> HBRUSH {
        ManuallyDrop::new(self).as_raw()
    }
}

impl Drop for Brush {
    fn drop(&mut self) {
        unsafe { Gdi::DeleteObject(HGDIOBJ(self.as_raw().0)) }.unwrap();
    }
}

impl Sealed for Brush {
    fn as_raw(&self) -> HBRUSH {
        self.as_raw()
    }
}

impl BackgroundBrush for Brush {}

pub struct StockBrush {
    handle: NonNull<c_void>,
}

impl StockBrush {
    pub fn as_raw(&self) -> HBRUSH {
        HBRUSH(self.handle.as_ptr())
    }

    pub fn as_ref(&self) -> BrushRef<'_> {
        unsafe { BrushRef::from_raw(self.as_raw()) }
    }

    pub unsafe fn from_raw(handle: HBRUSH) -> Self {
        Self {
            handle: unsafe { NonNull::new_unchecked(handle.0) },
        }
    }

    pub fn into_raw(self) -> HBRUSH {
        ManuallyDrop::new(self).as_raw()
    }
}
