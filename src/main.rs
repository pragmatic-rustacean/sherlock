use std::{env, time::Duration};

use error::Sherror;
use rayon::{
    self,
    iter::{IntoParallelIterator, ParallelIterator},
};
use reqwest::{blocking::Client, redirect};

use crate::models::Subdomain;

mod common_ports;
mod error;
mod models;
mod ports;
mod subdomain;

fn main() -> Result<(), Sherror> {
    let args = env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("google.com"));
      println!("args: {:?}", args);

    let http_timeout = Duration::from_secs(5);
    let http_client = Client::builder()
        .redirect(redirect::Policy::limited(4))
        .timeout(http_timeout)
        .build()?;

    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(256)
        .build()
        .unwrap();

    pool.install(|| {
        let scan_result = subdomain::enumerate(&http_client, &args.as_str())
            .unwrap()
            .into_par_iter()
            .map(ports::scan_ports)
            .collect::<Vec<Subdomain>>();

        for subdomain in scan_result {
            println!("subdomain: {}", &subdomain.domain);
            for ports in subdomain.open_ports {
                println!("open ports: {}", ports.port);
            }
            println!("")
        }
    });
    Ok(())
}
