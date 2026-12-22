//! `hio::srv` exposes the real-IP layer and its readers together.

#![cfg(feature = "srv-mw")]

use std::net::{Ipv4Addr, SocketAddr};

use hio::{
  Runtime,
  signal::ShutdownFlag,
  srv::{Ctx, RealIp, Router, Server, Service, real_ip_of, set_real_ip},
  tcp,
};
use hio_test_http::{ClientConn, request};

/// Sends one request with `X-Forwarded-For` and returns the response body.
async fn body_of(addr: SocketAddr, forwarded: &str) -> String {
  let mut client = ClientConn::new(tcp::connect(addr).await.expect("connect"));
  client
    .send(&request(
      "GET",
      "/ip",
      "test",
      &[("X-Forwarded-For", forwarded), ("Connection", "close")],
      b"",
    ))
    .await;
  client.recv_response().await.text().to_owned()
}

/// Serves `app` on loopback for one request and returns the body.
async fn serve_one<S: 'static, C>(app: Router<S, C>) -> hio::IoResult<String>
where
  C: Service<S> + 'static,
{
  let listener = tcp::listen((Ipv4Addr::LOCALHOST, 0))?;
  let addr = listener.local_addr()?;
  let flag = ShutdownFlag::new();
  let srv = Server::with_listener(listener).with_shutdown_flag(flag.clone());
  let task = hio::spawn_local(async move { srv.serve(app).await });
  let body = body_of(addr, "203.0.113.9").await;
  flag.set();
  task.await.expect("server task")?;
  Ok(body)
}

/// The handler reads the resolved address through the facade reader.
fn app() -> Router<(), impl Service<()> + 'static> {
  Router::new().get(
    "/ip",
    |ctx: Ctx<()>| async move { real_ip_of(&ctx).to_string() },
  )
}

#[test]
fn only_trusted_layer_uses_forwarded_address() -> hio::IoResult<()> {
  Runtime::new()?.block_on(async {
    let peer = serve_one(app()).await?;
    assert_eq!(peer, Ipv4Addr::LOCALHOST.to_string());
    let forwarded = serve_one(app().layer(RealIp::new().trusted())).await?;
    assert_eq!(forwarded, "203.0.113.9");
    Ok(())
  })
}

#[test]
fn set_real_ip_writes_what_the_reader_returns() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::new().get("/ip", |mut ctx: Ctx<()>| async move {
      set_real_ip(&mut ctx, "198.51.100.7".parse().expect("literal IP"));
      real_ip_of(&ctx).to_string()
    });
    let body = serve_one(app).await?;
    assert_eq!(body, "198.51.100.7");
    Ok(())
  })
}

#[test]
fn ctx_without_state_preserves_metadata_and_ip() -> hio::IoResult<()> {
  let rt = Runtime::new()?;
  rt.block_on(async {
    let app = Router::with_state(42u32).get("/ip", |ctx: Ctx<u32>| async move {
      let stripped: Ctx<()> = ctx.without_state();
      format!("{}:{}", ctx.state(), real_ip_of(&stripped))
    });
    let body = serve_one(app).await?;
    assert_eq!(body, "42:127.0.0.1");
    Ok(())
  })
}
