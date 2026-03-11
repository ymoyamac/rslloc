use std::ptr::NonNull;

pub mod iter;
pub mod list;
pub mod node;

pub(crate) type Pointer<T> = Option<NonNull<T>>;

pub use iter::Iter;
pub use list::LinkedList;
pub use node::Node;
