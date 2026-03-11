use std::ptr::NonNull;

pub mod list;
pub mod node;

pub(crate) type Pointer<T> = Option<NonNull<T>>;

pub use node::Node;
