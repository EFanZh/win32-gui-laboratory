use std::convert::Infallible;

pub trait Sealed {}

pub trait AllowBorrowedParam: Sealed {}
pub trait AllowOwnedParam: AllowBorrowedParam {}

pub struct NoParamAccess {
    _never: Infallible,
}

pub struct BorrowedParamAccess {
    _never: Infallible,
}

impl Sealed for BorrowedParamAccess {}
impl AllowBorrowedParam for BorrowedParamAccess {}

pub struct OwnedParamAccess {
    _never: Infallible,
}

impl Sealed for OwnedParamAccess {}
impl AllowBorrowedParam for OwnedParamAccess {}
impl AllowOwnedParam for OwnedParamAccess {}
