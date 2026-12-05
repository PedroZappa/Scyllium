//! JSON-RPC 2.0 message definitions for the Scyllium control protocol.
//!
//! This crate performs no I/O and owns no runtime state. Transport lives in
//! `scyllium-transport`; method dispatch lives in `scyllium-engine`.

use serde::{Deserialize, Serialize};

pub const JSONRPC_VERSION: &str = "2.0";
pub const PROTOCOL_VERSION: u32 = 1;
pub const CAPABILITIES_METHOD: &str = "scyllium.capabilities";

pub mod error_code {
    pub const PARSE_ERROR: i64 = -32700;
    pub const INVALID_REQUEST: i64 = -32600;
    pub const METHOD_NOT_FOUND: i64 = -32601;
    pub const INVALID_PARAMS: i64 = -32602;
    pub const INTERNAL_ERROR: i64 = -32603;
    pub const SERVER_ERROR_START: i64 = -32000;
    pub const SERVER_ERROR_END: i64 = -32099;
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub jsonrpc: String,
    pub id: u64,
    pub method: String,
}

impl Request {
    pub fn capabilities(id: u64) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.to_owned(),
            id,
            method: CAPABILITIES_METHOD.to_owned(),
        }
    }

    pub fn is_valid(&self) -> bool {
        self.jsonrpc == JSONRPC_VERSION && !self.method.is_empty()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {
    pub protocol_version: u32,
    pub capabilities: Vec<String>,
}

impl Default for Capabilities {
    fn default() -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION,
            capabilities: vec![CAPABILITIES_METHOD.to_owned()],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Error {
    pub code: i64,
    pub message: String,
}

impl Error {
    pub fn new(code: i64, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Response<T> {
    pub jsonrpc: String,
    pub id: u64,
    pub result: Option<T>,
    pub error: Option<Error>,
}

impl<T> Response<T> {
    pub fn ok(id: u64, result: T) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.to_owned(),
            id,
            result: Some(result),
            error: None,
        }
    }

    pub fn err(id: u64, error: Error) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.to_owned(),
            id,
            result: None,
            error: Some(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capabilities_report_version_and_method() {
        let capabilities = Capabilities::default();
        assert_eq!(capabilities.protocol_version, PROTOCOL_VERSION);
        assert_eq!(capabilities.capabilities, [CAPABILITIES_METHOD]);
    }

    #[test]
    fn request_validation_rejects_wrong_jsonrpc_version() {
        let mut request = Request::capabilities(7);
        assert!(request.is_valid());
        request.jsonrpc = "1.0".to_owned();
        assert!(!request.is_valid());
    }

    #[test]
    fn response_round_trips_through_json() {
        let response = Response::ok(3, Capabilities::default());
        let encoded = serde_json::to_string(&response).expect("serialize response");
        let decoded: Response<Capabilities> =
            serde_json::from_str(&encoded).expect("deserialize response");
        assert_eq!(decoded, response);
    }

    #[test]
    fn error_response_has_no_result() {
        let response = Response::<Capabilities>::err(
            9,
            Error::new(error_code::METHOD_NOT_FOUND, "unknown method"),
        );
        assert!(response.result.is_none());
        assert_eq!(response.error.unwrap().code, error_code::METHOD_NOT_FOUND);
    }
}
