use std::convert::Infallible;
use std::marker::PhantomData;

pub struct SingleThreaded {
    _marker: PhantomData<*const ()>,
    _inner: Infallible,
}

pub struct MultiThreaded {
    _inner: Infallible,
}
