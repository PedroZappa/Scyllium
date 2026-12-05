//! Minimal runtime configuration for headless operation.

use std::env;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Error,
    Warn,
    Info,
    Debug,
}

impl LogLevel {
    pub fn parse(value: &str) -> Self {
        match value.to_ascii_lowercase().as_str() {
            "error" => Self::Error,
            "warn" => Self::Warn,
            "debug" => Self::Debug,
            _ => Self::Info,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
            Self::Debug => "debug",
        }
    }

    pub fn enabled(self, message_level: Self) -> bool {
        let rank = |level: Self| match level {
            Self::Error => 0,
            Self::Warn => 1,
            Self::Info => 2,
            Self::Debug => 3,
        };
        rank(message_level) <= rank(self)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub socket_path: PathBuf,
    pub log_level: LogLevel,
}

impl Config {
    pub fn new(socket_path: PathBuf, log_level: LogLevel) -> Self {
        Self {
            socket_path,
            log_level,
        }
    }

    pub fn from_env() -> Self {
        let socket_path = env::var_os("SCYLLIUM_SOCKET")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                env::temp_dir().join(format!("scyllium-{}.sock", std::process::id()))
            });
        let log_level = env::var("SCYLLIUM_LOG")
            .map(|value| LogLevel::parse(&value))
            .unwrap_or(LogLevel::Info);
        Self::new(socket_path, log_level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_levels_are_ordered() {
        assert!(LogLevel::Info.enabled(LogLevel::Error));
        assert!(!LogLevel::Warn.enabled(LogLevel::Info));
        assert!(LogLevel::Debug.enabled(LogLevel::Debug));
    }

    #[test]
    fn unknown_log_level_falls_back_to_info() {
        assert_eq!(LogLevel::parse("verbose"), LogLevel::Info);
        assert_eq!(LogLevel::parse("ERROR"), LogLevel::Error);
    }

    #[test]
    fn config_keeps_explicit_values() {
        let config = Config::new(PathBuf::from("/tmp/example.sock"), LogLevel::Warn);
        assert_eq!(config.socket_path, PathBuf::from("/tmp/example.sock"));
        assert_eq!(config.log_level, LogLevel::Warn);
    }
}
