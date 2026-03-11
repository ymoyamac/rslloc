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

    #[test]
    fn new_list_is_empty() {
        let list = LinkedList::<i32>::new();
        assert_eq!(0, list.size());
    }

    #[test]
    fn default_list_is_empty() {
        let list = LinkedList::<i32>::default();
        assert_eq!(0, list.size());
    }

    #[test]
    fn push_front_single_element() {
        let mut list = LinkedList::<i32>::new();
        list.push_front(42);
        assert_eq!(1, list.size());
        assert_eq!(Some(&42), list.front());
    }

    #[test]
    fn push_front_multiple_elements() {
        let mut list = LinkedList::<i32>::new();
        list.push_front(1);
        list.push_front(2);
        list.push_front(99);
        assert_eq!(Some(&99), list.front());
        assert_eq!(3, list.size());
    }

    #[test]
    fn push_front_updates_back_on_first_insert() {
        let mut list = LinkedList::<i32>::new();
        list.push_front(7);
        assert_eq!(list.front(), list.back());
    }

    #[test]
    fn push_back_single_element() {
        let mut list = LinkedList::<i32>::new();
        list.push_back(10);
        assert_eq!(1, list.size());
        assert_eq!(Some(&10), list.back());
    }

    #[test]
    fn push_back_multiple_elements() {
        let mut list = LinkedList::<i32>::new();
        list.push_back(1);
        list.push_back(2);
        list.push_back(99);
        assert_eq!(Some(&1), list.front());
        assert_eq!(Some(&99), list.back());
        assert_eq!(3, list.size());
    }

    #[test]
    fn push_back_updates_front_on_first_insert() {
        let mut list = LinkedList::<i32>::new();
        list.push_back(5);
        assert_eq!(list.front(), list.back());
    }

    #[test]
    fn front_returns_none_on_empty_list() {
        let list = LinkedList::<i32>::new();
        assert_eq!(None, list.front());
    }

    #[test]
    fn back_returns_none_on_empty_list() {
        let list = LinkedList::<i32>::new();
        assert_eq!(None, list.back());
    }

    #[test]
    fn front_mut_allows_mutation() {
        let mut list = LinkedList::<i32>::new();
        list.push_front(1);
        if let Some(val) = list.front_mut() {
            *val = 100;
        }
        assert_eq!(Some(&100), list.front());
    }

    #[test]
    fn back_mut_allows_mutation() {
        let mut list = LinkedList::<i32>::new();
        list.push_back(1);
        if let Some(val) = list.back_mut() {
            *val = 200;
        }
        assert_eq!(Some(&200), list.back());
    }

    #[test]
    fn pop_front_on_empty_list_returns_none() {
        let mut list = LinkedList::<i32>::new();
        assert_eq!(None, list.pop_front());
    }

    #[test]
    fn pop_front_returns_correct_value() {
        let mut list = LinkedList::<i32>::new();
        list.push_front(10);
        list.push_front(20);
        assert_eq!(Some(20), list.pop_front());
        assert_eq!(1, list.size());
    }

    #[test]
    fn pop_front_until_empty() {
        let mut list = LinkedList::<i32>::new();
        list.push_front(1);
        list.push_front(2);
        list.pop_front();
        list.pop_front();
        assert_eq!(0, list.size());
        assert_eq!(None, list.front());
        assert_eq!(None, list.back());
    }

    #[test]
    fn pop_back_on_empty_list_returns_none() {
        let mut list = LinkedList::<i32>::new();
        assert_eq!(None, list.pop_back());
    }

    #[test]
    fn pop_back_returns_correct_value() {
        let mut list = LinkedList::<i32>::new();
        list.push_back(1);
        list.push_back(2);
        list.push_back(3);
        assert_eq!(Some(3), list.pop_back());
        assert_eq!(2, list.size());
    }

    #[test]
    fn pop_back_until_empty() {
        let mut list = LinkedList::<i32>::new();
        list.push_back(1);
        list.push_back(2);
        list.pop_back();
        list.pop_back();
        assert_eq!(0, list.size());
        assert_eq!(None, list.front());
        assert_eq!(None, list.back());
    }

    #[test]
    fn mixed_push_front_and_back() {
        let mut list = LinkedList::<i32>::new();
        list.push_back(2);
        list.push_front(1);
        list.push_back(3);
        assert_eq!(Some(&1), list.front());
        assert_eq!(Some(&3), list.back());
        assert_eq!(3, list.size());
    }

    #[test]
    fn push_then_pop_round_trip() {
        let mut list = LinkedList::<i32>::new();
        list.push_back(10);
        list.push_back(20);
        list.push_back(30);
        assert_eq!(Some(10), list.pop_front());
        assert_eq!(Some(30), list.pop_back());
        assert_eq!(Some(&20), list.front());
        assert_eq!(Some(&20), list.back());
        assert_eq!(1, list.size());
    }

    #[test]
    fn first_returns_none_on_empty() {
        let list = LinkedList::<i32>::new();
        assert!(list.first().is_none());
    }

    #[test]
    fn last_returns_none_on_empty() {
        let list = LinkedList::<i32>::new();
        assert!(list.last().is_none());
    }

    #[test]
    fn first_and_last_point_to_same_node_when_single_element() {
        let mut list = LinkedList::<i32>::new();
        list.push_back(42);
        assert_eq!(list.first().unwrap().data(), list.last().unwrap().data());
    }

    #[test]
    fn works_with_strings() {
        let mut list = LinkedList::<String>::new();
        list.push_back("hola".to_string());
        list.push_front("mundo".to_string());
        assert_eq!(Some(&"mundo".to_string()), list.front());
        assert_eq!(Some(&"hola".to_string()), list.back());
    }
}
