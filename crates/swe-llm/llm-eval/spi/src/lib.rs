pub mod errors;
pub mod models;
pub mod traits;

pub use errors::EvalError;
pub use models::*;
pub use traits::*;

pub type EvalResult<T> = Result<T, EvalError>;
