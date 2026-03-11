use crate::ds::{LinkedList, Node, Pointer};
use std::marker::PhantomData;

pub struct IterMut<'a, T> {
    size: usize,
    head: Pointer<Node<T>>,
    tail: Pointer<Node<T>>,
    _marker: PhantomData<&'a mut T>,
}

unsafe impl<T: Send> Send for IterMut<'_, T> {}
unsafe impl<T: Sync> Sync for IterMut<'_, T> {}

impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<Self::Item> {
        // While self.head == self.tail is a tempting condition to check here,
        // it won't do the right for yielding the last element! That sort of
        // thing only works for arrays because of "one-past-the-end" pointers.
        if self.size > 0 {
            // We could unwrap head, but this is safer and easier
            self.head.map(|node| unsafe {
                self.size -= 1;
                self.head = (*node.as_ptr()).next;
                &mut (*node.as_ptr()).data
            })
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.size, Some(self.size))
    }
}

impl<T> DoubleEndedIterator for IterMut<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.size > 0 {
            self.tail.map(|node| unsafe {
                self.size -= 1;
                self.tail = (*node.as_ptr()).prev;
                &mut (*node.as_ptr()).data
            })
        } else {
            None
        }
    }
}

impl<T> ExactSizeIterator for IterMut<'_, T> {
    fn len(&self) -> usize {
        self.size
    }
}

impl<T> LinkedList<T> {
    pub fn iter_mut(&self) -> IterMut<T> {
        IterMut {
            size: self.size,
            head: self.head,
            tail: self.tail,
            _marker: PhantomData,
        }
    }
}

impl<'a, T> IntoIterator for &'a mut LinkedList<T> {
    type IntoIter = IterMut<'a, T>;
    type Item = &'a mut T;

    fn into_iter(self) -> Self::IntoIter {
        self.iter_mut()
    }
}
