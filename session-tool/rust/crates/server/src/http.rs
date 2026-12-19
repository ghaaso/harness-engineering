//! The HTTP/1.1 the page speaks, on the standard library only: one request per connection, answered, then closed; a
//! `/live` stream stays open and is sent in chunks.

use std::io::{Read, Write};

/// The most bytes of a request head read (Node's default header limit); a longer head is answered 431.
pub const HEAD_MAX: usize = 16_384;

const READ_CHUNK: usize = 8192;

/// The request line and headers of one request.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Head {
    /// `GET`, `POST`, ...
    pub method: String,
    /// The request target as sent (`/file?path=...`).
    pub target: String,
    /// `HTTP/1.1` or `HTTP/1.0`.
    pub version: String,
    /// The headers in their order, names as sent.
    pub headers: Vec<(String, String)>,
}

impl Head {
    /// The first header of that name, its case ignored.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
}

/// What reading a request gave.
#[derive(Debug, PartialEq, Eq)]
pub enum Incoming {
    /// A request: its head and as much of its body as was asked for.
    Request(Head, Vec<u8>),
    /// The head is longer than [`HEAD_MAX`].
    TooLarge,
    /// Not HTTP as far as the head or the body framing goes.
    Bad,
    /// The other side closed before sending anything.
    Closed,
}

/// Bytes read from the connection and not used yet.
struct Input<'a, R> {
    src: &'a mut R,
    buf: Vec<u8>,
}

impl<R: Read> Input<'_, R> {
    /// Reads once more; false at the end of the stream, on an error or a time-out.
    fn more(&mut self) -> bool {
        let mut chunk = [0u8; READ_CHUNK];
        match self.src.read(&mut chunk) {
            Ok(0) | Err(_) => false,
            Ok(n) => {
                self.buf
                    .extend_from_slice(chunk.get(..n).unwrap_or_default());
                true
            }
        }
    }

    /// Takes the first `n` bytes of the buffer (fewer if it holds fewer).
    fn take_front(&mut self, n: usize) -> Vec<u8> {
        let rest = self.buf.split_off(n.min(self.buf.len()));
        std::mem::replace(&mut self.buf, rest)
    }

    /// One line ending in CRLF, without it; `None` at the end of the stream or past `max` bytes.
    fn line(&mut self, max: usize) -> Option<Vec<u8>> {
        loop {
            if let Some(at) = find(&self.buf, b"\r\n") {
                let line = self.take_front(at);
                self.take_front(2);
                return Some(line);
            }
            if self.buf.len() > max || !self.more() {
                return None;
            }
        }
    }

    /// Up to `n` bytes; fewer when the stream ends first.
    fn bytes(&mut self, n: usize) -> Vec<u8> {
        while self.buf.len() < n {
            if !self.more() {
                break;
            }
        }
        self.take_front(n)
    }
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Reads one request: the head, then at most `body_max` bytes of the body (by `content-length` or chunked).
pub fn read_request<R: Read>(src: &mut R, body_max: usize) -> Incoming {
    let mut input = Input {
        src,
        buf: Vec::new(),
    };
    let end = loop {
        if let Some(at) = find(&input.buf, b"\r\n\r\n") {
            break at;
        }
        if input.buf.len() > HEAD_MAX {
            return Incoming::TooLarge;
        }
        if !input.more() {
            return if input.buf.is_empty() {
                Incoming::Closed
            } else {
                Incoming::Bad
            };
        }
    };
    if end > HEAD_MAX {
        return Incoming::TooLarge;
    }
    let head_bytes = input.take_front(end);
    input.take_front(4);
    let Some(head) = parse_head(&String::from_utf8_lossy(&head_bytes)) else {
        return Incoming::Bad;
    };
    let chunked = head
        .header("transfer-encoding")
        .is_some_and(|v| v.to_ascii_lowercase().contains("chunked"));
    let body = if chunked {
        match read_chunked(&mut input, body_max) {
            Some(b) => b,
            None => return Incoming::Bad,
        }
    } else {
        match head.header("content-length") {
            None => Vec::new(),
            Some(v) => match v.trim().parse::<usize>() {
                Ok(n) => input.bytes(n.min(body_max)),
                Err(_) => return Incoming::Bad,
            },
        }
    };
    Incoming::Request(head, body)
}

/// The request line and the headers; `None` when the line is not `METHOD TARGET VERSION` or a header has no colon.
pub fn parse_head(text: &str) -> Option<Head> {
    let mut lines = text.split("\r\n");
    let mut first = lines.next()?.split(' ').filter(|s| !s.is_empty());
    let (method, target, version) = (first.next()?, first.next()?, first.next()?);
    if first.next().is_some() || !version.starts_with("HTTP/1.") {
        return None;
    }
    let mut headers = Vec::new();
    for l in lines {
        let (k, v) = l.split_once(':')?;
        if k.is_empty() || k.contains([' ', '\t']) {
            return None;
        }
        headers.push((k.to_string(), v.trim_matches([' ', '\t']).to_string()));
    }
    Some(Head {
        method: method.to_string(),
        target: target.to_string(),
        version: version.to_string(),
        headers,
    })
}

/// A chunked body, kept up to `max` bytes; reading stops there. `None` when a chunk size is not hexadecimal.
fn read_chunked<R: Read>(input: &mut Input<'_, R>, max: usize) -> Option<Vec<u8>> {
    let mut body = Vec::new();
    loop {
        let line = input.line(HEAD_MAX)?;
        let text = String::from_utf8_lossy(&line);
        let size_text = text.split(';').next().unwrap_or_default().trim();
        let size = usize::from_str_radix(size_text, 16).ok()?;
        if size == 0 {
            return Some(body);
        }
        let room = max.saturating_sub(body.len());
        let got = input.bytes(size.min(room));
        let short = got.len() < size.min(room);
        body.extend_from_slice(&got);
        if body.len() >= max || short {
            return Some(body);
        }
        input.line(HEAD_MAX)?;
    }
}

fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        403 => "Forbidden",
        404 => "Not Found",
        431 => "Request Header Fields Too Large",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        _ => "",
    }
}

/// One whole answer, then the connection closes. `head_only` leaves the body out (a `HEAD` request).
///
/// # Errors
/// The write's error when the other side has gone.
pub fn respond<W: Write>(
    out: &mut W,
    status: u16,
    headers: &[(&str, &str)],
    body: &[u8],
    head_only: bool,
) -> std::io::Result<()> {
    let mut head = format!("HTTP/1.1 {status} {}\r\n", reason(status));
    for (k, v) in headers {
        head.push_str(k);
        head.push_str(": ");
        head.push_str(v);
        head.push_str("\r\n");
    }
    head.push_str(&format!(
        "content-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    ));
    out.write_all(head.as_bytes())?;
    if !head_only {
        out.write_all(body)?;
    }
    out.flush()
}

/// The head of a server-sent event stream, as today's `/live` sends it; the events follow as chunks.
///
/// # Errors
/// The write's error when the other side has gone.
pub fn start_stream<W: Write>(out: &mut W) -> std::io::Result<()> {
    out.write_all(
        b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\ncache-control: no-store\r\nconnection: keep-alive\r\ntransfer-encoding: chunked\r\n\r\n",
    )?;
    out.flush()
}

/// One chunk of a stream; an empty one is not sent (it would end the stream).
///
/// # Errors
/// The write's error when the other side has gone.
pub fn chunk<W: Write>(out: &mut W, data: &[u8]) -> std::io::Result<()> {
    if data.is_empty() {
        return Ok(());
    }
    out.write_all(format!("{:x}\r\n", data.len()).as_bytes())?;
    out.write_all(data)?;
    out.write_all(b"\r\n")?;
    out.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(raw: &[u8], max: usize) -> Incoming {
        let mut src = raw;
        read_request(&mut src, max)
    }

    #[test]
    fn a_get_is_read_with_its_headers() {
        let r = read(
            b"GET /file?path=a HTTP/1.1\r\nHost: 127.0.0.1:7419\r\nSec-Fetch-Site: same-origin\r\n\r\n",
            10,
        );
        let Incoming::Request(head, body) = r else {
            unreachable!("not a request")
        };
        assert_eq!(head.method, "GET");
        assert_eq!(head.target, "/file?path=a");
        assert_eq!(head.header("host"), Some("127.0.0.1:7419"));
        assert_eq!(head.header("SEC-FETCH-SITE"), Some("same-origin"));
        assert!(body.is_empty());
    }

    #[test]
    fn a_body_is_read_by_its_length_up_to_the_limit() {
        let r = read(
            b"POST /outbox HTTP/1.1\r\nContent-Length: 10\r\n\r\n0123456789",
            4,
        );
        assert!(matches!(r, Incoming::Request(_, ref b) if b == b"0123"));
    }

    #[test]
    fn a_chunked_body_is_joined() {
        let r = read(
            b"POST /outbox HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n3\r\nabc\r\n2;x=y\r\nde\r\n0\r\n\r\n",
            100,
        );
        assert!(matches!(r, Incoming::Request(_, ref b) if b == b"abcde"));
    }

    #[test]
    fn bad_and_closed_and_too_large_are_told_apart() {
        assert_eq!(read(b"", 1), Incoming::Closed);
        assert_eq!(read(b"GET /\r\n\r\n", 1), Incoming::Bad);
        assert_eq!(
            read(b"GET / HTTP/1.1\r\nno colon\r\n\r\n", 1),
            Incoming::Bad
        );
        assert_eq!(
            read(b"GET / HTTP/1.1\r\nContent-Length: x\r\n\r\n", 1),
            Incoming::Bad
        );
        let long = [
            b"GET / HTTP/1.1\r\nX: ".as_slice(),
            &[b'a'; HEAD_MAX],
            b"\r\n\r\n",
        ]
        .concat();
        assert_eq!(read(&long, 1), Incoming::TooLarge);
    }

    #[test]
    fn an_answer_carries_its_length_and_closes() {
        let mut out = Vec::new();
        assert!(
            respond(
                &mut out,
                404,
                &[("content-type", "application/json")],
                b"{\"ok\":false}",
                false
            )
            .is_ok()
        );
        let text = String::from_utf8_lossy(&out);
        assert!(text.starts_with("HTTP/1.1 404 Not Found\r\ncontent-type: application/json\r\n"));
        assert!(text.ends_with("content-length: 12\r\nconnection: close\r\n\r\n{\"ok\":false}"));
    }

    #[test]
    fn a_chunk_is_framed_in_hex() {
        let mut out = Vec::new();
        assert!(chunk(&mut out, &[b'x'; 26]).is_ok() && chunk(&mut out, b"").is_ok());
        assert!(out.starts_with(b"1a\r\nxxxx") && out.ends_with(b"x\r\n"));
    }
}
