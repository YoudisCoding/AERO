use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::os::raw::{c_char, c_void};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::{alloc_cstr, cstr_to_str};

const MAX_HTTP_RESPONSE_BYTES: u64 = 16 * 1024 * 1024;
const HTTP_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

static NEXT_ID: AtomicI64 = AtomicI64::new(1);

fn fresh_id() -> i64 {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
}

// ============================================================================
// 1. NATIVE OS MULTITHREADING & LOCK-FREE ATOMICS
// ============================================================================

static THREADS: OnceLock<Mutex<HashMap<i64, JoinHandle<()>>>> = OnceLock::new();
static ATOMICS: OnceLock<Mutex<HashMap<i64, Arc<AtomicI64>>>> = OnceLock::new();

fn threads() -> &'static Mutex<HashMap<i64, JoinHandle<()>>> {
    THREADS.get_or_init(|| Mutex::new(HashMap::new()))
}
fn atomics() -> &'static Mutex<HashMap<i64, Arc<AtomicI64>>> {
    ATOMICS.get_or_init(|| Mutex::new(HashMap::new()))
}

#[no_mangle]
pub unsafe extern "C" fn aero_thread_spawn(fn_ptr: *const c_void) -> i64 {
    if fn_ptr.is_null() {
        return -1;
    }
    let addr = fn_ptr as usize;
    let handle = thread::spawn(move || {
        let f: extern "C" fn() = std::mem::transmute(addr);
        f();
    });
    let id = fresh_id();
    threads().lock().unwrap().insert(id, handle);
    id
}

#[no_mangle]
pub extern "C" fn aero_thread_join(id: i64) {
    let h = threads().lock().unwrap().remove(&id);
    if let Some(handle) = h {
        let _ = handle.join();
    }
}

#[no_mangle]
pub extern "C" fn aero_thread_current_id() -> i64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    thread::current().id().hash(&mut hasher);
    (hasher.finish() & 0x7FFF_FFFF_FFFF_FFFF) as i64
}

#[no_mangle]
pub extern "C" fn aero_atomic_new(initial: i64) -> i64 {
    let id = fresh_id();
    atomics().lock().unwrap().insert(id, Arc::new(AtomicI64::new(initial)));
    id
}

#[no_mangle]
pub extern "C" fn aero_atomic_add(id: i64, delta: i64) -> i64 {
    let atom = atomics().lock().unwrap_or_else(|e| e.into_inner()).get(&id).cloned();
    if let Some(a) = atom {
        a.fetch_add(delta, Ordering::SeqCst).wrapping_add(delta)
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn aero_atomic_free(id: i64) {
    atomics().lock().unwrap_or_else(|e| e.into_inner()).remove(&id);
}

#[no_mangle]
pub extern "C" fn aero_atomic_load(id: i64) -> i64 {
    let atom = atomics().lock().unwrap().get(&id).cloned();
    atom.map(|a| a.load(Ordering::SeqCst)).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn aero_atomic_store(id: i64, val: i64) {
    let atom = atomics().lock().unwrap().get(&id).cloned();
    if let Some(a) = atom {
        a.store(val, Ordering::SeqCst);
    }
}

// ============================================================================
// 2. NATIVE TCP NETWORKING
// ============================================================================

static LISTENERS: OnceLock<Mutex<HashMap<i64, TcpListener>>> = OnceLock::new();
static STREAMS: OnceLock<Mutex<HashMap<i64, TcpStream>>> = OnceLock::new();

fn listeners() -> &'static Mutex<HashMap<i64, TcpListener>> {
    LISTENERS.get_or_init(|| Mutex::new(HashMap::new()))
}
fn streams() -> &'static Mutex<HashMap<i64, TcpStream>> {
    STREAMS.get_or_init(|| Mutex::new(HashMap::new()))
}

#[no_mangle]
pub unsafe extern "C" fn aero_net_tcp_listen(addr: *const c_char) -> i64 {
    let a = cstr_to_str(addr);
    match TcpListener::bind(a) {
        Ok(l) => {
            let id = fresh_id();
            listeners().lock().unwrap().insert(id, l);
            id
        }
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "C" fn aero_net_tcp_accept(listener_id: i64) -> i64 {
    let cloned = {
        listeners()
            .lock()
            .unwrap()
            .get(&listener_id)
            .and_then(|l| l.try_clone().ok())
    };
    let Some(listener) = cloned else {
        return -1;
    };
    match listener.accept() {
        Ok((stream, _)) => {
            let id = fresh_id();
            streams().lock().unwrap().insert(id, stream);
            id
        }
        Err(_) => -1,
    }
}

#[no_mangle]
pub unsafe extern "C" fn aero_net_tcp_connect(addr: *const c_char) -> i64 {
    let a = cstr_to_str(addr);
    match TcpStream::connect(a) {
        Ok(stream) => {
            let id = fresh_id();
            streams().lock().unwrap().insert(id, stream);
            id
        }
        Err(_) => -1,
    }
}

#[no_mangle]
pub unsafe extern "C" fn aero_net_tcp_send(sock_id: i64, data: *const c_char) -> i64 {
    let bytes = cstr_to_str(data).as_bytes();
    let cloned = {
        streams()
            .lock()
            .unwrap()
            .get(&sock_id)
            .and_then(|s| s.try_clone().ok())
    };
    let Some(mut stream) = cloned else {
        return -1;
    };
    match stream.write_all(bytes) {
        Ok(()) => {
            let _ = stream.flush();
            bytes.len() as i64
        }
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "C" fn aero_net_tcp_recv(sock_id: i64, max_bytes: i64) -> *mut c_char {
    let cloned = {
        streams()
            .lock()
            .unwrap()
            .get(&sock_id)
            .and_then(|s| s.try_clone().ok())
    };
    let Some(mut stream) = cloned else {
        return alloc_cstr("");
    };
    let cap = max_bytes.clamp(1, 1_048_576) as usize;
    let mut buf = vec![0u8; cap];
    match stream.read(&mut buf) {
        Ok(n) => {
            let s = String::from_utf8_lossy(&buf[..n]);
            alloc_cstr(&s)
        }
        Err(_) => alloc_cstr(""),
    }
}

#[no_mangle]
pub extern "C" fn aero_net_tcp_close(handle_id: i64) {
    streams().lock().unwrap().remove(&handle_id);
    listeners().lock().unwrap().remove(&handle_id);
}

fn parse_http_url(url: &str) -> Option<(String, String, String)> {
    // Prevent HTTP header / CRLF injection and reject unsupported https:// cleanly
    if url.is_empty() || url.bytes().any(|b| b == b'\r' || b == b'\n' || b == 0) {
        return None;
    }
    if url.starts_with("https://") {
        return None;
    }
    let rest = url.strip_prefix("http://").unwrap_or(url);
    let (host_port, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    if host_port.is_empty() || host_port.bytes().any(|b| b.is_ascii_whitespace()) {
        return None;
    }
    let addr = if host_port.contains(':') {
        host_port.to_string()
    } else {
        format!("{}:80", host_port)
    };
    Some((addr, host_port.to_string(), path.to_string()))
}

fn http_request(method: &str, url: &str, body: &str) -> String {
    let Some((addr, host, path)) = parse_http_url(url) else {
        return String::new();
    };
    let Ok(mut addrs) = addr.to_socket_addrs() else {
        return String::new();
    };
    let Some(sock_addr) = addrs.next() else {
        return String::new();
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&sock_addr, HTTP_CONNECT_TIMEOUT) else {
        return String::new();
    };
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(10)));
    let req = if method == "POST" {
        format!(
            "POST {} HTTP/1.1\r\nHost: {}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            path,
            host,
            body.len(),
            body
        )
    } else {
        format!(
            "GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            path, host
        )
    };
    if stream.write_all(req.as_bytes()).is_err() {
        return String::new();
    }
    let _ = stream.flush();
    let mut raw = Vec::new();
    let _ = stream.take(MAX_HTTP_RESPONSE_BYTES).read_to_end(&mut raw);
    let text = String::from_utf8_lossy(&raw);
    if let Some((_, b)) = text.split_once("\r\n\r\n") {
        b.to_string()
    } else {
        text.into_owned()
    }
}

#[no_mangle]
pub unsafe extern "C" fn aero_net_http_get(url: *const c_char) -> *mut c_char {
    alloc_cstr(&http_request("GET", cstr_to_str(url), ""))
}

#[no_mangle]
pub unsafe extern "C" fn aero_net_http_post(url: *const c_char, body: *const c_char) -> *mut c_char {
    alloc_cstr(&http_request("POST", cstr_to_str(url), cstr_to_str(body)))
}

// ============================================================================
// 3. TCP TUNING, PING, NATIVE UDP SOCKETS & STANDARD DNS / HOST INFO
// ============================================================================

struct UdpEntry {
    sock: UdpSocket,
    last_peer: String,
}

static UDP_SOCKETS: OnceLock<Mutex<HashMap<i64, UdpEntry>>> = OnceLock::new();

fn udp_sockets() -> &'static Mutex<HashMap<i64, UdpEntry>> {
    UDP_SOCKETS.get_or_init(|| Mutex::new(HashMap::new()))
}

#[no_mangle]
pub extern "C" fn aero_net_tcp_set_nodelay(sock_id: i64, enabled: bool) -> bool {
    let guard = streams().lock().unwrap_or_else(|e| e.into_inner());
    match guard.get(&sock_id) {
        Some(s) => s.set_nodelay(enabled).is_ok(),
        None => false,
    }
}

#[no_mangle]
pub extern "C" fn aero_net_tcp_set_timeout(sock_id: i64, ms: i64) -> bool {
    let dur = if ms <= 0 {
        None
    } else {
        Some(Duration::from_millis(ms.min(300_000) as u64))
    };
    let guard = streams().lock().unwrap_or_else(|e| e.into_inner());
    match guard.get(&sock_id) {
        Some(s) => s.set_read_timeout(dur).is_ok() && s.set_write_timeout(dur).is_ok(),
        None => false,
    }
}

#[no_mangle]
pub extern "C" fn aero_net_tcp_peer_addr(sock_id: i64) -> *mut c_char {
    let guard = streams().lock().unwrap_or_else(|e| e.into_inner());
    let addr = guard
        .get(&sock_id)
        .and_then(|s| s.peer_addr().ok())
        .map(|a| a.to_string())
        .unwrap_or_default();
    alloc_cstr(&addr)
}

#[no_mangle]
pub unsafe extern "C" fn aero_net_tcp_ping_ms(
    host: *const c_char,
    port: i32,
    timeout_ms: i32,
) -> f64 {
    let h = cstr_to_str(host).trim();
    if h.is_empty() || !(1..=65535).contains(&port) {
        return -1.0;
    }
    let timeout = Duration::from_millis(timeout_ms.clamp(50, 30_000) as u64);
    let target = format!("{}:{}", h, port);
    let Ok(mut addrs) = target.to_socket_addrs() else {
        return -1.0;
    };
    let Some(sock_addr) = addrs.next() else {
        return -1.0;
    };
    let t0 = Instant::now();
    match TcpStream::connect_timeout(&sock_addr, timeout) {
        Ok(_) => t0.elapsed().as_secs_f64() * 1000.0,
        Err(_) => -1.0,
    }
}

#[no_mangle]
pub unsafe extern "C" fn aero_net_udp_bind(addr: *const c_char) -> i64 {
    let a = cstr_to_str(addr);
    match UdpSocket::bind(a) {
        Ok(sock) => {
            let id = fresh_id();
            udp_sockets().lock().unwrap_or_else(|e| e.into_inner()).insert(
                id,
                UdpEntry {
                    sock,
                    last_peer: String::new(),
                },
            );
            id
        }
        Err(_) => -1,
    }
}

#[no_mangle]
pub unsafe extern "C" fn aero_net_udp_send_to(
    sock_id: i64,
    addr: *const c_char,
    data: *const c_char,
) -> i64 {
    let target = cstr_to_str(addr);
    let bytes = cstr_to_str(data).as_bytes();
    let cloned = {
        udp_sockets()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&sock_id)
            .and_then(|e| e.sock.try_clone().ok())
    };
    let Some(sock) = cloned else {
        return -1;
    };
    match sock.send_to(bytes, target) {
        Ok(n) => n as i64,
        Err(_) => -1,
    }
}

#[no_mangle]
pub extern "C" fn aero_net_udp_recv_from(sock_id: i64, max_bytes: i64) -> *mut c_char {
    let cloned = {
        udp_sockets()
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(&sock_id)
            .and_then(|e| e.sock.try_clone().ok())
    };
    let Some(sock) = cloned else {
        return alloc_cstr("");
    };
    let cap = max_bytes.clamp(1, 65_535) as usize;
    let mut buf = vec![0u8; cap];
    match sock.recv_from(&mut buf) {
        Ok((n, peer)) => {
            if let Some(entry) = udp_sockets()
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get_mut(&sock_id)
            {
                entry.last_peer = peer.to_string();
            }
            let s = String::from_utf8_lossy(&buf[..n]);
            alloc_cstr(&s)
        }
        Err(_) => alloc_cstr(""),
    }
}

#[no_mangle]
pub extern "C" fn aero_net_udp_last_peer(sock_id: i64) -> *mut c_char {
    let guard = udp_sockets().lock().unwrap_or_else(|e| e.into_inner());
    let peer = guard
        .get(&sock_id)
        .map(|e| e.last_peer.clone())
        .unwrap_or_default();
    alloc_cstr(&peer)
}

#[no_mangle]
pub extern "C" fn aero_net_udp_local_addr(sock_id: i64) -> *mut c_char {
    let guard = udp_sockets().lock().unwrap_or_else(|e| e.into_inner());
    let addr = guard
        .get(&sock_id)
        .and_then(|e| e.sock.local_addr().ok())
        .map(|a| a.to_string())
        .unwrap_or_default();
    alloc_cstr(&addr)
}

#[no_mangle]
pub extern "C" fn aero_net_udp_set_timeout(sock_id: i64, ms: i64) -> bool {
    let dur = if ms <= 0 {
        None
    } else {
        Some(Duration::from_millis(ms.min(300_000) as u64))
    };
    let guard = udp_sockets().lock().unwrap_or_else(|e| e.into_inner());
    match guard.get(&sock_id) {
        Some(e) => e.sock.set_read_timeout(dur).is_ok() && e.sock.set_write_timeout(dur).is_ok(),
        None => false,
    }
}

#[no_mangle]
pub extern "C" fn aero_net_udp_close(sock_id: i64) {
    udp_sockets()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(&sock_id);
}

#[no_mangle]
pub unsafe extern "C" fn aero_net_dns_resolve(host: *const c_char) -> *mut c_char {
    let h = cstr_to_str(host).trim();
    if h.is_empty() || h.bytes().any(|b| b.is_ascii_whitespace() || b == 0) {
        return alloc_cstr("");
    }
    let query = if h.contains(':') {
        h.to_string()
    } else {
        format!("{}:0", h)
    };
    let Ok(addrs) = query.to_socket_addrs() else {
        return alloc_cstr("");
    };
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for a in addrs {
        let ip = a.ip().to_string();
        if seen.insert(ip.clone()) {
            out.push(ip);
        }
    }
    alloc_cstr(&out.join(","))
}

#[no_mangle]
pub extern "C" fn aero_net_local_ip() -> *mut c_char {
    // Standard OS routing-table query (UDP connect sends zero packets; works on Ethernet & Wi-Fi)
    if let Ok(sock) = UdpSocket::bind("0.0.0.0:0") {
        if sock.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = sock.local_addr() {
                return alloc_cstr(&addr.ip().to_string());
            }
        }
    }
    alloc_cstr("127.0.0.1")
}

#[no_mangle]
pub extern "C" fn aero_net_hostname() -> *mut c_char {
    let name = std::env::var("COMPUTERNAME")
        .or_else(|_| std::env::var("HOSTNAME"))
        .unwrap_or_else(|_| "localhost".to_string());
    alloc_cstr(&name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::{CStr, CString};

    #[test]
    fn udp_loopback_and_tcp_diagnostics() {
        let bind_addr = CString::new("127.0.0.1:0").unwrap();
        let s1 = unsafe { aero_net_udp_bind(bind_addr.as_ptr()) };
        let s2 = unsafe { aero_net_udp_bind(bind_addr.as_ptr()) };
        assert!(s1 > 0 && s2 > 0);
        assert!(aero_net_udp_set_timeout(s1, 2000));

        let s1_addr_ptr = aero_net_udp_local_addr(s1);
        let s1_addr = unsafe { CStr::from_ptr(s1_addr_ptr).to_string_lossy().into_owned() };
        assert!(s1_addr.starts_with("127.0.0.1:"));

        let dst_c = CString::new(s1_addr.clone()).unwrap();
        let payload = CString::new("hello-aero-udp").unwrap();
        let sent = unsafe { aero_net_udp_send_to(s2, dst_c.as_ptr(), payload.as_ptr()) };
        assert_eq!(sent, 14);

        let recv_ptr = aero_net_udp_recv_from(s1, 256);
        let recv_str = unsafe { CStr::from_ptr(recv_ptr).to_string_lossy().into_owned() };
        assert_eq!(recv_str, "hello-aero-udp");

        let peer_ptr = aero_net_udp_last_peer(s1);
        let peer_str = unsafe { CStr::from_ptr(peer_ptr).to_string_lossy().into_owned() };
        assert!(peer_str.starts_with("127.0.0.1:"));

        aero_net_udp_close(s1);
        aero_net_udp_close(s2);

        // Localhost TCP ping + DNS resolve + local IP
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port() as i32;
        let host_c = CString::new("127.0.0.1").unwrap();
        let ms = unsafe { aero_net_tcp_ping_ms(host_c.as_ptr(), port, 1000) };
        assert!(ms >= 0.0 && ms < 1000.0);

        let dns_q = CString::new("localhost").unwrap();
        let dns_ptr = unsafe { aero_net_dns_resolve(dns_q.as_ptr()) };
        let dns_str = unsafe { CStr::from_ptr(dns_ptr).to_string_lossy().into_owned() };
        assert!(!dns_str.is_empty());

        let lip_ptr = aero_net_local_ip();
        let lip_str = unsafe { CStr::from_ptr(lip_ptr).to_string_lossy().into_owned() };
        assert!(!lip_str.is_empty());

        unsafe {
            let _ = CString::from_raw(s1_addr_ptr);
            let _ = CString::from_raw(recv_ptr);
            let _ = CString::from_raw(peer_ptr);
            let _ = CString::from_raw(dns_ptr);
            let _ = CString::from_raw(lip_ptr);
        }
    }
}
