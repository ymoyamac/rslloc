use std::ptr::NonNull;

pub mod into_iter;
pub mod iter;
pub mod iter_mut;
pub mod list;
pub mod node;

pub(crate) type Pointer<T> = Option<NonNull<T>>;

pub use list::LinkedList;
pub use node::Node;
