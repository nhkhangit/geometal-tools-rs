//! Local Rust implementations of Geometal developer tools.
//!
//! Each module links its public API to a runnable case study.
//! The examples work with synthetic data and require no API keys.

use thiserror::Error;

/// Request and status types used by RequestLab.
#[cfg(feature = "labs")]
#[doc(no_inline)]
pub use http;
/// Date and time types for schedules, Unix timestamps and JWT inspection.
#[doc(no_inline)]
pub use jiff;
/// JSON values returned by the data converters.
#[doc(no_inline)]
pub use serde_json;

/// Errors reported by the data converters, inspectors and practice labs.
#[derive(Debug, Error)]
pub enum Error {
    /// An input breaks a constraint described in the module's documentation.
    #[error("{0}")]
    Invalid(String),
    /// A structured document could not be read or written.
    #[error("JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// The CSV record position is included when available.
    #[error("CSV: {0}")]
    Csv(#[from] csv::Error),
    /// A cryptographic operation failed. Input bytes and secrets are omitted.
    #[error("{0}")]
    Crypto(&'static str),
}

impl Error {
    fn invalid(reason: impl Into<String>) -> Self {
        Self::Invalid(reason.into())
    }
}

/// Common return type for operations that validate their inputs.
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(feature = "crypto")]
pub mod aes_gcm;
pub mod base64;
pub mod capacity_estimator;
pub mod cron_parser;
pub mod csv_diff;
pub mod csv_json;
pub mod hash_hmac;
pub mod http_status;
pub mod json_formatter;
pub mod jwt_inspector;
#[cfg(feature = "labs")]
pub mod mcp_shield;
#[cfg(feature = "diagrams")]
pub mod mermaid_sandbox;
#[cfg(feature = "labs")]
pub mod pg_doctor;
pub mod regex_tester;
#[cfg(feature = "labs")]
pub mod request_lab;
#[cfg(feature = "crypto")]
pub mod rsa_keypair;
pub mod text_diff;
pub mod url_codec;
pub mod uuid_timestamp;
#[cfg(feature = "labs")]
pub mod webhook_chaos;
pub mod yaml_json;
