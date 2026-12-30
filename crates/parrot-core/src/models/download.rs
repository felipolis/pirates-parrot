//! Download of a file, verified against its expected size and SHA-256.

use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use sha2::{Digest, Sha256};

use super::catalog::ModelFile;
use crate::error::{Error, Result};

/// Each step of reaching the server: name lookup, connecting, and waiting for
/// its answer to start.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
/// A stalled connection is abandoned after this long without receiving data.
const READ_TIMEOUT: Duration = Duration::from_secs(30);
const BUFFER_SIZE: usize = 256 * 1024;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(150);

/// Downloads `file` into `destination`, hashing while writing.
///
/// Connections do drop during a download of gigabytes. As long as the last one
/// brought new data, a new one picks up where it stopped.
///
/// `on_progress` receives the number of bytes downloaded so far, throttled to
/// a few calls per second. The download fails with [`Error::Cancelled`] as soon
/// as `cancel` is set, and with a verification error if the size or checksum
/// differ from what the catalog promises.
pub(super) fn download_verified(
    file: &ModelFile,
    destination: &File,
    cancel: &AtomicBool,
    on_progress: impl FnMut(u64),
) -> Result<()> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_resolve(Some(CONNECT_TIMEOUT))
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_recv_response(Some(CONNECT_TIMEOUT))
        .timeout_per_read(Some(READ_TIMEOUT))
        .user_agent(concat!("pirates-parrot/", env!("CARGO_PKG_VERSION")))
        .build()
        .into();

    let mut transfer = Transfer {
        writer: BufWriter::new(destination),
        hasher: Sha256::new(),
        received: 0,
        last_report: Instant::now(),
        on_progress,
    };
    while transfer.received < file.size {
        let before = transfer.received;
        let Err(error) = transfer.continue_from(&agent, file, cancel) else {
            break;
        };
        let connection_dropped = matches!(error, Error::Io(_) | Error::Http(_));
        if !connection_dropped || transfer.received == before {
            return Err(error);
        }
        log::warn!(
            "the download stopped at {} bytes, resuming: {error}",
            transfer.received
        );
    }
    transfer.verify(file)?;
    destination.sync_all()?;
    Ok(())
}

/// A download under way, which may take several connections.
struct Transfer<'a, F> {
    writer: BufWriter<&'a File>,
    hasher: Sha256,
    received: u64,
    last_report: Instant,
    on_progress: F,
}

impl<F: FnMut(u64)> Transfer<'_, F> {
    /// Opens a connection and receives as much of the rest as it delivers.
    fn continue_from(
        &mut self,
        agent: &ureq::Agent,
        file: &ModelFile,
        cancel: &AtomicBool,
    ) -> Result<()> {
        let mut request = agent.get(file.url);
        if self.received > 0 {
            request = request.header("Range", format!("bytes={}-", self.received));
        }
        let mut response = request.call()?;
        // A server that ignores the range starts over; so must the count.
        if self.received > 0 && response.status() != 206 {
            return Err(Error::CannotResume);
        }

        let mut body = response.body_mut().as_reader();
        let mut buffer = vec![0; BUFFER_SIZE];
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err(Error::Cancelled);
            }
            let read = body.read(&mut buffer)?;
            if read == 0 {
                return Ok(());
            }
            self.take(&buffer[..read], file.size)?;
        }
    }

    fn take(&mut self, chunk: &[u8], expected: u64) -> Result<()> {
        // A server sending more than expected cannot have the right file; stop
        // before it fills the disk.
        let received = self.received + chunk.len() as u64;
        if received > expected {
            return Err(Error::WrongDownloadSize { expected, received });
        }
        self.writer.write_all(chunk)?;
        self.hasher.update(chunk);
        self.received = received;

        if self.last_report.elapsed() >= PROGRESS_INTERVAL {
            (self.on_progress)(received);
            self.last_report = Instant::now();
        }
        Ok(())
    }

    fn verify(mut self, file: &ModelFile) -> Result<()> {
        self.writer.flush()?;
        (self.on_progress)(self.received);
        if self.received != file.size {
            return Err(Error::WrongDownloadSize {
                expected: file.size,
                received: self.received,
            });
        }
        if to_hex(&self.hasher.finalize()) != file.sha256 {
            return Err(Error::ChecksumMismatch);
        }
        Ok(())
    }
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Seek};
    use std::net::TcpListener;
    use std::thread;

    use super::*;

    const CONTENT: &[u8] = b"Yo-ho-ho, and a bottle of rum!";

    /// Serves [`CONTENT`] on this computer, hanging up after `per_connection`
    /// bytes of it each time. Returns the file's address.
    fn serve(per_connection: usize, resumes: bool) -> &'static str {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/model.gguf", listener.local_addr().unwrap());
        thread::spawn(move || {
            for connection in listener.incoming() {
                let mut connection = connection.unwrap();
                let start = requested_start(&connection).filter(|_| resumes);
                let status = if start.is_some() {
                    "206 Partial Content"
                } else {
                    "200 OK"
                };
                let rest = &CONTENT[start.unwrap_or(0)..];
                let head = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    rest.len()
                );
                connection.write_all(head.as_bytes()).unwrap();
                connection
                    .write_all(&rest[..rest.len().min(per_connection)])
                    .unwrap();
            }
        });
        url.leak()
    }

    /// Where the request asks to start, if it asks for part of the file.
    fn requested_start(connection: &std::net::TcpStream) -> Option<usize> {
        BufReader::new(connection)
            .lines()
            .map(|line| line.unwrap().to_lowercase())
            .take_while(|line| !line.is_empty())
            .filter_map(|line| {
                let range = line.strip_prefix("range: bytes=")?;
                range.strip_suffix('-')?.parse().ok()
            })
            .last()
    }

    fn download(url: &'static str, sha256: &'static str) -> Result<Vec<u8>> {
        let model = ModelFile {
            url,
            size: CONTENT.len() as u64,
            sha256,
        };
        let mut file = tempfile::tempfile()?;
        download_verified(&model, &file, &AtomicBool::new(false), |_| {})?;
        let mut downloaded = Vec::new();
        file.rewind()?;
        file.read_to_end(&mut downloaded)?;
        Ok(downloaded)
    }

    fn checksum() -> &'static str {
        to_hex(&Sha256::digest(CONTENT)).leak()
    }

    #[test]
    fn picks_up_where_a_dropped_connection_stopped() {
        let downloaded = download(serve(8, true), checksum()).unwrap();

        assert_eq!(downloaded, CONTENT);
    }

    #[test]
    fn gives_up_when_a_connection_brings_nothing_new() {
        let result = download(serve(0, true), checksum());

        assert!(matches!(result, Err(Error::Io(_) | Error::Http(_))));
    }

    #[test]
    fn never_joins_the_pieces_of_a_server_that_starts_over() {
        let result = download(serve(8, false), checksum());

        assert!(matches!(result, Err(Error::CannotResume)));
    }

    #[test]
    fn refuses_a_file_that_is_not_the_expected_one() {
        let result = download(serve(CONTENT.len(), true), "0000");

        assert!(matches!(result, Err(Error::ChecksumMismatch)));
    }
}
