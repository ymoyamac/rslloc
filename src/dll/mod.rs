use std::ptr::NonNull;

pub mod list;
pub mod node;

pub use list::LinkedList;
pub use node::Node;

pub(crate) type Pointer<T> = Option<NonNull<T>>;
