//! JSON-RPC 2.0 message definitions and control dispatch.
//!
//! This crate performs no I/O and owns no runtime state. Transport lives in
//! `scyllium-transport`; runtime lifecycle lives in `scyllium-engine`.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const JSONRPC_VERSION: &str = "2.0";
pub const PROTOCOL_VERSION: u32 = 1;
pub const CAPABILITIES_METHOD: &str = "scyllium.capabilities";
pub const STATUS_METHOD: &str = "scyllium.status";
pub const SHUTDOWN_METHOD: &str = "scyllium.shutdown";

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

/// Side effect requested by a client. The protocol crate never performs it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    None,
    Shutdown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispatched {
    pub response: Response<Value>,
    pub action: Action,
}

/// Dispatches a parsed request. `state` is supplied by the engine so the
/// protocol crate does not own runtime state.
pub fn dispatch_request(request: Request, state: &str) -> Dispatched {
    let response = match request.method.as_str() {
        CAPABILITIES_METHOD => Response::ok(
            request.id,
            serde_json::to_value(Capabilities::default()).expect("capabilities are serializable"),
        ),
        STATUS_METHOD => Response::ok(
            request.id,
            json!({ "state": state, "protocol_version": PROTOCOL_VERSION }),
        ),
        SHUTDOWN_METHOD => {
            return Dispatched {
                response: Response::ok(request.id, json!({ "state": "stopping" })),
                action: Action::Shutdown,
            };
        }
        _ => Response::err(
            request.id,
            Error::new(
                error_code::METHOD_NOT_FOUND,
                format!("unknown method: {}", request.method),
            ),
        ),
    };
    Dispatched {
        response,
        action: Action::None,
    }
}

/// Parses, validates and dispatches one line, including explicit parse errors.
pub fn dispatch_bytes(line: &[u8], state: &str) -> Dispatched {
    match parse_request(line) {
        Ok(request) => dispatch_request(request, state),
        Err(error) => Dispatched {
            response: Response::err(Value::Null, error),
            action: Action::None,
        },
    }
}

/// Serializes a response for a transport that must not know JSON-RPC rules.
pub fn serialize_response(response: &Response<Value>) -> String {
    serde_json::to_string(response).expect("response is always serializable")
}

/// Convenience wrapper returning only the serialized JSON response.
pub fn dispatch_json(line: &[u8], state: &str) -> String {
    serialize_response(&dispatch_bytes(line, state).response)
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
    fn valid_capabilities_request_returns_result() {
        let request = Request::capabilities(json!(7));
        assert!(request.is_valid());
        let dispatched = dispatch_request(request, "running");
        assert_eq!(dispatched.response.id, json!(7));
        assert_eq!(
            dispatched.response.result.expect("result")["protocol_version"],
            json!(PROTOCOL_VERSION)
        );
        assert!(dispatched.response.error.is_none());
        assert_eq!(dispatched.action, Action::None);
    }

    #[test]
    fn malformed_json_returns_parse_error() {
        let error = parse_request(b"{not json}").expect_err("parse error");
        assert_eq!(error.code, error_code::PARSE_ERROR);
        assert!(dispatch_json(b"{not json}", "running").contains("-32700"));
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
        let dispatched = dispatch_request(parse_request(line).expect("valid request"), "running");
        assert_eq!(
            dispatched.response.error.expect("error").code,
            error_code::METHOD_NOT_FOUND
        );
        assert_eq!(dispatched.response.id, json!(2));
        assert!(dispatched.response.result.is_none());
    }

    #[test]
    fn status_returns_engine_supplied_state() {
        let line = br#"{"jsonrpc":"2.0","id":3,"method":"scyllium.status"}"#;
        let dispatched = dispatch_bytes(line, "running");
        assert_eq!(
            dispatched.response.result.expect("result")["state"],
            json!("running")
        );
        assert_eq!(dispatched.action, Action::None);
    }

    #[test]
    fn shutdown_requests_an_action() {
        let line = br#"{"jsonrpc":"2.0","id":4,"method":"scyllium.shutdown"}"#;
        let dispatched = dispatch_bytes(line, "running");
        assert_eq!(dispatched.action, Action::Shutdown);
        assert_eq!(dispatched.response.id, json!(4));
        assert!(dispatched.response.error.is_none());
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
