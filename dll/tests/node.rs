use std::ptr::NonNull;

use dll::ds::Node;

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
