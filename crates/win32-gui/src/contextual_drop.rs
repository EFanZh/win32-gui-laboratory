use std::mem::ManuallyDrop;

pub trait ContextualDrop<C> {
    fn drop(&mut self, context: C);
}

pub struct ContextualDropGuard<C, T>
where
    T: ContextualDrop<C> + ?Sized,
{
    // We use `ManuallyDrop` here to provide ownership access to the context in `drop`.
    context: ManuallyDrop<C>,
    value: T,
}

impl<C, T> ContextualDropGuard<C, T>
where
    T: ContextualDrop<C>,
{
    pub unsafe fn new(context: C, value: T) -> Self {
        Self {
            context: ManuallyDrop::new(context),
            value,
        }
    }
}

impl<C, T> Drop for ContextualDropGuard<C, T>
where
    T: ContextualDrop<C> + ?Sized,
{
    fn drop(&mut self) {
        let context = unsafe { ManuallyDrop::take(&mut self.context) };

        self.value.drop(context);
    }
}
