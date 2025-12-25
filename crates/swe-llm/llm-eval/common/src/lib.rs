pub mod error;
pub mod types;

pub use error::EvalError;
pub use types::*;

pub type EvalResult<T> = Result<T, EvalError>;
