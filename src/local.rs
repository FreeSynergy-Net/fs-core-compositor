//! The adapter of the attach port over the local connection: maps the port to `AttachClient` of fs-connection-local.
//!
//! Pattern: Adapter.

use std::io::{Read, Write};

use fs_connection_local::{AttachClient, AttachError, Stamper};

use crate::port::{Attachment, PortRefusal, ProgramDescription};

/// An attachment over one local connection. Dropping it ends the connection, which detaches.
pub struct LocalAttachment<S: Read + Write, T: Stamper> {
    client: AttachClient<S, T>,
}

impl<S: Read + Write, T: Stamper> LocalAttachment<S, T> {
    /// Wraps an attached client.
    pub fn new(client: AttachClient<S, T>) -> Self {
        Self { client }
    }
}

fn refusal(error: &AttachError) -> PortRefusal {
    match error {
        AttachError::Refused => PortRefusal::Refused,
        AttachError::NoStamp => PortRefusal::NoStamp,
        _ => PortRefusal::Broken,
    }
}

impl<S: Read + Write, T: Stamper> Attachment for LocalAttachment<S, T> {
    fn description(&mut self) -> Result<ProgramDescription, PortRefusal> {
        let described = self.client.description().map_err(|e| refusal(&e))?;
        Ok(ProgramDescription {
            program: described.program,
            version: described.version,
            document: described.document,
        })
    }

    fn view_session(&mut self) -> Result<Vec<u8>, PortRefusal> {
        self.client.view_session().map_err(|e| refusal(&e))
    }
}
