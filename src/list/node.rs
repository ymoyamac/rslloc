use std::ptr::NonNull;

type Pointer<T> = Option<NonNull<T>>;

#[derive(Debug)]
pub struct Node<T> {
    data: T,
    prev: Pointer<Self>,
    next: Pointer<Self>,
}

impl<T> Node<T> {
    fn new(data: T) -> Self {
        Self {
            data,
            prev: None,
            next: None,
        }
    }

    fn new_ptr(data: T) -> NonNull<Node<T>> {
        unsafe {
            NonNull::new_unchecked(Box::into_raw(Box::new(Node {
                data,
                prev: None,
                next: None,
            })))
        }
    }

    fn data(&self) -> &T {
        &self.data
    }

    fn data_mut(&mut self) -> &mut T {
        &mut self.data
    }

    fn prev(&self) -> Option<&Node<T>> {
        unsafe { self.prev.as_ref().map(|node| node.as_ref()) }
    }

    fn prev_mut(&mut self) -> Option<&mut Node<T>> {
        unsafe { self.prev.as_mut().map(|node| node.as_mut()) }
    }

    fn next(&self) -> Option<&Node<T>> {
        unsafe { self.next.as_ref().map(|node| node.as_ref()) }
    }

    fn next_mut(&mut self) -> Option<&mut Node<T>> {
        unsafe { self.next.as_mut().map(|node| node.as_mut()) }
    }
}

#[cfg(test)]
mod tests {

    use std::ptr::NonNull;

    use super::Node;

    #[test]
    fn new_node() {
        let node = Node::new(10);
        assert_eq!(&10, node.data());
    }

    #[test]
    fn change_node_data() {
        let mut node = Node::new(11);
        assert_eq!(&11, node.data());
        *node.data_mut() = 200;
        assert_eq!(&200, node.data());
    }

    #[test]
    fn get_prev() {
        let node = Node::new(String::from("First"));
        assert_eq!(&"First".to_string(), node.data());
        assert!(node.prev().is_none());
    }

    #[test]
    fn change_prev_mut() {
        let mut node = Node::new(String::from("First"));
        assert_eq!(&"First".to_string(), node.data());
        let node_second = Node::new(String::from("Second"));
        assert_eq!(&"Second".to_string(), node_second.data());
        node.prev = Some(unsafe { NonNull::new_unchecked(Box::into_raw(Box::new(node_second))) });
        assert_eq!("Second", node.prev().unwrap().data);
    }

    #[test]
    fn get_next() {
        let node = Node::new(10);
        assert_eq!(&10, node.data());
        assert!(node.next().is_none());
    }

    #[test]
    fn change_next_mut() {
        let mut node = Node::new(10);
        let node_second = Node::new(20);
        node.next = Some(unsafe { NonNull::new_unchecked(Box::into_raw(Box::new(node_second))) });
        assert_eq!(20, node.next().unwrap().data);
    }
}
