//! Minimal CIDR parsing for the address warnings (W-2〜W-5). No external crates.

use std::fmt;
use std::net::IpAddr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cidr {
    pub addr: IpAddr,
    pub prefix: u8,
}

impl Cidr {
    /// Parses `addr/prefix`. `v6` selects the address family the field expects
    /// (`ipv4` or `ipv6`); an address of the other family is rejected.
    pub fn parse(s: &str, v6: bool) -> Option<Cidr> {
        let (addr, prefix) = s.split_once('/')?;
        let addr: IpAddr = addr.parse().ok()?;
        if addr.is_ipv6() != v6 {
            return None;
        }
        // Digits only (u8::from_str would accept "+24"), no leading zeros.
        if prefix.is_empty()
            || !prefix.bytes().all(|b| b.is_ascii_digit())
            || (prefix.len() > 1 && prefix.starts_with('0'))
        {
            return None;
        }
        let prefix: u8 = prefix.parse().ok()?;
        (prefix <= width(addr)).then_some(Cidr { addr, prefix })
    }

    /// The network this address belongs to (host bits cleared).
    pub fn network(self) -> Cidr {
        let w = width(self.addr);
        let bits = to_bits(self.addr) & mask(w, self.prefix);
        Cidr {
            addr: from_bits(self.addr, bits),
            prefix: self.prefix,
        }
    }

    /// Whether `ip` lies inside this network (same family only).
    pub fn contains(self, ip: IpAddr) -> bool {
        if ip.is_ipv6() != self.addr.is_ipv6() {
            return false;
        }
        let m = mask(width(ip), self.prefix);
        to_bits(ip) & m == to_bits(self.addr) & m
    }

    /// fe80::/10
    pub fn is_ipv6_link_local(self) -> bool {
        matches!(self.addr, IpAddr::V6(a) if a.is_unicast_link_local())
    }

    /// Parses an IPv6 link-local address written with a zone ID, as `ip addr` prints it
    /// (`fe80::1%eth0/64`). Such a value is not CIDR, but calling it link-local (W-3) is
    /// more helpful than calling it malformed (W-2).
    pub fn parse_scoped_link_local(s: &str) -> Option<Cidr> {
        let (addr, rest) = s.split_once('%')?;
        let (zone, prefix) = rest.split_once('/')?;
        if zone.is_empty() {
            return None;
        }
        Cidr::parse(&format!("{addr}/{prefix}"), true).filter(|c| c.is_ipv6_link_local())
    }
}

impl fmt::Display for Cidr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.addr, self.prefix)
    }
}

fn width(ip: IpAddr) -> u8 {
    if ip.is_ipv6() {
        128
    } else {
        32
    }
}

fn to_bits(ip: IpAddr) -> u128 {
    match ip {
        IpAddr::V4(a) => u32::from(a).into(),
        IpAddr::V6(a) => u128::from(a),
    }
}

fn from_bits(like: IpAddr, bits: u128) -> IpAddr {
    match like {
        IpAddr::V4(_) => IpAddr::V4((bits as u32).into()),
        IpAddr::V6(_) => IpAddr::V6(bits.into()),
    }
}

/// Mask with the top `prefix` bits of a `width`-bit address set.
fn mask(width: u8, prefix: u8) -> u128 {
    let all = if width == 128 {
        u128::MAX
    } else {
        (1u128 << width) - 1
    };
    if prefix == 0 {
        0
    } else {
        all & !((1u128 << (width - prefix)) - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_and_rejects_invalid() {
        assert!(Cidr::parse("10.0.0.1/24", false).is_some());
        assert!(Cidr::parse("0.0.0.0/0", false).is_some());
        assert!(Cidr::parse("2001:db8::1/64", true).is_some());
        for bad in [
            "10.0.0.1",
            "10.0.0.256/24",
            "10.0.0.1/33",
            "10.0.0.1/",
            "10.0.0.1/+24",
            "10.0.0.1/024",
            "010.0.0.1/24",
            "2001:db8::1/64",
            "host/24",
        ] {
            assert!(Cidr::parse(bad, false).is_none(), "{bad}");
        }
        assert!(Cidr::parse("10.0.0.1/24", true).is_none());
        assert!(Cidr::parse("2001:db8::1/129", true).is_none());
    }

    #[test]
    fn network_and_contains() {
        let c = Cidr::parse("10.0.10.1/24", false).unwrap();
        assert_eq!(c.network().to_string(), "10.0.10.0/24");
        assert!(c.network().contains("10.0.10.200".parse().unwrap()));
        assert!(!c.network().contains("10.0.20.1".parse().unwrap()));
        let v6 = Cidr::parse("2001:db8:1::5/48", true).unwrap();
        assert_eq!(v6.network().to_string(), "2001:db8:1::/48");
        let all = Cidr::parse("0.0.0.0/0", false).unwrap();
        assert!(all.contains("192.0.2.1".parse().unwrap()));
        assert_eq!(
            Cidr::parse("10.0.0.7/32", false).unwrap().network().prefix,
            32
        );
    }

    #[test]
    fn link_local() {
        assert!(Cidr::parse("fe80::1/64", true)
            .unwrap()
            .is_ipv6_link_local());
        assert!(Cidr::parse("febf::1/64", true)
            .unwrap()
            .is_ipv6_link_local());
        assert!(!Cidr::parse("fec0::1/64", true)
            .unwrap()
            .is_ipv6_link_local());
    }

    #[test]
    fn scoped_link_local() {
        assert!(Cidr::parse("fe80::1%eth0/64", true).is_none());
        assert!(Cidr::parse_scoped_link_local("fe80::1%eth0/64").is_some());
        assert!(Cidr::parse_scoped_link_local("fe80::1/64").is_none());
        assert!(Cidr::parse_scoped_link_local("fe80::1%/64").is_none());
        assert!(Cidr::parse_scoped_link_local("2001:db8::1%eth0/64").is_none());
    }
}
