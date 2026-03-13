use dll::ds::LinkedList;

#[test]
fn iter_next() {
    let mut list = LinkedList::new();
    list.push_back("one");
    list.push_back("two");
    list.push_back("three");
    let mut iter = list.iter();
    assert_eq!(iter.next(), Some(&"one"));
    assert_eq!(iter.next(), Some(&"two"));
    assert_eq!(iter.next(), Some(&"three"));
    assert_eq!(iter.next(), None);
}

#[test]
fn iter_doble_end_iter() {
    let mut list = LinkedList::new();
    list.push_back(1);
    list.push_back(2);
    list.push_back(3);
    let mut iter = list.iter();

    assert_eq!(iter.next_back(), Some(&3));
    assert_eq!(iter.next_back(), Some(&2));
    assert_eq!(iter.next_back(), Some(&1));
    assert_eq!(iter.next_back(), None);
}

#[test]
fn iter_mut() {
    let mut list = LinkedList::new();
    list.push_back(1);
    list.push_back(2);
    list.push_back(3);
    let iter = list.iter_mut();

    for val in iter {
        *val = 99;
    }

    let mut iter = list.iter_mut();
    assert_eq!(iter.next(), Some(&mut 99));
    assert_eq!(iter.next(), Some(&mut 99));
    assert_eq!(iter.next(), Some(&mut 99));
    assert_eq!(iter.next(), None);
}

#[test]
fn iter_mut_double_end_iter() {
    let mut list = LinkedList::new();
    list.push_back(1);
    list.push_back(2);
    list.push_back(3);
    let iter = list.iter_mut();

    for val in iter {
        *val = 99;
    }

    let mut iter = list.iter_mut();
    assert_eq!(iter.next_back(), Some(&mut 99));
    assert_eq!(iter.next_back(), Some(&mut 99));
    assert_eq!(iter.next_back(), Some(&mut 99));
    assert_eq!(iter.next_back(), None);
}
