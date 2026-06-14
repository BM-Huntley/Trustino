//! The Trino REST `QueryResults` wire model.
//!
//! A Trino query is submitted with `POST /v1/statement`; the response is a
//! [`QueryResults`] document. The client then follows [`QueryResults::next_uri`]
//! with `GET` until it is absent. Early pages may carry a null/absent
//! [`QueryResults::data`] while the query is `QUEUED`/`RUNNING` — those pages
//! carry no rows and must never be used to infer types.
//!
//! These types model the wire format with `serde`. The paging loop and value
//! decoding that consume them live in [`crate::client`] / [`crate::arrow_builder`]
//! and land in a later phase.

use serde::Deserialize;

/// A single page of a Trino query result.
#[derive(Debug, Clone, Deserialize)]
pub struct QueryResults {
    /// The server-assigned query id.
    pub id: String,
    /// A human-facing URI for the query's info page, if provided.
    #[serde(rename = "infoUri", default)]
    pub info_uri: Option<String>,
    /// The URI to `GET` for the next page, or `None` when the query is complete.
    #[serde(rename = "nextUri", default)]
    pub next_uri: Option<String>,
    /// Column metadata. Authoritative for the schema; present once the query has
    /// been analyzed (may be absent on the very first `QUEUED` page).
    #[serde(default)]
    pub columns: Option<Vec<Column>>,
    /// Row data for this page. `None`/absent while the query is still scheduling;
    /// rows arrive in later pages. Never a type-inference signal.
    #[serde(default)]
    pub data: Option<Vec<Vec<serde_json::Value>>>,
    /// Populated when the query failed.
    #[serde(default)]
    pub error: Option<QueryError>,
    /// Execution statistics, including the query `state`.
    #[serde(default)]
    pub stats: Option<StatementStats>,
}

/// A column descriptor from a [`QueryResults`] response.
#[derive(Debug, Clone, Deserialize)]
pub struct Column {
    /// The column name.
    pub name: String,
    /// The human-readable Trino type string, e.g. `timestamp(6) with time zone`.
    #[serde(rename = "type")]
    pub type_string: String,
    /// The structured, recursive type signature (preferred over `type_string`).
    #[serde(rename = "typeSignature", default)]
    pub type_signature: Option<ClientTypeSignature>,
}

/// Trino's structured type signature: a raw type plus recursive arguments.
#[derive(Debug, Clone, Deserialize)]
pub struct ClientTypeSignature {
    /// The base type name, e.g. `timestamp`, `array`, `row`, `decimal`.
    #[serde(rename = "rawType")]
    pub raw_type: String,
    /// Type arguments. The precise structure (nested signatures, `LONG` literals
    /// for precision/scale/length, and `NAMED_TYPE` row fields) is modeled in the
    /// type-parser phase; the raw JSON is retained here until then.
    #[serde(default)]
    pub arguments: Vec<serde_json::Value>,
}

/// A Trino query error, as returned in [`QueryResults::error`].
#[derive(Debug, Clone, Deserialize)]
pub struct QueryError {
    /// The human-readable error message.
    pub message: String,
    /// The Trino error name, e.g. `SYNTAX_ERROR`.
    #[serde(rename = "errorName", default)]
    pub error_name: Option<String>,
    /// The numeric error code.
    #[serde(rename = "errorCode", default)]
    pub error_code: Option<i64>,
    /// The error category, e.g. `USER_ERROR`.
    #[serde(rename = "errorType", default)]
    pub error_type: Option<String>,
}

/// Execution statistics carried on every [`QueryResults`] page.
#[derive(Debug, Clone, Deserialize)]
pub struct StatementStats {
    /// The query state, e.g. `QUEUED`, `RUNNING`, `FINISHED`.
    pub state: String,
}
