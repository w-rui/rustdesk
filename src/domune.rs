pub const ENDPOINT: &str = "127.0.0.1:21118";

pub fn host_enabled(explicit: bool, outgoing_only: bool, stopped: bool) -> bool {
    explicit && !outgoing_only && !stopped
}

pub fn explicit_host() -> bool {
    std::env::args().skip(1).eq(["--domune-direct"])
}

// The parent owns this pipe for the entire lifetime of the managed host.
pub fn watch_parent() {
    std::thread::spawn(|| {
        use std::io::Read;
        let _ = std::io::stdin().read(&mut [0]);
        std::process::exit(0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn managed_host_requires_explicit_launch_and_permission() {
        assert!(!host_enabled(false, false, false));
        assert!(!host_enabled(true, true, false));
        assert!(!host_enabled(true, false, true));
        assert!(host_enabled(true, false, false));
        assert_eq!(ENDPOINT, "127.0.0.1:21118");
    }
}

#[cfg(test)]
mod credentials {
    use super::*;
    #[test]
    fn secret_is_single_use_and_cannot_be_redirected() {
        let target = "127.0.0.1:34567";
        assert!(!install("192.168.1.1:443", vec![1]));
        assert!(!install("127.0.0.1:0", vec![1]));
        assert!(install(target, b"isolated".to_vec()));
        assert!(!install(target, b"overwrite".to_vec()));
        assert!(take("127.0.0.1:34568").is_none());
        assert_eq!(take(target).unwrap().0, b"isolated");
        assert!(take(target).is_none());
    }
}

use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex},
    time::{Duration, Instant},
};

pub struct Secret(pub Vec<u8>);
impl Drop for Secret {
    fn drop(&mut self) {
        self.0.fill(0);
    }
}
static PENDING: LazyLock<Mutex<HashMap<String, (Instant, Secret)>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

pub fn local_endpoint(address: &str) -> bool {
    address
        .parse::<std::net::SocketAddrV4>()
        .is_ok_and(|endpoint| {
            endpoint.ip() == &std::net::Ipv4Addr::LOCALHOST
                && endpoint.port() != 0
                && endpoint.to_string() == address
        })
}

pub fn install(address: &str, bytes: Vec<u8>) -> bool {
    let secret = Secret(bytes);
    if !local_endpoint(address)
        || secret.0.is_empty()
        || secret.0.len() > 4096
        || std::str::from_utf8(&secret.0).is_err()
    {
        return false;
    }
    let mut pending = PENDING.lock().unwrap();
    if pending.len() >= 16 || pending.contains_key(address) {
        return false;
    }
    let deadline = Instant::now() + Duration::from_secs(15);
    let key = address.to_owned();
    pending.insert(key.clone(), (deadline, secret));
    std::thread::spawn(move || {
        std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
        let mut pending = PENDING.lock().unwrap();
        if pending.get(&key).is_some_and(|v| v.0 == deadline) {
            pending.remove(&key);
        }
    });
    true
}

pub fn take(address: &str) -> Option<Secret> {
    PENDING
        .lock()
        .unwrap()
        .remove(address)
        .filter(|v| v.0 > Instant::now())
        .map(|v| v.1)
}
