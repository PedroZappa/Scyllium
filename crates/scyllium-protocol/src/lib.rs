//! JSON-RPC 2.0 message definitions and control dispatch.
//!
//! This crate performs no I/O and owns no runtime state. Transport lives in
//! `scyllium-transport`; runtime lifecycle lives in `scyllium-engine`.

use serde::{Deserialize, Serialize};
use serde_json::Value;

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
    pub id: Value,
    pub method: String,
}

impl Request {
    pub fn capabilities(id: Value) -> Self {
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
    pub id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<Error>,
}

impl<T> Response<T> {
    pub fn ok(id: Value, result: T) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.to_owned(),
            id,
            result: Some(result),
            error: None,
        }
    }

    pub fn err(id: Value, error: Error) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.to_owned(),
            id,
            result: None,
            error: Some(error),
        }
    }
}

/// Parses and validates one line, returning a protocol error for bad input.
pub fn parse_request(line: &[u8]) -> Result<Request, Error> {
    let value: Value = serde_json::from_slice(line)
        .map_err(|_| Error::new(error_code::PARSE_ERROR, "invalid JSON"))?;
    let request: Request = serde_json::from_value(value)
        .map_err(|_| Error::new(error_code::INVALID_REQUEST, "invalid request object"))?;
    if !request.is_valid() {
        return Err(Error::new(
            error_code::INVALID_REQUEST,
            "unsupported jsonrpc version or empty method",
        ));
    }
    Ok(request)
}

/// Dispatches a parsed request. Only capability negotiation is available in
/// Phase 1b; lifecycle methods belong to Phase 1d.
pub fn dispatch(request: Request) -> Response<Capabilities> {
    if request.method == CAPABILITIES_METHOD {
        Response::ok(request.id, Capabilities::default())
    } else {
        Response::err(
            request.id,
            Error::new(
                error_code::METHOD_NOT_FOUND,
                format!("unknown method: {}", request.method),
            ),
        )
    }
}

/// Parses, validates and dispatches one line, always returning a JSON response.
pub fn dispatch_json(line: &[u8]) -> String {
    let response = match parse_request(line) {
        Ok(request) => dispatch(request),
        Err(error) => Response::err(Value::Null, error),
    };
    serde_json::to_string(&response).expect("response is always serializable")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn capabilities_report_version_and_method() {
        let capabilities = Capabilities::default();
        assert_eq!(capabilities.protocol_version, PROTOCOL_VERSION);
        assert_eq!(capabilities.capabilities, [CAPABILITIES_METHOD]);
    }

    #[test]
    fn valid_capabilities_request_returns_result() {
        let request = Request::capabilities(json!(7));
        assert!(request.is_valid());
        let response = dispatch(request);
        assert_eq!(response.id, json!(7));
        assert_eq!(
            response.result.expect("result").protocol_version,
            PROTOCOL_VERSION
        );
        assert!(response.error.is_none());
    }

    #[test]
    fn malformed_json_returns_parse_error() {
        let error = parse_request(b"{not json}").expect_err("parse error");
        assert_eq!(error.code, error_code::PARSE_ERROR);
        assert!(dispatch_json(b"{not json}").contains("-32700"));
    }

    #[test]
    fn invalid_request_object_returns_invalid_request() {
        let error = parse_request(b"{\"id\":1,\"method\":\"scyllium.capabilities\"}")
            .expect_err("missing jsonrpc");
        assert_eq!(error.code, error_code::INVALID_REQUEST);
    }

    #[test]
    fn wrong_jsonrpc_version_is_rejected() {
        let line = br#"{"jsonrpc":"1.0","id":1,"method":"scyllium.capabilities"}"#;
        let error = parse_request(line).expect_err("version mismatch");
        assert_eq!(error.code, error_code::INVALID_REQUEST);
    }

    #[test]
    fn unknown_method_returns_method_not_found() {
        let line = br#"{"jsonrpc":"2.0","id":2,"method":"scyllium.unknown"}"#;
        let response = dispatch(parse_request(line).expect("valid request"));
        assert_eq!(
            response.error.expect("error").code,
            error_code::METHOD_NOT_FOUND
        );
        assert_eq!(response.id, json!(2));
        assert!(response.result.is_none());
    }

    #[test]
    fn response_contains_only_result_or_error() {
        let ok_json = serde_json::to_string(&Response::ok(json!(1), Capabilities::default()))
            .expect("serialize result");
        assert!(ok_json.contains("\"result\""));
        assert!(!ok_json.contains("\"error\""));

        let error_json = serde_json::to_string(&Response::<Capabilities>::err(
            json!(2),
            Error::new(error_code::METHOD_NOT_FOUND, "unknown method"),
        ))
        .expect("serialize error");
        assert!(error_json.contains("\"error\""));
        assert!(!error_json.contains("\"result\""));
    }

    #[test]
    fn response_round_trips_through_json() {
        let response = Response::ok(json!(3), Capabilities::default());
        let encoded = serde_json::to_string(&response).expect("serialize response");
        let decoded: Response<Capabilities> =
            serde_json::from_str(&encoded).expect("deserialize response");
        assert_eq!(decoded, response);
    }
}
