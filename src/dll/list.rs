use std::marker::PhantomData;

use crate::dll::{Node, Pointer};

pub struct LinkedList<T> {
    pub size: usize,
    pub head: Pointer<Node<T>>,
    pub tail: Pointer<Node<T>>,
    _marker: PhantomData<T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        Self {
            size: 0,
            head: None,
            tail: None,
            _marker: PhantomData,
        }
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn first(&self) -> Option<&Node<T>> {
        unsafe { self.head.as_ref().map(|node| node.as_ref()) }
    }

    pub fn last(&self) -> Option<&Node<T>> {
        unsafe { self.tail.as_ref().map(|node| node.as_ref()) }
    }

    pub fn push_front(&mut self, data: T) {
        unsafe {
            let new_node = Node::new_ptr(data);
            if let Some(head) = self.head {
                (*head.as_ptr()).next = Some(new_node);
                (*new_node.as_ptr()).prev = Some(head);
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
        unsafe {
            let head = self.head?;
            let next = (*head.as_ptr()).prev;
            if let Some(new_head) = next {
                (*new_head.as_ptr()).next = None;
            } else {
                self.tail = None;
            }
            self.size -= 1;
            let boxed = Box::from_raw(head.as_ptr());
            let data = boxed.data_into();
            Some(data)
        }
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self {
            size: 0,
            head: None,
            tail: None,
            _marker: PhantomData,
        }
    }
}

#[cfg(test)]
mod tests {

    use super::LinkedList;

    #[test]
    fn new_list() {
        let list = LinkedList::<i32>::new();
        assert_eq!(0, list.size());
    }

    #[test]
    fn push_front_node() {
        let mut list = LinkedList::<i32>::new();
        list.push_front(1);
        list.push_front(2);
        list.push_front(99);
        assert_eq!(&99, list.first().unwrap().data());
        assert_eq!(3, list.size());
    }

    #[test]
    fn push_back_node() {
        let mut list = LinkedList::<i32>::new();
        list.push_back(1);
        list.push_back(2);
        list.push_back(99);
        assert_eq!(&1, list.first().unwrap().data());
        assert_eq!(3, list.size());
    }
}
