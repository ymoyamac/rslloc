use std::marker::PhantomData;

use crate::ds::{LinkedList, Node, Pointer};

pub struct Iter<'a, T> {
    pub size: usize,
    pub head: Pointer<Node<T>>,
    pub tail: Pointer<Node<T>>,
    _marker: PhantomData<&'a T>,
}

unsafe impl<T: Send> Send for Iter<'_, T> {}
unsafe impl<T: Sync> Sync for Iter<'_, T> {}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<Self::Item> {
        if self.size > 1 {
            self.head.map(|node| unsafe {
                self.size -= 1;
                self.head = (*node.as_ptr()).next;
                &(*node.as_ptr()).data
            })
        } else {
            None
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.size, Some(self.size))
    }
}

impl<T> DoubleEndedIterator for Iter<'_, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.size > 1 {
            self.tail.map(|node| unsafe {
                self.size -= 1;
                self.tail = (*node.as_ptr()).prev;
                &(*node.as_ptr()).data
            })
        } else {
            None
        }
    }
}

impl<T> ExactSizeIterator for Iter<'_, T> {
    fn len(&self) -> usize {
        self.size
    }
}

impl<T> LinkedList<T> {
    pub fn iter(&self) -> Iter<T> {
        Iter {
            size: self.size,
            head: self.head,
            tail: self.tail,
            _marker: PhantomData,
        }
    }
}

impl<'a, T> IntoIterator for &'a LinkedList<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}
