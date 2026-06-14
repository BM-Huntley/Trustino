//! # Trustino core
//!
//! Pure-Rust core for **Trustino**, a Trino-specific reader that maps query
//! results into Apache Arrow (and, through the Python bindings, into Polars).
//!
//! The crate is organized around one job: turn a Trino REST query result into a
//! typed Arrow table. It carries the wire model ([`protocol`]), the Trino type
//! model and parsers ([`types`]), the Trino → Arrow schema mapping ([`schema`]),
//! the record-batch builders ([`arrow_builder`]), and the connection plumbing
//! ([`http`], [`uri`], [`client`]).
//!
//! ## Status
//!
//! This is an early **scaffold**. The public surface is defined and documented,
//! but most functions return [`error::TrinoError::NotImplemented`] until the
//! corresponding implementation phase lands. The roadmap lives in the project
//! README and `CLAUDE.md`.
//!
//! ## Design invariant (the reason this crate exists)
//!
//! Trustino derives a query's Arrow schema **strictly from Trino's authoritative
//! `columns[].type` metadata** and **never infers column types from streamed
//! values**. Pages whose `data` is null/empty (a query still `QUEUED`/`RUNNING`)
//! are skipped, and a column that is entirely null still yields a typed, all-null
//! Arrow array. This is the design choice that avoids ConnectorX's intermittent
//! `Cannot infer type from null for Trino` failure.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(
    not(test),
    deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)
)]

pub mod arrow_builder;
pub mod client;
pub mod error;
pub mod http;
pub mod protocol;
pub mod schema;
pub mod types;
pub mod uri;

pub use client::{Client, QueryResult};
pub use error::{Result, TrinoError};
pub use types::{RowField, TrinoType};
