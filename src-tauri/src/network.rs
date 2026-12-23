use std::error::Error as StdError;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use hickory_resolver::config::{NameServerConfig, ResolverConfig};
use hickory_resolver::net::runtime::TokioRuntimeProvider;
use hickory_resolver::{Resolver, TokioResolver};
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use serde::{Deserialize, Serialize};

use crate::models::{DnsPreset, NetworkConfig};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DnsProbeResult {
    pub hostname: String,
    pub addresses: Vec<String>,
    pub latency_ms: u64,
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

pub fn is_valid_dns_server_ip(input: &str) -> bool {
    input.trim().parse::<IpAddr>().is_ok()
}

pub fn resolve_effective_dns_servers(config: &NetworkConfig) -> Vec<String> {
    match config.dns_preset {
        DnsPreset::System => Vec::new(),
        DnsPreset::Custom => config
            .custom_dns_servers
            .iter()
            .filter(|s| is_valid_dns_server_ip(s))
            .cloned()
            .collect(),
        preset => preset.servers().iter().map(|s| (*s).to_string()).collect(),
    }
}

#[derive(Clone)]
struct CustomDnsResolver {
    resolver: Arc<TokioResolver>,
}

impl Resolve for CustomDnsResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let resolver = self.resolver.clone();
        let host = name.as_str().to_string();
        Box::pin(async move {
            let lookup = resolver
                .lookup_ip(host.as_str())
                .await
                .map_err(|e| Box::new(e) as Box<dyn StdError + Send + Sync>)?;
            let addrs: Vec<SocketAddr> = lookup.iter().map(|ip| SocketAddr::new(ip, 0)).collect();
            if addrs.is_empty() {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::NotFound,
                    format!("No DNS records returned for {host}"),
                )
                .into());
            }
            Ok(Box::new(addrs.into_iter()) as Addrs)
        })
    }
}

fn build_hickory_resolver(servers: &[String]) -> Result<TokioResolver, String> {
    if servers.is_empty() {
        return Resolver::builder_tokio()
            .map_err(|e| e.to_string())?
            .build()
            .map_err(|e| e.to_string());
    }
    let mut ns_configs = Vec::new();
    for srv in servers {
        if let Ok(ip) = srv.trim().parse::<IpAddr>() {
            ns_configs.push(NameServerConfig::udp_and_tcp(ip));
        }
    }
    if ns_configs.is_empty() {
        return Resolver::builder_tokio()
            .map_err(|e| e.to_string())?
            .build()
            .map_err(|e| e.to_string());
    }
    let cfg = ResolverConfig::from_name_servers(ns_configs);
    Resolver::builder_with_config(cfg, TokioRuntimeProvider::default())
        .build()
        .map_err(|e| e.to_string())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DnsTarget {
    Arxiv,
    Zotero,
    DefaultSystem,
}

pub fn build_http_client(
    network: &NetworkConfig,
    target: DnsTarget,
    timeout_secs: u64,
) -> Result<reqwest::Client, String> {
    let servers = match target {
        DnsTarget::Arxiv if network.use_custom_dns_for_arxiv => {
            resolve_effective_dns_servers(network)
        }
        DnsTarget::Zotero if network.use_custom_dns_for_zotero => {
            resolve_effective_dns_servers(network)
        }
        _ => Vec::new(),
    };

    let mut builder = reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .user_agent("arXivLab-Workstation/2.3 (https://arxiv.org)");

    if !servers.is_empty() {
        if let Ok(resolver) = build_hickory_resolver(&servers) {
            builder = builder.dns_resolver(Arc::new(CustomDnsResolver {
                resolver: Arc::new(resolver),
            }));
        }
    }

    builder
        .build()
        .map_err(|e| format!("Failed to construct HTTP client: {e}"))
}

pub async fn probe_dns_targets(network: &NetworkConfig) -> (Vec<String>, Vec<DnsProbeResult>) {
    let servers = resolve_effective_dns_servers(network);
    let resolver = build_hickory_resolver(&servers);
    let hosts = ["export.arxiv.org", "arxiv.org", "inspirehep.net", "api.zotero.org"];
    let mut results = Vec::with_capacity(hosts.len());

    let Ok(res) = resolver else {
        for host in hosts {
            results.push(DnsProbeResult {
                hostname: host.to_string(),
                addresses: Vec::new(),
                latency_ms: 0,
                ok: false,
                error: Some("Failed to initialize DNS resolver".to_string()),
            });
        }
        return (servers, results);
    };

    for host in hosts {
        let started = Instant::now();
        match res.lookup_ip(host).await {
            Ok(lookup) => {
                let addresses: Vec<String> = lookup.iter().map(|ip| ip.to_string()).collect();
                results.push(DnsProbeResult {
                    hostname: host.to_string(),
                    ok: !addresses.is_empty(),
                    addresses,
                    latency_ms: started.elapsed().as_millis() as u64,
                    error: None,
                });
            }
            Err(err) => {
                results.push(DnsProbeResult {
                    hostname: host.to_string(),
                    addresses: Vec::new(),
                    latency_ms: started.elapsed().as_millis() as u64,
                    ok: false,
                    error: Some(err.to_string()),
                });
            }
        }
    }
    (servers, results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ipv4_and_ipv6_dns() {
        assert!(is_valid_dns_server_ip("1.1.1.1"));
        assert!(is_valid_dns_server_ip("2606:4700:4700::1111"));
        assert!(!is_valid_dns_server_ip("not-an-ip"));
    }

    #[test]
    fn resolves_preset_servers() {
        let cfg = NetworkConfig {
            dns_preset: DnsPreset::Quad9,
            ..Default::default()
        };
        assert_eq!(
            resolve_effective_dns_servers(&cfg),
            vec!["9.9.9.9", "149.112.112.112"]
        );
    }
}
