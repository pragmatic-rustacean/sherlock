#![allow(unused)]

use serde::Deserialize;

#[derive(Debug, Clone)]
pub struct Subdomain {
    pub domain: String,
    pub open_ports: Vec<Port>,
}

#[derive(Debug, Clone)]
pub struct Port {
    pub port: u16,
    pub is_open: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CrtShEntry {
    // crt.sh returns the subdomain(s) under `name_value`; some entries may
    #[serde(alias = "name_value", alias = "name")]
    pub name_value: String,
}
