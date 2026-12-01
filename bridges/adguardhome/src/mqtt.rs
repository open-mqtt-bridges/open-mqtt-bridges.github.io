use crate::config::Config;
use anyhow::{Context, Result, ensure};
use rumqttc::{Broker, LastWill, MqttOptions, QoS, TlsConfiguration, Transport};
use rustls::{ClientConfig, RootCertStore};
use std::{fs::File, io::BufReader, net::Ipv6Addr, sync::Arc};

pub fn options(config: &Config) -> Result<MqttOptions> {
    let host = config.broker.trim_start_matches('[').trim_end_matches(']');
    let mut options = match config.protocol.as_str() {
        "ws" | "wss" => {
            let authority = if host.parse::<Ipv6Addr>().is_ok() {
                format!("[{host}]")
            } else {
                host.to_owned()
            };
            let url = format!(
                "{}://{authority}:{}/?EIO=3&transport=websocket",
                config.protocol, config.port
            );
            if config.protocol == "wss" {
                MqttOptions::websocket_with_tls_config(&config.client_id, url, tls(config)?)
            } else {
                Broker::websocket(url).map(|broker| MqttOptions::new(&config.client_id, broker))
            }
            .map_err(|_| anyhow::anyhow!("invalid MQTT WebSocket address"))?
        }
        "mqtt" | "tcp" | "mqtts" | "ssl" | "tls" => {
            let mut options = MqttOptions::new(&config.client_id, (host, config.port));
            if matches!(config.protocol.as_str(), "mqtts" | "ssl" | "tls") {
                options.set_transport(Transport::tls_with_config(tls(config)?));
            }
            options
        }
        _ => anyhow::bail!("unsupported MQTT_PROTOCOL"),
    };
    options
        .set_credentials(config.username.clone(), config.password.clone())
        .set_clean_session(false)
        .set_max_packet_size(16 * 1024 * 1024, 16 * 1024 * 1024)
        .set_request_channel_capacity(128)
        .set_last_will(LastWill::new(
            format!("{}/online", config.base),
            "false",
            QoS::AtMostOnce,
            false,
        ));
    Ok(options)
}

fn tls(config: &Config) -> Result<TlsConfiguration> {
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    if let Some(path) = &config.extra_ca {
        let file = File::open(path).context("could not open NODE_EXTRA_CA_CERTS")?;
        let certificates = rustls_pemfile::certs(&mut BufReader::new(file))
            .collect::<Result<Vec<_>, _>>()
            .context("invalid NODE_EXTRA_CA_CERTS PEM")?;
        ensure!(
            !certificates.is_empty(),
            "NODE_EXTRA_CA_CERTS contains no certificates"
        );
        for certificate in certificates {
            roots
                .add(certificate)
                .context("invalid extra CA certificate")?;
        }
    }
    Ok(TlsConfiguration::Rustls(Arc::new(
        ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth(),
    )))
}
