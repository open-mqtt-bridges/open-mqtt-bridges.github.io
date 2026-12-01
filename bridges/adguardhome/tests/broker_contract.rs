use rumqttc::{ConnectAuth, Packet};
use std::{
    process::{Child, Command, Stdio},
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    time::{sleep, timeout},
};

struct Bridge(Child);

impl Drop for Bridge {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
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

async fn readiness(port: u16) -> u8 {
    TcpStream::connect(("127.0.0.1", port))
        .await
        .unwrap()
        .read_u8()
        .await
        .unwrap()
}

#[tokio::test]
async fn empty_password_and_readiness_after_broker_session_loss() {
    timeout(Duration::from_secs(8), async {
        let broker = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = broker.local_addr().unwrap().port();
        let probe = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let probe_port = probe.local_addr().unwrap().port();
        drop(probe);
        let _bridge = Bridge(
            Command::new(env!("CARGO_BIN_EXE_adguard-mqtt-bridge"))
                .current_dir("/")
                .env_clear()
                .env("MQTT_HOST", "127.0.0.1")
                .env("MQTT_PORT", port.to_string())
                .env("MQTT_USERNAME", "fixture")
                .env("MQTT_PASSWORD", "")
                .env("ADGUARD_HOST", "http://127.0.0.1:9")
                .env("ADGUARD_USERNAME", "fixture")
                .env("ADGUARD_PASSWORD", "fixture")
                .env("ADGUARD_POLL_INTERVAL", "0")
                .env("BRIDGE_READY_PORT", probe_port.to_string())
                .stdout(Stdio::null())
                .spawn()
                .unwrap(),
        );
        for session in 0..2 {
            let (mut socket, _) = broker.accept().await.unwrap();
            let Packet::Connect(connect) = packet(&mut socket).await else {
                panic!("expected CONNECT");
            };
            assert!(!connect.clean_session);
            assert!(
                matches!(connect.auth, ConnectAuth::UsernamePassword { username, password }
                if username == "fixture" && password.is_empty())
            );
            let will = connect.last_will.unwrap();
            assert_eq!(will.topic, "adguard/online");
            assert_eq!(will.message.as_ref(), b"false");
            assert!(!will.retain);

            socket.write_all(&[0x20, 2, 0, 0]).await.unwrap();
            let Packet::Subscribe(subscribe) = packet(&mut socket).await else {
                panic!("expected SUBSCRIBE for session {session}");
            };
            assert_eq!(subscribe.filters[0].path, "adguard/cmd");
            assert_eq!(readiness(probe_port).await, b'0');
            let [high, low] = subscribe.pkid.to_be_bytes();
            socket.write_all(&[0x90, 3, high, low, 0]).await.unwrap();
            while readiness(probe_port).await != b'1' {
                sleep(Duration::from_millis(10)).await;
            }
        }
    })
    .await
    .unwrap();
}
