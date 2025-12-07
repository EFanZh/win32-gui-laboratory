use std::cell::Cell;
use std::marker::PhantomPinned;
use std::pin::Pin;
use std::ptr::NonNull;

pub struct Link {
    _marker: PhantomPinned,
    prev: Cell<NonNull<Cell<Option<NonNull<Self>>>>>,
    next: Cell<Option<NonNull<Self>>>,
}

impl Link {
    pub unsafe fn link_to_prev(this: NonNull<Self>) {
        unsafe {
            let this_ref = this.as_ref();
            let prev = this_ref.prev.get().as_ref();
            let next = prev.get();

            if let Some(next) = next {
                this_ref.next.set(Some(next));
                next.as_ref().prev.set(NonNull::from(&this_ref.next));
            }

            prev.set(Some(this));
        }
    }

    pub unsafe fn unlink(this: NonNull<Self>) {
        unsafe {
            let this_ref = this.as_ref();
            let prev = this_ref.prev.get();
            let next = this_ref.next.get();

            if let Some(next) = next {
                next.as_ref().prev.set(prev);
            }

            prev.as_ref().set(next);
        }
    }
}

#[repr(transparent)]
pub struct LinkedList {
    _marker: PhantomPinned,
    head: Cell<Option<NonNull<Link>>>,
}

impl LinkedList {
    pub fn new() -> Self {
        Self {
            _marker: PhantomPinned,
            head: Cell::new(None),
        }
    }

    pub fn new_link(self: Pin<&Self>) -> Link {
        Link {
            _marker: PhantomPinned,
            prev: Cell::new(NonNull::from(&self.head)),
            next: Cell::new(None),
        }
    }

    pub unsafe fn pop_front(&self) -> Option<NonNull<Link>> {
        self.head
            .get()
            .inspect(|&first| unsafe { Link::unlink(first) })
    }
}

#[cfg(test)]
mod tests {
    use super::LinkedList;
    use crate::linked_list::Link;
    use std::pin;
    use std::ptr::NonNull;

    unsafe fn verify_linked_list(linked_list: &LinkedList) -> usize {
        let mut node = &linked_list.head;
        let mut length = 0;

        while let Some(next) = node.get() {
            let next = unsafe { next.as_ref() };

            assert_eq!(NonNull::from(node), next.prev.get());

            node = &next.next;
            length += 1;
        }

        length
    }

    #[test]
    fn test_linked_list_1() {
        let linked_list = pin::pin!(LinkedList::new());
        let node_0 = pin::pin!(linked_list.as_ref().new_link());

        assert_eq!(unsafe { verify_linked_list(&linked_list) }, 0);

        unsafe { Link::link_to_prev(NonNull::from(&*node_0)) };

        assert_eq!(unsafe { verify_linked_list(&linked_list) }, 1);

        assert_eq!(
            unsafe { linked_list.pop_front() },
            Some(NonNull::from(&*node_0)),
        );

        assert_eq!(unsafe { verify_linked_list(&linked_list) }, 0);
    }

    #[test]
    fn test_linked_list_2() {
        let linked_list = pin::pin!(LinkedList::new());
        let node_0 = pin::pin!(linked_list.as_ref().new_link());
        let node_1 = pin::pin!(linked_list.as_ref().new_link());

        unsafe { Link::link_to_prev(NonNull::from(&*node_1)) };
        unsafe { Link::link_to_prev(NonNull::from(&*node_0)) };

        assert_eq!(unsafe { verify_linked_list(&linked_list) }, 2);

        assert_eq!(
            unsafe { linked_list.pop_front() },
            Some(NonNull::from(&*node_0)),
        );

        assert_eq!(unsafe { verify_linked_list(&linked_list) }, 1);

        assert_eq!(
            unsafe { linked_list.pop_front() },
            Some(NonNull::from(&*node_1)),
        );

        assert_eq!(unsafe { verify_linked_list(&linked_list) }, 0);
    }
}
