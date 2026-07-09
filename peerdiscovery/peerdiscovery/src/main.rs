use std::time::Duration;

use hickory_resolver::Resolver;
use tokio::time;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let fqdn = "mesh.default.svc.cluster.local";
    let resolver = Resolver::builder_tokio().unwrap().build().unwrap();
    loop {
        match resolver.srv_lookup(fqdn).await {
            Ok(lookup) => {
                for srv in lookup.answers() {
                    println!(
                        "record found: name = {}, ttl = {}, data = {}",
                        srv.name, srv.ttl, srv.data
                    );
                }
            }
            Err(e) => {
                println!("DNS lookup failed: {}", e);
            }
        }
        time::sleep(Duration::from_secs(10)).await;
    }
}
