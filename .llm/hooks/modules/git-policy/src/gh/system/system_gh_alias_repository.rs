use crate::gh::api::GhAliasRepository;
use crate::gh::model::GhAliasError;
use crate::util::{StrExt, decode_process_text};
use std::io::{ErrorKind, Read};
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::{Child, Command, Stdio};
use std::sync::OnceLock;
use std::thread;
use std::time::{Duration, Instant};

pub(crate) struct SystemGhAliasRepository {
    listing: OnceLock<String>,
}

impl SystemGhAliasRepository {
    pub(crate) fn new() -> Self {
        Self {
            listing: OnceLock::new(),
        }
    }

    fn read_output(reader: &mut UnixStream, deadline: Instant) -> Option<Vec<u8>> {
        let mut output = Vec::new();
        let mut chunk = [0; Self::CHUNK_LENGTH];
        while Instant::now() < deadline {
            match reader.read(&mut chunk) {
                Ok(0) => return Some(output),
                Ok(count) => output.extend(chunk.iter().take(count)),
                Err(error) if error.kind() == ErrorKind::WouldBlock => thread::sleep(Self::PAUSE),
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(_) => return None,
            }
        }
        None
    }

    fn await_exit(child: &mut Child, deadline: Instant) -> std::io::Result<bool> {
        loop {
            if child.try_wait()?.is_some() {
                return Ok(true);
            }
            if Instant::now() >= deadline {
                return Ok(false);
            }
            thread::sleep(Self::PAUSE);
        }
    }

    fn load_listing() -> Result<String, GhAliasError> {
        let to_error = |error: std::io::Error| GhAliasError::Stop {
            source: Box::new(error),
        };
        let Ok((mut reader, writer)) = UnixStream::pair() else {
            return Ok(String::new());
        };
        if reader.set_nonblocking(true).is_err() {
            return Ok(String::new());
        }
        let spawned = Command::new("gh")
            .args(["alias", "list"])
            .stdin(Stdio::null())
            .stdout(Stdio::from(OwnedFd::from(writer)))
            .stderr(Stdio::null())
            .spawn();
        let Ok(mut child) = spawned else {
            return Ok(String::new());
        };
        let deadline = Instant::now() + Self::DEADLINE;
        let output = Self::read_output(&mut reader, deadline);
        let has_exited = Self::await_exit(&mut child, deadline).map_err(to_error)?;
        if !has_exited {
            child.kill().and_then(|()| child.wait()).map_err(to_error)?;
            return Ok(String::new());
        }
        let listing = output.as_deref().map(decode_process_text);
        Ok(listing.unwrap_or_default())
    }

    const CHUNK_LENGTH: usize = 4096;
    const DEADLINE: Duration = Duration::from_secs(3);
    const PAUSE: Duration = Duration::from_millis(2);
}

impl GhAliasRepository for SystemGhAliasRepository {
    fn find_expansion(&self, name: &str) -> Result<Option<String>, GhAliasError> {
        let listing = match self.listing.get() {
            Some(listing) => listing,
            None => {
                let loaded = Self::load_listing()?;
                self.listing.get_or_init(|| loaded)
            }
        };
        let lines = listing.split_python_lines().into_iter();
        let mut aliases = lines.map(|line| {
            let separator = if line.contains('\t') { '\t' } else { ':' };
            line.split_once(separator).unwrap_or((line, ""))
        });
        let found = aliases.find(|(alias, _)| {
            let written = alias.strip_spaces();
            written.strip_suffix(':').unwrap_or(written) == name
        });
        let Some((_, expansion)) = found else {
            return Ok(None);
        };
        let expansion = expansion.strip_spaces().trim_matches(['\'', '"']);
        Ok((!expansion.is_empty()).then(|| expansion.to_owned()))
    }
}
