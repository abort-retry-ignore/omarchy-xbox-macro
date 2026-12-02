//! Talks to the running hd2-macro daemon over its unix socket, the same one
//! `hd2-macro reload` / `hd2-macro status` use.

use std::{
    io::{Read, Write},
    os::unix::{fs::MetadataExt, net::UnixStream},
    path::PathBuf,
    time::Duration,
};

fn socket_path() -> PathBuf {
    let dir = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let uid = std::fs::metadata("/proc/self").map(|m| m.uid()).unwrap_or(1000);
            PathBuf::from(format!("/run/user/{uid}"))
        });
    dir.join("hd2-macro.sock")
}

/// Send one command, return the daemon's reply, or `None` if it isn't running.
pub fn talk(cmd: &str) -> Option<String> {
    let mut s = UnixStream::connect(socket_path()).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
    s.set_write_timeout(Some(Duration::from_secs(3))).ok()?;
    s.write_all(cmd.as_bytes()).ok()?;
    let mut reply = String::new();
    s.read_to_string(&mut reply).ok()?;
    Some(reply.trim().to_string())
}
