#![allow(unused)]

use std::{
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    time::Duration,
};

use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::{
    common_ports::MOST_COMMON_PORTS_100,
    models::{Port, Subdomain},
};

pub fn scan_ports(mut subdomain: Subdomain) -> Subdomain {
    subdomain.open_ports = MOST_COMMON_PORTS_100
        .into_par_iter()
        .map(|port| scan_port(&subdomain.domain, *port))
        .filter(|port| port.is_open) // filter closed ports
        .collect();

    subdomain
}

pub fn scan_port(hostname: &str, port: u16) -> Port {
    let timeout = Duration::from_secs(3);
    let socket_addresses = format!("{}:{}", hostname, port)
        .to_socket_addrs()
        .expect("Creating socket address")
        .collect::<Vec<SocketAddr>>();

    if socket_addresses.len() == 0 {
        return Port {
            port,
            is_open: false,
        };
    }

    let is_open = if let Ok(_stream) = TcpStream::connect_timeout(&socket_addresses[0], timeout) {
        true
    } else {
        false
    };
    Port { port, is_open }
}
