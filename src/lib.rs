//! Rust port of the upstream `crud-request` package.
//!
//! The public modules mirror the TypeScript source tree while translating
//! JavaScript unions and thrown exceptions into explicit Rust enums and
//! `Result` values.

#![allow(non_snake_case, non_camel_case_types)]

pub mod exceptions;
pub mod index;
pub mod interfaces;
pub mod request_query_builder;
pub mod request_query_parser;
pub mod request_query_validator;
pub mod types;

pub use index::*;
