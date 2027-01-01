//! The attach port: what the frontend needs from the program host (the words of attach.capnp: description, view session).
//!
//! Pattern: Port (hexagonal). The real adapter is `local::LocalAttachment` (Cap'n Proto over the local connection); tests use a double.

/// What the host says about the program it runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramDescription {
    /// The program name.
    pub program: String,
    /// The version the host runs.
    pub version: String,
    /// The forms and texts document of the program (bytes; at most 768 KiB, bounded by the host).
    pub document: Vec<u8>,
}

/// One attachment of this frontend to a program host. Dropping it detaches.
pub trait Attachment {
    /// The program the host runs.
    ///
    /// # Errors
    /// [`PortRefusal`] when the host refuses or the connection broke.
    fn description(&mut self) -> Result<ProgramDescription, PortRefusal>;

    /// The view session record of the person (read only), as the results message bytes.
    ///
    /// # Errors
    /// [`PortRefusal`] when the host refuses or the connection broke.
    fn view_session(&mut self) -> Result<Vec<u8>, PortRefusal>;
}

/// Why the host did not answer.
#[derive(Debug, PartialEq, Eq)]
pub enum PortRefusal {
    /// The host refused (the one refusal: engine, theme or level unknown, not a person, over the ceiling, no frontend).
    Refused,
    /// The connection broke or the answer is not an answer.
    Broken,
    /// No stamp from the door.
    NoStamp,
}
