use std::error::Error as StdError;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use hickory_resolver::config::{NameServerConfig, ResolverConfig};
use hickory_resolver::net::runtime::TokioRuntimeProvider;
use hickory_resolver::{Resolver, TokioResolver};
use reqwest::dns::{Addrs, Name, Resolve, Resolving};

use crate::models::{DnsPreset, NetworkConfig};

#[derive(Debug, Clone)]
pub struct DnsProbeResult {
    pub hostname: String,
    pub addresses: Vec<String>,
    pub latency_ms: u64,
    pub ok: bool,
    pub error: Option<String>,
}

pub fn is_valid_dns_server_ip(input: &str) -> bool {
    input.trim().parse::<IpAddr>().is_ok()
}

pub fn parse_custom_dns_input(raw: &str) -> (Vec<String>, Vec<String>) {
    let mut valid = Vec::new();
    let mut invalid = Vec::new();
    for token in raw.split(|c: char| c == ',' || c.is_whitespace()) {
        let trimmed = token.trim();
        if trimmed.is_empty() {
            continue;
        }
        if is_valid_dns_server_ip(trimmed) {
            if !valid.iter().any(|v| v == trimmed) {
                valid.push(trimmed.to_string());
            }
        } else {
            invalid.push(trimmed.to_string());
        }
    }
    (valid, invalid)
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

pub fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        return "0 B".to_string();
    }
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    if bytes < 1024 * 1024 {
        return format!("{:.1} KB", bytes as f64 / 1024.0);
    }
    format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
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

#[derive(Debug, Clone, Copy)]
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
    let mut builder = reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .user_agent("arXivLab-Desktop/2.2 (Rust+egui)");

    let use_custom = match target {
        DnsTarget::Arxiv => network.use_custom_dns_for_arxiv,
        DnsTarget::Zotero => network.use_custom_dns_for_zotero,
        DnsTarget::DefaultSystem => false,
    };

    if use_custom {
        let servers = resolve_effective_dns_servers(network);
        if !servers.is_empty() {
            if let Ok(resolver) = build_hickory_resolver(&servers) {
                builder = builder.dns_resolver(Arc::new(CustomDnsResolver {
                    resolver: Arc::new(resolver),
                }));
            }
        }
    }

    builder.build().map_err(|e| e.to_string())
}

pub async fn probe_dns_targets(network: &NetworkConfig) -> (Vec<String>, Vec<DnsProbeResult>) {
    let servers = resolve_effective_dns_servers(network);
    let resolver = match build_hickory_resolver(&servers) {
        Ok(r) => r,
        Err(e) => {
            return (
                servers,
                vec![DnsProbeResult {
                    hostname: "resolver".to_string(),
                    addresses: Vec::new(),
                    latency_ms: 0,
                    ok: false,
                    error: Some(e),
                }],
            );
        }
    };

    let targets = [
        "export.arxiv.org",
        "arxiv.org",
        "inspirehep.net",
        "api.zotero.org",
    ];
    let mut results = Vec::new();
    for host in targets {
        let started = Instant::now();
        match resolver.lookup_ip(host).await {
            Ok(lookup) => {
                let addrs: Vec<String> = lookup.iter().map(|ip| ip.to_string()).collect();
                results.push(DnsProbeResult {
                    hostname: host.to_string(),
                    addresses: addrs,
                    latency_ms: started.elapsed().as_millis() as u64,
                    ok: true,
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
        assert!(!is_valid_dns_server_ip("999.1.1.1"));
    }

    #[test]
    fn parses_custom_dns_list_and_dedups() {
        let (valid, invalid) = parse_custom_dns_input("1.1.1.1, 8.8.8.8 1.1.1.1 badhost");
        assert_eq!(valid, vec!["1.1.1.1", "8.8.8.8"]);
        assert_eq!(invalid, vec!["badhost"]);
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
