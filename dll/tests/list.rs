use dll::ds::LinkedList;

fn list_from<T: Clone>(v: &[T]) -> LinkedList<T> {
    v.iter().map(|x| (*x).clone()).collect()
}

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

#[test]
fn test_eq() {
    let mut n: LinkedList<u8> = list_from(&[]);
    let mut m = list_from(&[]);
    assert!(n == m);
    n.push_front(1);
    assert!(n != m);
    m.push_back(1);
    assert!(n == m);

    let n = list_from(&[2, 3, 4]);
    let m = list_from(&[1, 2, 3]);
    assert!(n != m);
}

#[test]
fn test_ord() {
    let n = list_from(&[]);
    let m = list_from(&[1, 2, 3]);
    assert!(n < m);
    assert!(m > n);
    assert!(n <= n);
    assert!(n >= n);
}

#[test]
fn test_ord_nan() {
    let nan = 0.0f64 / 0.0;
    let n = list_from(&[nan]);
    let m = list_from(&[nan]);
    assert!(!(n < m));
    assert!(!(n > m));
    assert!(!(n <= m));
    assert!(!(n >= m));

    let n = list_from(&[nan]);
    let one = list_from(&[1.0f64]);
    assert!(!(n < one));
    assert!(!(n > one));
    assert!(!(n <= one));
    assert!(!(n >= one));

    let u = list_from(&[1.0f64, 2.0, nan]);
    let v = list_from(&[1.0f64, 2.0, 3.0]);
    assert!(!(u < v));
    assert!(!(u > v));
    assert!(!(u <= v));
    assert!(!(u >= v));

    let s = list_from(&[1.0f64, 2.0, 4.0, 2.0]);
    let t = list_from(&[1.0f64, 2.0, 3.0, 2.0]);
    assert!(!(s < t));
    assert!(s > one);
    assert!(!(s <= one));
    assert!(s >= one);
}

#[test]
fn test_debug() {
    let list: LinkedList<i32> = (0..10).collect();
    assert_eq!(format!("{:?}", list), "[0, 1, 2, 3, 4, 5, 6, 7, 8, 9]");

    let list: LinkedList<&str> = vec!["just", "one", "test", "more"]
        .iter()
        .copied()
        .collect();
    assert_eq!(format!("{:?}", list), r#"["just", "one", "test", "more"]"#);
}

#[test]
fn test_hashmap() {
    // Check that HashMap works with this as a key

    let list1: LinkedList<i32> = (0..10).collect();
    let list2: LinkedList<i32> = (1..11).collect();
    let mut map = std::collections::HashMap::new();

    assert_eq!(map.insert(list1.clone(), "list1"), None);
    assert_eq!(map.insert(list2.clone(), "list2"), None);

    assert_eq!(map.len(), 2);

    assert_eq!(map.get(&list1), Some(&"list1"));
    assert_eq!(map.get(&list2), Some(&"list2"));

    assert_eq!(map.remove(&list1), Some("list1"));
    assert_eq!(map.remove(&list2), Some("list2"));

    assert!(map.is_empty());
}
