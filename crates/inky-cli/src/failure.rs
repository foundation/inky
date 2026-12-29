//! How a command ends when it does not succeed.

/// Why a command stops. `main` turns it into the exit code, so no command
/// ends the process itself.
#[derive(Debug)]
pub enum Failure {
    /// Stop, and print this after `error:`.
    Message(String),
    /// Stop. The command has already said what is wrong.
    Reported,
}

impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self::Message(message)
    }
}

impl From<&str> for Failure {
    fn from(message: &str) -> Self {
        Self::Message(message.to_string())
    }
}

/// What a command returns.
pub type Outcome = Result<(), Failure>;
