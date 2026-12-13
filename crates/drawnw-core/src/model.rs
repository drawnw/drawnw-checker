//! Typed view of a schema-valid drawnw document.
//!
//! Only the fields needed by the semantic rules are modelled; everything else is
//! already guaranteed by the schema.

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Doc {
    #[serde(default)]
    pub sites: Vec<Site>,
    #[serde(default)]
    pub devices: Vec<Device>,
    #[serde(default)]
    pub clouds: Vec<Cloud>,
    #[serde(default)]
    pub circuits: Vec<Circuit>,
    #[serde(default)]
    pub links: Vec<Link>,
    #[serde(default)]
    pub segments: Vec<Segment>,
}

#[derive(Debug, Deserialize)]
pub struct Site {
    pub id: String,
}

#[derive(Debug, Deserialize)]
pub struct Device {
    pub id: String,
    pub site: String,
    #[serde(default)]
    pub interfaces: Vec<Interface>,
}

#[derive(Debug, Deserialize)]
pub struct Interface {
    pub name: String,
    pub ipv4: Option<String>,
    pub ipv6: Option<String>,
    #[serde(default)]
    pub segments: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Cloud {
    pub id: String,
}

#[derive(Debug, Deserialize)]
pub struct Circuit {
    pub id: String,
    pub status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Segment {
    pub id: String,
    pub sites: Vec<String>,
    pub ipv4: Option<String>,
    pub ipv6: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LinkType {
    Cable,
    Wireless,
    Carrier,
}

impl LinkType {
    pub fn as_str(self) -> &'static str {
        match self {
            LinkType::Cable => "cable",
            LinkType::Wireless => "wireless",
            LinkType::Carrier => "carrier",
        }
    }
}

/// `null` and omission mean the same thing (reference.md), so both map to `None`.
#[derive(Debug, Deserialize)]
pub struct Link {
    #[serde(rename = "type")]
    pub link_type: LinkType,
    pub endpoints: Vec<Endpoint>,
    pub circuit: Option<String>,
    pub label: Option<String>,
    pub speed: Option<String>,
    pub media: Option<String>,
}

#[derive(Debug, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Endpoint {
    Device { device: String, interface: String },
    Cloud { cloud: String },
    Unknown { unknown: bool },
}
