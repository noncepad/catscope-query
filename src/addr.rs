use std::net::SocketAddr;
use std::path::PathBuf;
use tonic::transport::{Channel, Endpoint};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParsedAddress {
    /// tcp://ip:port
    Tcp(SocketAddr),
    /// tcp://:port — no host specified, binds all interfaces
    TcpAnyHost(u16),
    /// unix:///path/to/socket
    Unix(PathBuf),
}

#[derive(Debug)]
pub struct ParseError(String);

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for ParseError {}

fn err(msg: impl Into<String>) -> ParseError {
    ParseError(msg.into())
}

/// Parse a `tcp://ip:port`, `tcp://:port`, or `unix:///path` address string.
pub fn parse_address(s: &str) -> Result<ParsedAddress, ParseError> {
    if s.is_empty() {
        return Err(err("blank address"));
    }
    if let Some(rest) = s.strip_prefix("tcp://") {
        parse_tcp(rest)
    } else if let Some(rest) = s.strip_prefix("unix://") {
        parse_unix(rest)
    } else {
        Err(err(
            "address must be unix:///file/path or tcp://ip:port or tcp://:port",
        ))
    }
}

fn parse_tcp(rest: &str) -> Result<ParsedAddress, ParseError> {
    // ":port" with no host
    if let Some(port_str) = rest.strip_prefix(':') {
        let port: u16 = port_str
            .parse()
            .map_err(|_| err(format!("invalid port: {port_str:?}")))?;
        if port == 0 {
            return Err(err("port must be non-zero"));
        }
        return Ok(ParsedAddress::TcpAnyHost(port));
    }

    // SocketAddr::parse handles both "ip:port" and "[ipv6]:port"
    let addr: SocketAddr = rest
        .parse()
        .map_err(|_| err(format!("invalid tcp address {rest:?}: expected ip:port or [ipv6]:port")))?;

    Ok(ParsedAddress::Tcp(addr))
}

fn parse_unix(rest: &str) -> Result<ParsedAddress, ParseError> {
    // unix:///abs/path → rest = "/abs/path"
    // unix://rel/path → rest = "rel/path"  (unusual but supported)
    if rest.is_empty() {
        return Err(err("unix socket path is empty"));
    }
    Ok(ParsedAddress::Unix(PathBuf::from(rest)))
}

// ── tonic Channel ─────────────────────────────────────────────────────────────

impl ParsedAddress {
    /// Build a tonic [`Channel`] connected to this address.
    pub async fn connect(&self) -> Result<Channel, Box<dyn std::error::Error + Send + Sync>> {
        match self {
            ParsedAddress::Tcp(addr) => {
                let url = format!("http://{addr}");
                let channel = Endpoint::from_shared(url)?.connect().await?;
                Ok(channel)
            }
            ParsedAddress::TcpAnyHost(port) => {
                let url = format!("http://0.0.0.0:{port}");
                let channel = Endpoint::from_shared(url)?.connect().await?;
                Ok(channel)
            }
            ParsedAddress::Unix(path) => {
                let path = path.clone();
                // tonic needs a dummy URI; the actual connection goes through the connector.
                let channel = Endpoint::try_from("http://localhost")?
                    .connect_with_connector(tower::service_fn(move |_: http::Uri| {
                        let path = path.clone();
                        async move {
                            let stream = tokio::net::UnixStream::connect(&path).await?;
                            Ok::<_, std::io::Error>(hyper_util::rt::TokioIo::new(stream))
                        }
                    }))
                    .await?;
                Ok(channel)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tcp_ipv4() {
        let addr = parse_address("tcp://192.168.1.1:50051").unwrap();
        let expected: SocketAddr = "192.168.1.1:50051".parse().unwrap();
        assert_eq!(addr, ParsedAddress::Tcp(expected));
    }

    #[test]
    fn tcp_ipv6() {
        let addr = parse_address("tcp://[::1]:9000").unwrap();
        let expected: SocketAddr = "[::1]:9000".parse().unwrap();
        assert_eq!(addr, ParsedAddress::Tcp(expected));
    }

    #[test]
    fn tcp_any_host() {
        let addr = parse_address("tcp://:8080").unwrap();
        assert_eq!(addr, ParsedAddress::TcpAnyHost(8080));
    }

    #[test]
    fn unix_abs() {
        let addr = parse_address("unix:///var/run/catscope.sock").unwrap();
        assert_eq!(
            addr,
            ParsedAddress::Unix(PathBuf::from("/var/run/catscope.sock"))
        );
    }

    #[test]
    fn blank_is_error() {
        assert!(parse_address("").is_err());
    }

    #[test]
    fn unknown_scheme_is_error() {
        assert!(parse_address("http://localhost:9000").is_err());
    }

    #[test]
    fn missing_port_is_error() {
        assert!(parse_address("tcp://192.168.1.1").is_err());
    }
}
