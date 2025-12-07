#![allow(clippy::missing_safety_doc)]

use std::{ptr, slice};
use windows_core::PCWSTR;

#[doc(hidden)]
pub mod private {
    pub use windows_core::w;
}

pub struct CWStr {
    inner: [u16],
}

impl CWStr {
    pub unsafe fn from_raw<'a>(s: PCWSTR) -> &'a CWStr {
        unsafe {
            let length = s.len();
            let inner = slice::from_raw_parts(s.0, length + 1);

            &*(ptr::from_ref(inner) as *const Self)
        }
    }

    pub fn as_raw(&self) -> PCWSTR {
        PCWSTR(self.inner.as_ptr())
    }

    pub fn as_slice(&self) -> &[u16] {
        unsafe { self.inner.get_unchecked(..self.len()) }
    }

    pub fn is_empty(&self) -> bool {
        self.inner.len() == 1
    }

    pub fn len(&self) -> usize {
        self.inner.len() - 1
    }
}

#[macro_export]
macro_rules! w {
    ($s:literal) => {
        unsafe { $crate::CWStr::from_raw($crate::private::w!($s)) }
    };
}
