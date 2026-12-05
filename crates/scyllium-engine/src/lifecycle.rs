//! Explicit runtime lifecycle states and transitions.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Starting,
    Running,
    ShuttingDown,
    Stopped,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Starting => "starting",
            Self::Running => "running",
            Self::ShuttingDown => "stopping",
            Self::Stopped => "stopped",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LifecycleError {
    pub from: State,
    pub to: State,
}

impl fmt::Display for LifecycleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "invalid lifecycle transition {:?} -> {:?}",
            self.from, self.to
        )
    }
}

impl std::error::Error for LifecycleError {}

#[derive(Debug)]
pub struct Runtime {
    state: State,
}

impl Default for Runtime {
    fn default() -> Self {
        Self::new()
    }
}

impl Runtime {
    pub fn new() -> Self {
        Self {
            state: State::Starting,
        }
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn start(&mut self) -> Result<(), LifecycleError> {
        self.transition(State::Starting, State::Running)
    }

    pub fn shutdown(&mut self) -> Result<(), LifecycleError> {
        self.transition(State::Running, State::ShuttingDown)?;
        self.transition(State::ShuttingDown, State::Stopped)
    }

    fn transition(&mut self, from: State, to: State) -> Result<(), LifecycleError> {
        if self.state != from {
            return Err(LifecycleError {
                from: self.state,
                to,
            });
        }
        self.state = to;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifecycle_starts_and_stops_cleanly() {
        let mut runtime = Runtime::new();
        assert_eq!(runtime.state(), State::Starting);
        runtime.start().expect("start");
        assert_eq!(runtime.state(), State::Running);
        runtime.shutdown().expect("shutdown");
        assert_eq!(runtime.state(), State::Stopped);
    }

    #[test]
    fn invalid_transitions_are_errors() {
        let mut runtime = Runtime::new();
        assert_eq!(
            runtime.shutdown(),
            Err(LifecycleError {
                from: State::Starting,
                to: State::ShuttingDown,
            })
        );
        runtime.start().expect("start");
        assert_eq!(
            runtime.start(),
            Err(LifecycleError {
                from: State::Running,
                to: State::Running,
            })
        );
    }
}
