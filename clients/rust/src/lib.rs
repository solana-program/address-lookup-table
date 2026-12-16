#[allow(clippy::io_other_error)] // needed for currently generated code
mod generated;
pub mod hooked;

pub use generated::{programs::ADDRESS_LOOKUP_TABLE_ID as ID, *};
