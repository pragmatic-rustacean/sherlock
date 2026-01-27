#![allow(unused)]
use std::{collections::HashSet, time::Duration};

use crate::models::{CrtShEntry, Subdomain};
use reqwest::{Error, blocking::Client};
use trust_dns_resolver::{
    self, Resolver,
    config::{ResolverConfig, ResolverOpts},
};

pub fn enumerate(http_client: &Client, target: &str) -> Result<Vec<Subdomain>, Error> {
    let entries = http_client
        .get(format!("https://crt.sh/?q=%25.{}&output=json", target))
        .send()?
        .text()?;

    let entries: Vec<CrtShEntry> = serde_json::from_str(&entries.as_str()).expect("Failed to deserialize the data to json...");

    // Clean and dedup results.
    let mut subdomains = entries
        .into_iter()
        .map(|entry| {
            entry
                .name_value
                .split("\n")
                .map(|subd| subd.trim().to_string())
                .collect::<Vec<String>>()
        })
        .flatten()
        .filter(|subdomain| subdomain != target)
        .filter(|subdomain| !subdomain.contains("*"))
        .collect::<HashSet<String>>();

    subdomains.insert(target.to_string());

    let subdomain = subdomains
        .into_iter()
        .map(|domain| Subdomain {
            domain,
            open_ports: Vec::new(),
        })
        .filter(resolves)
        .collect::<Vec<Subdomain>>();

    Ok(subdomain)
}

pub fn resolves(domain: &Subdomain) -> bool {
    let mut opts = ResolverOpts::default();
    opts.timeout = Duration::from_secs(5);
    let dns_resolver = Resolver::new(ResolverConfig::default(), opts)
        .expect("Subdomain resolver: building DNS Client");
    dns_resolver.lookup_ip(domain.domain.as_str()).is_ok()
}
