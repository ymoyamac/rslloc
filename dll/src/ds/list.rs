use std::cmp::Ordering;
use std::fmt::Debug;
use std::hash::{Hash, Hasher};
use std::iter::FromIterator;
use std::marker::PhantomData;

use crate::ds::{Node, Pointer};

pub struct LinkedList<T> {
    pub size: usize,
    pub head: Pointer<Node<T>>,
    pub tail: Pointer<Node<T>>,
    _marker: PhantomData<T>,
}

unsafe impl<T: Send> Send for LinkedList<T> {}
unsafe impl<T: Sync> Sync for LinkedList<T> {}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        Self {
            size: 0,
            head: None,
            tail: None,
            _marker: PhantomData,
        }
    }

    pub fn push_front(&mut self, data: T) {
        unsafe {
            let new_node = Node::new_ptr(data);
            if let Some(head) = self.head {
                (*head.as_ptr()).prev = Some(new_node);
                (*new_node.as_ptr()).next = Some(head);
            } else {
                self.tail = Some(new_node);
            }
            self.head = Some(new_node);
            self.size += 1;
        }
    }

    pub fn push_back(&mut self, data: T) {
        unsafe {
            let new_node = Node::new_ptr(data);
            if let Some(tail) = self.tail {
                (*tail.as_ptr()).next = Some(new_node);
                (*new_node.as_ptr()).prev = Some(tail);
            } else {
                self.head = Some(new_node);
            }
            self.tail = Some(new_node);
            self.size += 1;
        }
    }

    pub fn pop_front(&mut self) -> Option<T> {
        self.head.map(|head| unsafe {
            let boxed_node = Box::from_raw(head.as_ptr());
            let data = boxed_node.data;

            self.head = boxed_node.next;
            if let Some(new_head) = self.head {
                (*new_head.as_ptr()).prev = None;
            } else {
                self.tail = None;
            }

            self.size -= 1;
            data
        })
    }

    pub fn pop_back(&mut self) -> Option<T> {
        self.tail.map(|tail| unsafe {
            let boxed_node = Box::from_raw(tail.as_ptr());
            let data = boxed_node.data;

            self.tail = boxed_node.prev;
            if let Some(new_tail) = self.tail {
                (*new_tail.as_ptr()).next = None
            } else {
                self.head = None;
            }

            self.size -= 1;
            data
        })
    }
}

impl<T> LinkedList<T> {
    pub fn size(&self) -> usize {
        self.size
    }

    pub fn is_empty(&self) -> bool {
        self.size == 0
    }

    pub fn first(&self) -> Option<&Node<T>> {
        unsafe { self.head.as_ref().map(|node| node.as_ref()) }
    }

    pub fn first_mut(&mut self) -> Option<&mut Node<T>> {
        unsafe { self.head.as_mut().map(|node| node.as_mut()) }
    }

    pub fn front(&self) -> Option<&T> {
        unsafe { Some((*self.head?.as_ptr()).data()) }
    }

    pub fn front_mut(&mut self) -> Option<&mut T> {
        unsafe { self.head.as_ref().map(|node| (*node.as_ptr()).data_mut()) }
    }

    pub fn last(&self) -> Option<&Node<T>> {
        unsafe { self.tail.as_ref().map(|node| node.as_ref()) }
    }

    pub fn last_mut(&mut self) -> Option<&mut Node<T>> {
        unsafe { self.tail.as_mut().map(|node| node.as_mut()) }
    }

    pub fn back(&self) -> Option<&T> {
        unsafe { Some((*self.tail?.as_ptr()).data()) }
    }

    pub fn back_mut(&mut self) -> Option<&mut T> {
        unsafe { self.tail.as_ref().map(|node| (*node.as_ptr()).data_mut()) }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        while self.pop_front().is_some() {}
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone> Clone for LinkedList<T> {
    fn clone(&self) -> Self {
        let mut list = Self::new();
        for item in self {
            list.push_back(item.clone());
        }
        list
    }
}

impl<T> Extend<T> for LinkedList<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for item in iter {
            self.push_back(item);
        }
    }
}

impl<T> FromIterator<T> for LinkedList<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut list = Self::new();
        list.extend(iter);
        list
    }
}

impl<T: Debug> Debug for LinkedList<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self).finish()
    }
}

impl<T: PartialEq> PartialEq for LinkedList<T> {
    fn eq(&self, other: &Self) -> bool {
        self.size() == other.size() && self.iter().eq(other)
    }
}

impl<T: Eq> Eq for LinkedList<T> {}

impl<T: PartialOrd> PartialOrd for LinkedList<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.iter().partial_cmp(other)
    }
}

impl<T: Ord> Ord for LinkedList<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.iter().cmp(other)
    }
}

impl<T: Hash> Hash for LinkedList<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.size().hash(state);
        for item in self {
            item.hash(state);
        }
    }
}
