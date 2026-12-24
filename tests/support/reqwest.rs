//! A stand-in for the few parts of `reqwest` that a Blasto program calls.
//! It sends real HTTP/1.1 over a real socket with only Rust's own library, so
//! `cargo test --offline` can compile and run a generated program unchanged.
//! It knows nothing about TLS. The ignored tests use the real package.
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

#[derive(Debug)]
pub enum Error {
    Timeout,
    Connect,
    Builder,
    Broken,
}

impl Error {
    pub fn is_timeout(&self) -> bool {
        matches!(self, Self::Timeout)
    }
    pub fn is_connect(&self) -> bool {
        matches!(self, Self::Connect)
    }
    pub fn is_builder(&self) -> bool {
        matches!(self, Self::Builder)
    }
}

impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        use std::io::ErrorKind::{TimedOut, WouldBlock};
        match error.kind() {
            TimedOut | WouldBlock => Self::Timeout,
            _ => Self::Broken,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct Method(String);

impl Method {
    pub const GET: Method = Method(String::new());
    pub const POST: PostMethod = PostMethod("POST");
    pub const HEAD: PostMethod = PostMethod("HEAD");

    pub fn from_bytes(name: &[u8]) -> Result<Self, Error> {
        String::from_utf8(name.to_vec())
            .map(Self)
            .map_err(|_| Error::Builder)
    }
    fn name(&self) -> &str {
        if self.0.is_empty() {
            "GET"
        } else {
            &self.0
        }
    }
}

pub struct PostMethod(&'static str);

impl PartialEq<PostMethod> for Method {
    fn eq(&self, other: &PostMethod) -> bool {
        self.0 == other.0
    }
}

#[derive(Clone)]
pub struct Url {
    scheme: String,
    site: String,
    path: String,
}

impl Url {
    pub fn parse(text: &str) -> Result<Self, Error> {
        let (scheme, rest) = text.split_once("://").ok_or(Error::Builder)?;
        let end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let (site, path) = rest.split_at(end);
        let slash = if path.starts_with('/') { "" } else { "/" };
        Ok(Self {
            scheme: scheme.into(),
            site: site.into(),
            path: format!("{slash}{path}"),
        })
    }
    pub fn join(&self, place: &str) -> Result<Self, Error> {
        if place.contains("://") {
            return Self::parse(place);
        }
        if let Some(rest) = place.strip_prefix("//") {
            return Self::parse(&format!("{}://{rest}", self.scheme));
        }
        let path = self.path.split(['?', '#']).next().unwrap_or("/");
        let folder = &path[..=path.rfind('/').unwrap_or(0)];
        let folder = if place.starts_with('/') { "" } else { folder };
        Ok(Self {
            path: format!("{folder}{place}"),
            ..self.clone()
        })
    }
    pub fn scheme(&self) -> &str {
        &self.scheme
    }
    pub fn username(&self) -> &str {
        let user = self.site.split_once('@').map_or("", |(user, _)| user);
        user.split(':').next().unwrap_or("")
    }
    pub fn password(&self) -> Option<&str> {
        self.site.split_once('@')?.0.split_once(':').map(|(_, p)| p)
    }
    pub fn origin(&self) -> (String, String) {
        (self.scheme.clone(), self.site.clone())
    }
}

impl From<Url> for String {
    fn from(url: Url) -> Self {
        format!("{}://{}{}", url.scheme, url.site, url.path)
    }
}

pub trait IntoUrl {
    fn into_url(self) -> Result<Url, Error>;
}

impl IntoUrl for Url {
    fn into_url(self) -> Result<Url, Error> {
        Ok(self)
    }
}

impl IntoUrl for &str {
    fn into_url(self) -> Result<Url, Error> {
        Url::parse(self)
    }
}

impl IntoUrl for String {
    fn into_url(self) -> Result<Url, Error> {
        Url::parse(&self)
    }
}

impl IntoUrl for &String {
    fn into_url(self) -> Result<Url, Error> {
        Url::parse(self)
    }
}

pub struct StatusCode(u16);

impl StatusCode {
    pub fn as_u16(&self) -> u16 {
        self.0
    }
    pub fn is_success(&self) -> bool {
        (200..300).contains(&self.0)
    }
}

pub mod redirect {
    pub struct Policy;
    impl Policy {
        pub fn none() -> Self {
            Self
        }
    }
}

pub mod header {
    pub const LOCATION: &str = "location";

    #[derive(Clone)]
    pub struct HeaderValue(pub(crate) String);

    impl HeaderValue {
        pub fn from_str(text: &str) -> Result<Self, super::Error> {
            let plain = text
                .bytes()
                .all(|b| b == b'\t' || (b' '..=b'~').contains(&b));
            plain
                .then(|| Self(text.into()))
                .ok_or(super::Error::Builder)
        }
        pub fn set_sensitive(&mut self, _: bool) {}
        pub fn to_str(&self) -> Result<&str, super::Error> {
            Ok(&self.0)
        }
        pub fn as_bytes(&self) -> &[u8] {
            self.0.as_bytes()
        }
    }

    impl From<&String> for HeaderValue {
        fn from(text: &String) -> Self {
            Self(text.clone())
        }
    }

    impl From<String> for HeaderValue {
        fn from(text: String) -> Self {
            Self(text)
        }
    }

    impl From<&str> for HeaderValue {
        fn from(text: &str) -> Self {
            Self(text.into())
        }
    }

    pub struct HeaderName(pub(crate) String);

    impl HeaderName {
        pub fn as_str(&self) -> &str {
            &self.0
        }
    }

    pub struct HeaderMap(pub(crate) Vec<(HeaderName, HeaderValue)>);

    impl HeaderMap {
        pub fn get(&self, name: &str) -> Option<&HeaderValue> {
            let mut all = self.0.iter();
            all.find(|(other, _)| other.0 == name).map(|(_, v)| v)
        }
        pub fn iter(&self) -> impl Iterator<Item = (&HeaderName, &HeaderValue)> {
            self.0.iter().map(|(name, value)| (name, value))
        }
    }
}

pub mod blocking {
    use super::*;

    pub struct Client;
    pub struct ClientBuilder;

    impl Client {
        pub fn builder() -> ClientBuilder {
            ClientBuilder
        }
        pub fn request(&self, method: Method, url: impl IntoUrl) -> RequestBuilder {
            RequestBuilder {
                method,
                url: url
                    .into_url()
                    .unwrap_or_else(|_| Url::parse("http://127.0.0.1/").unwrap()),
                headers: String::new(),
                body: Vec::new(),
                timeout: Duration::from_secs(30),
            }
        }
    }

    impl ClientBuilder {
        pub fn timeout(self, _: Duration) -> Self {
            self
        }
        pub fn redirect(self, _: redirect::Policy) -> Self {
            self
        }
        pub fn user_agent(self, _: &str) -> Self {
            self
        }
        pub fn build(self) -> Result<Client, Error> {
            Ok(Client)
        }
    }

    pub struct RequestBuilder {
        method: Method,
        url: Url,
        headers: String,
        body: Vec<u8>,
        timeout: Duration,
    }

    impl RequestBuilder {
        pub fn timeout(mut self, timeout: Duration) -> Self {
            self.timeout = timeout;
            self
        }
        pub fn header(mut self, name: &str, value: impl Into<header::HeaderValue>) -> Self {
            self.headers += &format!("{name}: {}\r\n", value.into().0);
            self
        }
        pub fn body(mut self, body: impl Into<Vec<u8>>) -> Self {
            self.body = body.into();
            self
        }
        pub fn send(self) -> Result<Response, Error> {
            let end = Instant::now() + self.timeout;
            let site = self.url.site.as_str();
            let mut places = site.to_socket_addrs().map_err(|_| Error::Connect)?;
            let place = places.next().ok_or(Error::Connect)?;
            let mut stream =
                TcpStream::connect_timeout(&place, self.timeout).map_err(|_| Error::Connect)?;
            let left = end.saturating_duration_since(Instant::now());
            stream.set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
            let head = format!(
                "{} {} HTTP/1.1\r\nHost: {site}\r\nContent-Length: {}\r\nConnection: close\r\n{}\r\n",
                self.method.name(),
                self.url.path,
                self.body.len(),
                self.headers
            );
            stream.write_all(head.as_bytes())?;
            stream.write_all(&self.body)?;
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            reader.read_line(&mut line)?;
            let status = line.split(' ').nth(1).and_then(|code| code.parse().ok());
            let status = StatusCode(status.ok_or(Error::Broken)?);
            let mut headers = Vec::new();
            loop {
                line.clear();
                reader.read_line(&mut line)?;
                let Some((name, value)) = line.trim_end().split_once(": ") else {
                    break;
                };
                let value = header::HeaderValue(value.into());
                headers.push((header::HeaderName(name.to_ascii_lowercase()), value));
            }
            let headers = header::HeaderMap(headers);
            let size = headers.get("content-length");
            let size = size.and_then(|size| size.0.parse().ok()).unwrap_or(0);
            let empty = self.method == Method::HEAD;
            Ok(Response {
                status,
                headers,
                left: if empty { 0 } else { size },
                reader,
            })
        }
    }

    pub struct Response {
        status: StatusCode,
        headers: header::HeaderMap,
        left: u64,
        reader: BufReader<TcpStream>,
    }

    impl Response {
        pub fn status(&self) -> StatusCode {
            StatusCode(self.status.0)
        }
        pub fn headers(&self) -> &header::HeaderMap {
            &self.headers
        }
    }

    impl Read for Response {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            let count = (&mut self.reader).take(self.left).read(buffer)?;
            // A connection that closes early is a failure, not a short reply.
            if count == 0 && self.left > 0 && !buffer.is_empty() {
                return Err(std::io::ErrorKind::UnexpectedEof.into());
            }
            self.left -= count as u64;
            Ok(count)
        }
    }
}
