//! The crate's public interface. Every name a client imports is listed here
//! and reached at the crate root.

// The util.
pub use crate::util::SecretsUtil;

// Errors.
pub use crate::errors::{SecretsKeyNotFound, SecretsManagerCalloutError, SecretsParsingError};

// Named by the code `fractic-context` generates, which parses the values of
// `SecretsUtil::load_secrets`.
#[doc(hidden)]
pub use serde_json;
