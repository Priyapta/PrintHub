use std::net::{Ipv4Addr, Ipv6Addr};

use crate::Error;

/// URI IPP/IPPS tervalidasi; nilai asli dipertahankan tanpa downgrade skema.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Endpoint(String);

impl Endpoint {
    pub fn parse(uri: &str) -> Result<Self, Error> {
        if uri.len() > 1023 || !uri.is_ascii() {
            return Err(Error::InvalidEndpoint);
        }
        let (scheme, rest) = uri.split_once("://").ok_or(Error::InvalidEndpoint)?;
        if !scheme.eq_ignore_ascii_case("ipp") && !scheme.eq_ignore_ascii_case("ipps") {
            return Err(Error::InvalidEndpoint);
        }
        let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
        let port = if let Some(ipv6) = authority.strip_prefix('[') {
            let (host, suffix) = ipv6.split_once(']').ok_or(Error::InvalidEndpoint)?;
            host.parse::<Ipv6Addr>()
                .map_err(|_| Error::InvalidEndpoint)?;
            if suffix.is_empty() {
                None
            } else {
                Some(suffix.strip_prefix(':').ok_or(Error::InvalidEndpoint)?)
            }
        } else {
            let (host, port) = match authority.split_once(':') {
                Some((host, port)) => (host, Some(port)),
                None => (authority, None),
            };
            let name = host.strip_suffix('.').unwrap_or(host);
            if name.is_empty()
                || name.len() > 253
                || name.split('.').any(|label| {
                    label.is_empty()
                        || label.len() > 63
                        || label.starts_with('-')
                        || label.ends_with('-')
                        || !label
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
                })
                || (name.bytes().all(|b| b.is_ascii_digit() || b == b'.')
                    && name.parse::<Ipv4Addr>().is_err())
            {
                return Err(Error::InvalidEndpoint);
            }
            port
        };
        if let Some(port) = port
            && (port.is_empty()
                || !port.bytes().all(|b| b.is_ascii_digit())
                || port.parse::<u16>().ok().filter(|p| *p != 0).is_none())
        {
            return Err(Error::InvalidEndpoint);
        }

        // shortcut: subset URI tanpa query, userinfo, atau IPv6 zone ID; perluas saat adapter membutuhkannya.
        let mut bytes = path.bytes();
        while let Some(byte) = bytes.next() {
            if byte == b'%' {
                if !bytes.next().is_some_and(|b| b.is_ascii_hexdigit())
                    || !bytes.next().is_some_and(|b| b.is_ascii_hexdigit())
                {
                    return Err(Error::InvalidEndpoint);
                }
            } else if !byte.is_ascii_alphanumeric() && !b"-._~!$&'()*+,;=:@/".contains(&byte) {
                return Err(Error::InvalidEndpoint);
            }
        }
        Ok(Self(uri.to_owned()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn is_secure(&self) -> bool {
        self.0[..4].eq_ignore_ascii_case("ipps")
    }
}
