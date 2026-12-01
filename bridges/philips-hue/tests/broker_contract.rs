use rumqttc::Packet;
use std::{
    fs,
    path::PathBuf,
    process::{Child, Command, Stdio},
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    time::{sleep, timeout},
};

struct Runtime {
    child: Child,
    config: PathBuf,
}

impl Drop for Runtime {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_file(&self.config);
    }
}

async fn packet(socket: &mut TcpStream) -> Packet {
    let mut bytes = vec![socket.read_u8().await.unwrap()];
    let mut remaining = 0;
    for shift in [0, 7, 14, 21] {
        let digit = socket.read_u8().await.unwrap();
        bytes.push(digit);
        remaining += usize::from(digit & 0x7f) << shift;
        if digit < 0x80 {
            break;
        }
    }
    let header = bytes.len();
    bytes.resize(header + remaining, 0);
    socket.read_exact(&mut bytes[header..]).await.unwrap();
    Packet::read(&mut bytes.as_slice().into(), 1024).unwrap()
}

async fn status(port: u16) -> reqwest::StatusCode {
    let url = format!("http://127.0.0.1:{port}/readyz");
    loop {
        if let Ok(response) = reqwest::get(&url).await {
            return response.status();
        }
        sleep(Duration::from_millis(10)).await;
    }
}

#[tokio::test]
async fn readiness_requires_each_filter_except_when_all_instances_are_disabled() {
    rustls::crypto::ring::default_provider()
        .install_default()
        .unwrap();
    timeout(Duration::from_secs(8), async {
        for enabled in [true, false] {
            let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let mqtt_port = listener.local_addr().unwrap().port();
            let probe = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let http_port = probe.local_addr().unwrap().port();
            drop(probe);
            let path = std::env::temp_dir().join(format!("hue-contract-{}.yml", uuid::Uuid::new_v4()));
            fs::write(&path, format!(
                "mqtt: {{ host: 127.0.0.1, port: {mqtt_port}, clientId: fixture, reconnectDelayMs: 30 }}\n\
                 instances: [{{ id: fixture, topic: fixture, host: '127.0.0.1:9', username: fixture, enabled: {enabled} }}]\n"
            )).unwrap();
            let _runtime = Runtime {
                child: Command::new(env!("CARGO_BIN_EXE_hue-mqtt-bridge"))
                    .env_clear()
                    .current_dir("/")
                    .env("PORT", http_port.to_string())
                    .env("HOST", "127.0.0.1")
                    .env("CONFIG_FILE", &path)
                    .args(["--config", "/does-not-exist.yml"])
                    .stdout(Stdio::null())
                    .spawn()
                    .unwrap(),
                config: path,
            };
            let (mut socket, _) = listener.accept().await.unwrap();
            let Packet::Connect(connect) = packet(&mut socket).await else { panic!("expected CONNECT") };
            assert!(connect.clean_session);
            assert_eq!(status(http_port).await, 503);
            socket.write_all(&[0x20, 2, 0, 0]).await.unwrap();
            if enabled {
                for status_code in [0x80, 0] {
                    let subscribe = loop {
                        if let Packet::Subscribe(subscribe) = packet(&mut socket).await {
                            break subscribe;
                        }
                    };
                    assert_eq!(subscribe.filters.len(), 2);
                    assert_eq!(status(http_port).await, 503);
                    let [high, low] = subscribe.pkid.to_be_bytes();
                    socket
                        .write_all(&[0x90, 4, high, low, 0, status_code])
                        .await
                        .unwrap();
                }
            }
            while status(http_port).await != 200 {
                sleep(Duration::from_millis(10)).await;
            }
        }
    })
    .await
    .unwrap();
}
