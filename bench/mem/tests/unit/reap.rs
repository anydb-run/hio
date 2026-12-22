use super::*;

/// Marker that turns `hold_child` into a process that never returns.
const HOLD_ENV: &str = "HIO_BENCH_MEM_HOLD_CHILD";

/// Holds forever when a guard test spawns it, giving the guard a live child to kill.
#[test]
fn hold_child() {
  if env::var_os(HOLD_ENV).is_none() {
    return;
  }
  loop {
    sleep(Duration::from_secs(3600));
  }
}

fn spawn_hold() -> Child {
  spawn_child(
    &env::current_exe().expect("current_exe"),
    &["--exact", "tests::hold_child"],
    &[(HOLD_ENV, "1")],
    Stdio::null(),
    Stdio::null(),
  )
}

#[test]
fn reap_kills_both_live_children() {
  let mut pair = Pair {
    srv: spawn_hold(),
    cli: Some(spawn_hold()),
  };
  pair.reap();
  let srv = pair.srv.try_wait().expect("server try_wait");
  let cli = pair.cli().try_wait().expect("client try_wait");
  assert!(
    srv.is_some_and(|status| !status.success()),
    "server survived reap"
  );
  assert!(
    cli.is_some_and(|status| !status.success()),
    "client survived reap"
  );
}

#[test]
fn reap_keeps_an_exited_child() {
  let mut child = spawn_child(
    &env::current_exe().expect("current_exe"),
    &["--list"],
    &[],
    Stdio::null(),
    Stdio::null(),
  );
  let status = child.wait().expect("list wait");
  reap_child(&mut child);
  assert_eq!(child.try_wait().expect("list try_wait"), Some(status));
}
