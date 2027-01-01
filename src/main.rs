//! The frontend process: asks an attach port for the pages of a running program and draws them in the live window.
//! Skeleton: the port is a trait; the real port (attach.capnp over the local connection) replaces the test double in tests only.

mod local;
mod port;

fn main() {
    eprintln!("fs-core-window: skeleton (no port wired yet)");
}
