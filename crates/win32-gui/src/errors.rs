pub use windows::core::Error;

pub type Result<T, E = Error> = std::result::Result<T, E>;
