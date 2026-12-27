//! What a peer reads when the other side closes the WebTransport session.

#![cfg(all(feature = "self-signed", feature = "dangerous-configuration"))]

use std::time::Duration;
use wtransport::error::ConnectionError;
use wtransport::{ClientConfig, Connection, Endpoint, Identity, ServerConfig};

/// Two ends of one session on loopback, and the endpoints that carry it.
async fn session() -> (Connection, Connection, impl Sized) {
    let server = Endpoint::server(
        ServerConfig::builder()
            .with_bind_address("127.0.0.1:0".parse().unwrap())
            .with_identity(Identity::self_signed(["localhost"]).unwrap())
            .build(),
    )
    .unwrap();
    let url = format!("https://127.0.0.1:{}", server.local_addr().unwrap().port());
    let client = Endpoint::client(
        ClientConfig::builder()
            .with_bind_default()
            .with_no_cert_validation()
            .build(),
    )
    .unwrap();

    let (accepted, connected) = tokio::join!(
        async { server.accept().await.await.unwrap().accept().await.unwrap() },
        async { client.connect(url).await.unwrap() },
    );
    (accepted, connected, (server, client))
}

async fn within_a_second<T>(future: impl std::future::Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(1), future)
        .await
        .expect("an answer within a second")
}

fn assert_closed_with(error: ConnectionError, code: u32, reason: &str) {
    match error {
        ConnectionError::ApplicationClosed(close) => {
            assert_eq!(close.code().into_inner(), u64::from(code));
            assert_eq!(close.reason(), reason.as_bytes());
        }
        other => panic!("closed by the peer, not {other:?}"),
    }
}

#[tokio::test]
async fn the_client_reads_the_code_and_reason_the_server_closes_with() {
    let (server, client, _endpoints) = session().await;

    server.close_session(7, "restarting");
    server.close_session(8, "a second close");

    let error = within_a_second(client.receive_datagram()).await;
    assert_closed_with(error.unwrap_err(), 7, "restarting");
    // The client ends the connection in answer.
    within_a_second(server.closed()).await;
}

#[tokio::test]
async fn the_server_reads_the_code_and_reason_the_client_closes_with() {
    let (server, client, _endpoints) = session().await;

    client.close_session(3, "done");

    let error = within_a_second(server.accept_bi()).await;
    assert_closed_with(error.err().unwrap(), 3, "done");
    within_a_second(client.closed()).await;
}
