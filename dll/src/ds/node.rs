use crate::ds::Pointer;
use std::ptr::NonNull;

#[derive(Debug)]
pub struct Node<T> {
    pub data: T,
    pub prev: Pointer<Self>,
    pub next: Pointer<Self>,
}

impl<T> Node<T> {
    pub fn new(data: T) -> Self {
        Self {
            data,
            prev: None,
            next: None,
        }
    }

    pub fn new_ptr(data: T) -> NonNull<Node<T>> {
        unsafe {
            NonNull::new_unchecked(Box::into_raw(Box::new(Node {
                data,
                prev: None,
                next: None,
            })))
        }
    }

    pub fn data_into(self) -> T {
        self.data
    }

    pub fn data(&self) -> &T {
        &self.data
    }

    pub fn data_mut(&mut self) -> &mut T {
        &mut self.data
    }

    pub fn prev(&self) -> Option<&Node<T>> {
        unsafe { self.prev.as_ref().map(|node| node.as_ref()) }
    }

    pub fn prev_mut(&mut self) -> Option<&mut Node<T>> {
        unsafe { self.prev.as_mut().map(|node| node.as_mut()) }
    }

    pub fn next(&self) -> Option<&Node<T>> {
        unsafe { self.next.as_ref().map(|node| node.as_ref()) }
    }

    pub fn next_mut(&mut self) -> Option<&mut Node<T>> {
        unsafe { self.next.as_mut().map(|node| node.as_mut()) }
    }
}
