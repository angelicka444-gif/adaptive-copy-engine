//! Bounded streaming for the copy engine.
//!
//! This module deliberately does not open paths, create temporary files, flush,
//! or publish destinations. Its caller owns the destination transaction and must
//! flush/sync the temporary file before publishing it.

use std::fmt;
use std::io::{self, Read, Write};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

/// Default bounded transfer buffer (1 MiB).
pub const DEFAULT_BUFFER_SIZE: usize = 1024 * 1024;
/// Hard upper bound for a single transfer buffer (8 MiB).
pub const MAX_BUFFER_SIZE: usize = 8 * 1024 * 1024;

/// A cloneable, cooperative cancellation signal.
///
/// Cancellation is checked between read/write calls. It cannot interrupt an
/// arbitrary blocking reader or writer implementation while that call runs.
#[derive(Clone, Debug, Default)]
pub struct CancellationToken(Arc<AtomicBool>);

impl CancellationToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StreamCopyOptions {
    pub buffer_size: usize,
}

impl Default for StreamCopyOptions {
    fn default() -> Self {
        Self {
            buffer_size: DEFAULT_BUFFER_SIZE,
        }
    }
}

/// Failure while streaming bytes from a reader to a writer.
///
/// bytes_written counts bytes successfully accepted by the writer; it does
/// not claim that those bytes have been flushed or made durable.
#[derive(Debug)]
pub enum StreamCopyError {
    InvalidBufferSize {
        requested: usize,
    },
    Cancelled {
        bytes_written: u64,
    },
    Read {
        source: io::Error,
        bytes_written: u64,
    },
    Write {
        source: io::Error,
        bytes_written: u64,
    },
    ByteCountOverflow {
        bytes_written: u64,
    },
}

impl StreamCopyError {
    pub fn bytes_written(&self) -> u64 {
        match self {
            Self::InvalidBufferSize { .. } => 0,
            Self::Cancelled { bytes_written }
            | Self::Read { bytes_written, .. }
            | Self::Write { bytes_written, .. }
            | Self::ByteCountOverflow { bytes_written } => *bytes_written,
        }
    }
}

impl fmt::Display for StreamCopyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBufferSize { requested } => write!(
                formatter,
                "buffer size {requested} is outside 1..={MAX_BUFFER_SIZE} bytes"
            ),
            Self::Cancelled { bytes_written } => {
                write!(formatter, "copy cancelled after {bytes_written} bytes")
            }
            Self::Read {
                source,
                bytes_written,
            } => write!(
                formatter,
                "read failed after {bytes_written} bytes: {source}"
            ),
            Self::Write {
                source,
                bytes_written,
            } => write!(
                formatter,
                "write failed after {bytes_written} bytes: {source}"
            ),
            Self::ByteCountOverflow { bytes_written } => write!(
                formatter,
                "byte counter overflow after {bytes_written} bytes"
            ),
        }
    }
}

impl std::error::Error for StreamCopyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read { source, .. } | Self::Write { source, .. } => Some(source),
            Self::InvalidBufferSize { .. }
            | Self::Cancelled { .. }
            | Self::ByteCountOverflow { .. } => None,
        }
    }
}

/// Copies a stream using one bounded buffer and correctly handles short I/O.
///
/// Interrupted operations are retried. Cancellation and I/O errors return the
/// exact count of bytes successfully written, allowing a transaction owner to
/// discard its temporary destination without mistaking a partial copy for
/// success. This function does not flush the writer.
pub fn copy_stream<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    cancellation: &CancellationToken,
    options: StreamCopyOptions,
) -> Result<u64, StreamCopyError> {
    if options.buffer_size == 0 || options.buffer_size > MAX_BUFFER_SIZE {
        return Err(StreamCopyError::InvalidBufferSize {
            requested: options.buffer_size,
        });
    }

    let mut buffer = vec![0_u8; options.buffer_size];
    let mut bytes_written = 0_u64;

    loop {
        if cancellation.is_cancelled() {
            return Err(StreamCopyError::Cancelled { bytes_written });
        }

        let bytes_read = loop {
            if cancellation.is_cancelled() {
                return Err(StreamCopyError::Cancelled { bytes_written });
            }

            match reader.read(&mut buffer) {
                Ok(count) => break count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(source) => {
                    return Err(StreamCopyError::Read {
                        source,
                        bytes_written,
                    });
                }
            }
        };

        // Observe cancellation even when the read just returned EOF.
        if cancellation.is_cancelled() {
            return Err(StreamCopyError::Cancelled { bytes_written });
        }
        if bytes_read == 0 {
            return Ok(bytes_written);
        }

        // Check the whole chunk before writing any part of it. This prevents a
        // counter overflow from occurring after bytes have already been sent.
        let chunk_size = u64::try_from(bytes_read)
            .map_err(|_| StreamCopyError::ByteCountOverflow { bytes_written })?;
        if bytes_written.checked_add(chunk_size).is_none() {
            return Err(StreamCopyError::ByteCountOverflow { bytes_written });
        }

        let mut offset = 0;
        while offset < bytes_read {
            if cancellation.is_cancelled() {
                return Err(StreamCopyError::Cancelled { bytes_written });
            }

            match writer.write(&buffer[offset..bytes_read]) {
                Ok(0) => {
                    return Err(StreamCopyError::Write {
                        source: io::Error::new(
                            io::ErrorKind::WriteZero,
                            "writer accepted zero bytes",
                        ),
                        bytes_written,
                    });
                }
                Ok(count) => {
                    let remaining = bytes_read - offset;
                    if count > remaining {
                        return Err(StreamCopyError::Write {
                            source: io::Error::new(
                                io::ErrorKind::InvalidData,
                                "writer reported more bytes than supplied",
                            ),
                            bytes_written,
                        });
                    }
                    // count <= bytes_read, whose conversion to u64 above
                    // already succeeded; the whole-chunk overflow check also
                    // guarantees this addition cannot overflow.
                    bytes_written += count as u64;
                    offset += count;
                }
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                Err(source) => {
                    return Err(StreamCopyError::Write {
                        source,
                        bytes_written,
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    struct ChunkedReader {
        inner: Cursor<Vec<u8>>,
        maximum_chunk: usize,
    }

    impl Read for ChunkedReader {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            let length = buffer.len().min(self.maximum_chunk);
            self.inner.read(&mut buffer[..length])
        }
    }

    struct ChunkedWriter {
        bytes: Vec<u8>,
        maximum_chunk: usize,
    }

    impl Write for ChunkedWriter {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            let length = buffer.len().min(self.maximum_chunk);
            self.bytes.extend_from_slice(&buffer[..length]);
            Ok(length)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct ErrorAfterReader {
        inner: Cursor<Vec<u8>>,
        first_read_done: bool,
    }

    impl Read for ErrorAfterReader {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if self.first_read_done {
                return Err(io::Error::other("injected read failure"));
            }
            self.first_read_done = true;
            self.inner.read(buffer)
        }
    }

    struct ErrorAfterWriter {
        bytes: Vec<u8>,
        remaining_before_error: usize,
    }

    impl Write for ErrorAfterWriter {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            if self.remaining_before_error == 0 {
                return Err(io::Error::other("injected write failure"));
            }
            let length = buffer.len().min(self.remaining_before_error);
            self.bytes.extend_from_slice(&buffer[..length]);
            self.remaining_before_error -= length;
            Ok(length)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct InterruptOnceReader {
        inner: Cursor<Vec<u8>>,
        interrupted: bool,
    }

    impl Read for InterruptOnceReader {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            if !self.interrupted {
                self.interrupted = true;
                return Err(io::Error::from(io::ErrorKind::Interrupted));
            }
            self.inner.read(buffer)
        }
    }

    struct InterruptOnceWriter {
        bytes: Vec<u8>,
        interrupted: bool,
    }

    impl Write for InterruptOnceWriter {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            if !self.interrupted {
                self.interrupted = true;
                return Err(io::Error::from(io::ErrorKind::Interrupted));
            }
            self.bytes.extend_from_slice(buffer);
            Ok(buffer.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct ZeroWriter;

    impl Write for ZeroWriter {
        fn write(&mut self, _buffer: &[u8]) -> io::Result<usize> {
            Ok(0)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct CancellingWriter {
        bytes: Vec<u8>,
        cancellation: CancellationToken,
        maximum_chunk: usize,
    }

    impl Write for CancellingWriter {
        fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
            let length = buffer.len().min(self.maximum_chunk);
            self.bytes.extend_from_slice(&buffer[..length]);
            self.cancellation.cancel();
            Ok(length)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn options(buffer_size: usize) -> StreamCopyOptions {
        StreamCopyOptions { buffer_size }
    }

    #[test]
    fn copies_with_short_reads_and_short_writes() {
        let expected = (0..100_000)
            .map(|value| (value % 251) as u8)
            .collect::<Vec<_>>();
        let mut reader = ChunkedReader {
            inner: Cursor::new(expected.clone()),
            maximum_chunk: 997,
        };
        let mut writer = ChunkedWriter {
            bytes: Vec::new(),
            maximum_chunk: 113,
        };

        let copied = copy_stream(
            &mut reader,
            &mut writer,
            &CancellationToken::new(),
            options(4096),
        )
        .unwrap();

        assert_eq!(copied, expected.len() as u64);
        assert_eq!(writer.bytes, expected);
    }

    #[test]
    fn retries_interrupted_reads_and_writes() {
        let expected = b"retry interrupted operations".to_vec();
        let mut reader = InterruptOnceReader {
            inner: Cursor::new(expected.clone()),
            interrupted: false,
        };
        let mut writer = InterruptOnceWriter {
            bytes: Vec::new(),
            interrupted: false,
        };

        let copied = copy_stream(
            &mut reader,
            &mut writer,
            &CancellationToken::new(),
            options(8),
        )
        .unwrap();

        assert_eq!(copied, expected.len() as u64);
        assert_eq!(writer.bytes, expected);
    }

    #[test]
    fn reports_read_failure_after_preserving_exact_written_count() {
        let expected = b"read fails later".to_vec();
        let mut reader = ErrorAfterReader {
            inner: Cursor::new(expected[..4].to_vec()),
            first_read_done: false,
        };
        let mut writer = Vec::new();

        let error = copy_stream(
            &mut reader,
            &mut writer,
            &CancellationToken::new(),
            options(16),
        )
        .unwrap_err();

        assert_eq!(error.bytes_written(), 4);
        assert!(matches!(error, StreamCopyError::Read { .. }));
        assert_eq!(writer, expected[..4]);
    }

    #[test]
    fn reports_write_failure_after_short_write() {
        let mut reader = Cursor::new(b"abcdefgh".to_vec());
        let mut writer = ErrorAfterWriter {
            bytes: Vec::new(),
            remaining_before_error: 3,
        };

        let error = copy_stream(
            &mut reader,
            &mut writer,
            &CancellationToken::new(),
            options(8),
        )
        .unwrap_err();

        assert_eq!(error.bytes_written(), 3);
        assert!(matches!(error, StreamCopyError::Write { .. }));
        assert_eq!(writer.bytes, b"abc");
    }

    #[test]
    fn write_zero_is_an_error_not_success() {
        let mut reader = Cursor::new(b"cannot silently truncate".to_vec());
        let error = copy_stream(
            &mut reader,
            &mut ZeroWriter,
            &CancellationToken::new(),
            options(8),
        )
        .unwrap_err();

        assert_eq!(error.bytes_written(), 0);
        match error {
            StreamCopyError::Write { source, .. } => {
                assert_eq!(source.kind(), io::ErrorKind::WriteZero);
            }
            other => panic!("expected write error, got {other:?}"),
        }
    }

    #[test]
    fn cancellation_reports_partial_temp_bytes_without_success() {
        let cancellation = CancellationToken::new();
        let mut reader = Cursor::new(b"cancel while writing".to_vec());
        let mut writer = CancellingWriter {
            bytes: Vec::new(),
            cancellation: cancellation.clone(),
            maximum_chunk: 3,
        };

        let error = copy_stream(&mut reader, &mut writer, &cancellation, options(8)).unwrap_err();

        assert!(matches!(error, StreamCopyError::Cancelled { bytes_written: 3 }));
        assert_eq!(writer.bytes, b"can");
    }

    #[test]
    fn pre_cancelled_copy_does_not_read_or_write() {
        let cancellation = CancellationToken::new();
        cancellation.cancel();
        let mut reader = Cursor::new(b"never copied".to_vec());
        let mut writer = Vec::new();

        let error =
            copy_stream(&mut reader, &mut writer, &cancellation, options(8)).unwrap_err();

        assert!(matches!(error, StreamCopyError::Cancelled { bytes_written: 0 }));
        assert!(writer.is_empty());
        assert_eq!(reader.position(), 0);
    }

    #[test]
    fn rejects_zero_and_oversized_buffers() {
        let mut reader = Cursor::new(Vec::<u8>::new());
        let mut writer = Vec::new();

        for requested in [0, MAX_BUFFER_SIZE + 1] {
            let error = copy_stream(
                &mut reader,
                &mut writer,
                &CancellationToken::new(),
                options(requested),
            )
            .unwrap_err();
            assert!(matches!(
                error,
                StreamCopyError::InvalidBufferSize { requested: size } if size == requested
            ));
        }
    }

    #[test]
    fn empty_input_succeeds_without_writes() {
        let mut reader = Cursor::new(Vec::<u8>::new());
        let mut writer = Vec::new();

        let copied = copy_stream(
            &mut reader,
            &mut writer,
            &CancellationToken::new(),
            options(1),
        )
        .unwrap();

        assert_eq!(copied, 0);
        assert!(writer.is_empty());
    }
}
