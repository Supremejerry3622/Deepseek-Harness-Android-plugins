use crate::config::{
    adb_bin_path, find_prefix_or_path_bin, prefix_command, run_command_timeout, HubConfig,
};
use crate::otg_bridge::{list_otg_devices, OtgListResult};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4, TcpStream, UdpSocket};
use std::os::unix::io::FromRawFd;
use std::path::Path;
use std::time::{Duration, Instant};

const MDNS_ADDR: Ipv4Addr = Ipv4Addr::new(224, 0, 0, 251);
const MDNS_PORT: u16 = 5353;

const MDNS_SERVICES: &[&str] = &[
    "_ssh._tcp.local.",
    "_sftp-ssh._tcp.local.",
    "_workstation._tcp.local.",
    "_adb-tls-connect._tcp.local.",
    "_adb-tls-pairing._tcp.local.",
    "_adb._tcp.local.",
];

#[derive(Debug, Clone, Serialize)]
pub struct LocalInterface {
    pub name: String,
    pub ipv4: String,
    pub prefix_len: u8,
    /// "usb_tethering" | "wifi_hotspot" | "vpn_tailscale" | "cellular" | "other"
    pub kind: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredHost {
    pub ip: String,
    pub interface: String,
    pub transport_hint: String,
    pub mac: Option<String>,
    pub state: Option<String>,
    pub open_ports: Vec<u16>,
    pub ssh_ready: bool,
    pub winrm_ready: bool,
    pub rdp_ready: bool,
    pub adb_5555_ready: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct MdnsServiceRecord {
    pub ip: String,
    pub port: u16,
    pub service_type: String,
    pub service_name: String,
    pub is_self: bool,
    pub source: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct TailscalePeer {
    pub hostname: String,
    pub dns_name: String,
    pub os: String,
    pub ips: Vec<String>,
    pub online: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DiscoverAllResult {
    pub local_interfaces: Vec<LocalInterface>,
    pub usb_tethering_active: bool,
    pub usb_tethering_hosts: Vec<DiscoveredHost>,
    pub neighbor_hosts: Vec<DiscoveredHost>,
    pub mdns_ssh_services: Vec<MdnsServiceRecord>,
    pub mdns_adb_connect: Vec<MdnsServiceRecord>,
    pub mdns_adb_pairing: Vec<MdnsServiceRecord>,
    pub tailscale_peers: Vec<TailscalePeer>,
    pub otg: OtgListResult,
}

pub fn classify_interface(name: &str) -> &'static str {
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("rndis")
        || lower.starts_with("usb")
        || lower.starts_with("ncm")
        || lower.starts_with("ecm")
        || lower.starts_with("eth")
    {
        "usb_tethering"
    } else if lower.starts_with("wlan")
        || lower.starts_with("swlan")
        || lower.starts_with("ap")
        || lower.starts_with("softap")
        || lower.starts_with("p2p")
    {
        "wifi_hotspot"
    } else if lower.starts_with("tailscale") || lower.starts_with("tun") || lower.starts_with("wg")
    {
        "vpn_tailscale"
    } else if lower.starts_with("rmnet") || lower.starts_with("ccmni") || lower.starts_with("wwan")
    {
        "cellular"
    } else {
        "other"
    }
}

/// Detect active IPv4 network interfaces on Android (`ip -4 -o addr show`).
pub fn list_local_interfaces() -> Vec<LocalInterface> {
    let mut out = Vec::new();
    let ip_bin = find_prefix_or_path_bin("ip");
    if let Some(bin) = ip_bin {
        let mut cmd = prefix_command(&bin);
        cmd.args(["-4", "-o", "addr", "show"]);
        if let Ok(res) = run_command_timeout(cmd, 2_500) {
            if res.exit_code == 0 {
                for line in res.stdout.lines() {
                    // Example: `24: wlan0    inet 192.168.1.42/24 brd 192.168.1.255 scope global wlan0`
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() < 4 {
                        continue;
                    }
                    let iface = parts[1].trim_end_matches(':');
                    if iface == "lo" {
                        continue;
                    }
                    if let Some(inet_pos) = parts.iter().position(|&p| p == "inet") {
                        if let Some(cidr) = parts.get(inet_pos + 1) {
                            let (ip_s, pref) = match cidr.split_once('/') {
                                Some((a, b)) => (a, b.parse::<u8>().unwrap_or(24)),
                                None => (*cidr, 24),
                            };
                            if let Ok(ip) = ip_s.parse::<Ipv4Addr>() {
                                if !ip.is_loopback() && !ip.is_unspecified() {
                                    out.push(LocalInterface {
                                        name: iface.to_string(),
                                        ipv4: ip.to_string(),
                                        prefix_len: pref,
                                        kind: classify_interface(iface).to_string(),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    if out.is_empty() {
        if let Some(ip) = detect_primary_ipv4() {
            out.push(LocalInterface {
                name: "wlan0".to_string(),
                ipv4: ip.to_string(),
                prefix_len: 24,
                kind: "wifi_hotspot".to_string(),
            });
        }
    }
    out
}

pub fn detect_primary_ipv4() -> Option<Ipv4Addr> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    if sock.connect("8.8.8.8:53").is_err() {
        return None;
    }
    match sock.local_addr().ok()? {
        SocketAddr::V4(v4) => {
            let ip = *v4.ip();
            if !ip.is_loopback() && !ip.is_unspecified() {
                Some(ip)
            } else {
                None
            }
        }
        _ => None,
    }
}

#[derive(Debug, Clone)]
struct RawNeighbor {
    ip: String,
    iface: String,
    mac: Option<String>,
    state: Option<String>,
}

fn parse_ip_neigh_output(text: &str) -> Vec<RawNeighbor> {
    let mut out = Vec::new();
    for line in text.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }
        let Ok(ip) = parts[0].parse::<Ipv4Addr>() else {
            continue;
        };
        if ip.is_loopback() || ip.is_multicast() || ip.is_unspecified() {
            continue;
        }
        let mut iface = String::new();
        let mut mac = None;
        let mut i = 1;
        while i < parts.len() {
            if parts[i] == "dev" && i + 1 < parts.len() {
                iface = parts[i + 1].to_string();
                i += 2;
                continue;
            }
            if parts[i] == "lladdr" && i + 1 < parts.len() {
                mac = Some(parts[i + 1].to_string());
                i += 2;
                continue;
            }
            i += 1;
        }
        let state = parts.last().map(|s| s.to_string());
        if matches!(state.as_deref(), Some("FAILED") | Some("INCOMPLETE")) {
            continue;
        }
        out.push(RawNeighbor {
            ip: ip.to_string(),
            iface,
            mac,
            state,
        });
    }
    out
}

fn collect_neighbors() -> Vec<RawNeighbor> {
    let mut map: BTreeMap<String, RawNeighbor> = BTreeMap::new();

    if let Some(ip_bin) = find_prefix_or_path_bin("ip") {
        let mut cmd = prefix_command(&ip_bin);
        cmd.args(["-4", "neigh", "show"]);
        if let Ok(res) = run_command_timeout(cmd, 2_000) {
            if res.exit_code == 0 {
                for n in parse_ip_neigh_output(&res.stdout) {
                    map.entry(n.ip.clone()).or_insert(n);
                }
            }
        }
    }

    // Fallback: /proc/net/arp (works on some kernels where ip neigh is restricted)
    if let Ok(arp) = fs::read_to_string("/proc/net/arp") {
        for line in arp.lines().skip(1) {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 6 {
                if let Ok(ip) = parts[0].parse::<Ipv4Addr>() {
                    let mac = parts[3];
                    let flags = parts[2];
                    if flags != "0x0" && mac != "00:00:00:00:00:00" && !ip.is_loopback() {
                        map.entry(ip.to_string()).or_insert(RawNeighbor {
                            ip: ip.to_string(),
                            iface: parts[5].to_string(),
                            mac: Some(mac.to_string()),
                            state: Some("ARP".to_string()),
                        });
                    }
                }
            }
        }
    }

    // Optional elevated fallback via `$PREFIX/bin/rish` if Android SELinux hid ARP table from untrusted_app
    if map.is_empty() {
        if let Some(rish) = find_prefix_or_path_bin("rish") {
            let mut cmd = prefix_command(&rish);
            cmd.args(["-c", "ip -4 neigh show"]);
            if let Ok(res) = run_command_timeout(cmd, 1_500) {
                if res.exit_code == 0 && !res.timed_out {
                    for n in parse_ip_neigh_output(&res.stdout) {
                        map.entry(n.ip.clone()).or_insert(n);
                    }
                }
            }
        }
    }

    map.into_values().collect()
}

pub fn tcp_probe(ip: &str, port: u16, timeout_ms: u64) -> bool {
    let Ok(addr_ip) = ip.parse::<IpAddr>() else {
        return false;
    };
    let sa = SocketAddr::new(addr_ip, port);
    TcpStream::connect_timeout(&sa, Duration::from_millis(timeout_ms)).is_ok()
}

fn probe_neighbor_hosts(neighbors: Vec<RawNeighbor>, local_ips: &BTreeSet<String>) -> Vec<DiscoveredHost> {
    let filtered: Vec<RawNeighbor> = neighbors
        .into_iter()
        .filter(|n| !local_ips.contains(&n.ip))
        .take(24)
        .collect();

    let mut results = Vec::new();
    std::thread::scope(|s| {
        let handles: Vec<_> = filtered
            .into_iter()
            .map(|n| {
                s.spawn(move || {
                    let mut open_ports = Vec::new();
                    for &p in &[22u16, 5985, 3389, 5555] {
                        if tcp_probe(&n.ip, p, 180) {
                            open_ports.push(p);
                        }
                    }
                    let kind = classify_interface(&n.iface);
                    let hint = match kind {
                        "usb_tethering" => "usb_tethering_pc",
                        "wifi_hotspot" => "lan_or_hotspot",
                        "vpn_tailscale" => "vpn",
                        _ => "network_neighbor",
                    };
                    DiscoveredHost {
                        ssh_ready: open_ports.contains(&22),
                        winrm_ready: open_ports.contains(&5985),
                        rdp_ready: open_ports.contains(&3389),
                        adb_5555_ready: open_ports.contains(&5555),
                        ip: n.ip,
                        interface: n.iface,
                        transport_hint: hint.to_string(),
                        mac: n.mac,
                        state: n.state,
                        open_ports,
                    }
                })
            })
            .collect();

        for h in handles {
            if let Ok(item) = h.join() {
                results.push(item);
            }
        }
    });
    results
}

// ---------- On-Demand Zero-Polling mDNS Discovery (SSH + Remote ADB) ----------

fn bind_reusable_mdns_socket() -> Option<UdpSocket> {
    unsafe {
        let fd = libc::socket(libc::AF_INET, libc::SOCK_DGRAM, libc::IPPROTO_UDP);
        if fd < 0 {
            return None;
        }
        let one: libc::c_int = 1;
        let _ = libc::setsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_REUSEADDR,
            (&one as *const libc::c_int).cast(),
            std::mem::size_of::<libc::c_int>() as libc::socklen_t,
        );
        let _ = libc::setsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_REUSEPORT,
            (&one as *const libc::c_int).cast(),
            std::mem::size_of::<libc::c_int>() as libc::socklen_t,
        );
        let sin = libc::sockaddr_in {
            sin_family: libc::AF_INET as libc::sa_family_t,
            sin_port: MDNS_PORT.to_be(),
            sin_addr: libc::in_addr { s_addr: 0 },
            sin_zero: [0; 8],
        };
        if libc::bind(
            fd,
            (&sin as *const libc::sockaddr_in).cast(),
            std::mem::size_of::<libc::sockaddr_in>() as libc::socklen_t,
        ) < 0
        {
            libc::close(fd);
            return None;
        }
        Some(UdpSocket::from_raw_fd(fd))
    }
}

fn configure_multicast_socket(sock: &UdpSocket, local_ips: &[Ipv4Addr]) {
    let _ = sock.set_nonblocking(true);
    let _ = sock.set_multicast_loop_v4(true);
    let _ = sock.set_multicast_ttl_v4(255);
    let _ = sock.join_multicast_v4(&MDNS_ADDR, &Ipv4Addr::UNSPECIFIED);
    for ip in local_ips {
        let _ = sock.join_multicast_v4(&MDNS_ADDR, ip);
    }
}

fn encode_dns_name(fqdn: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(fqdn.len() + 2);
    for label in fqdn.trim_end_matches('.').split('.') {
        if label.is_empty() || label.len() > 63 {
            continue;
        }
        out.push(label.len() as u8);
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
    out
}

fn build_mdns_query(services: &[&str], qclass: u16) -> Vec<u8> {
    let mut pkt = Vec::with_capacity(256);
    let qcount = services.len() as u16;
    pkt.extend_from_slice(&[0x00, 0x00, 0x00, 0x00]);
    pkt.extend_from_slice(&qcount.to_be_bytes());
    pkt.extend_from_slice(&[0x00, 0x00, 0x00, 0x00, 0x00, 0x00]);
    for svc in services {
        let qname = encode_dns_name(svc);
        pkt.extend_from_slice(&qname);
        pkt.extend_from_slice(&12u16.to_be_bytes()); // PTR
        pkt.extend_from_slice(&qclass.to_be_bytes());
    }
    pkt
}

fn parse_dns_name(pkt: &[u8], start: usize) -> Option<(String, usize)> {
    let mut labels = Vec::new();
    let mut pos = start;
    let mut end_pos: Option<usize> = None;
    let mut jumps = 0u8;

    loop {
        if pos >= pkt.len() {
            return None;
        }
        let len = pkt[pos];
        if len == 0 {
            let next = end_pos.unwrap_or(pos + 1);
            return Some((labels.join("."), next));
        }
        if (len & 0xC0) == 0xC0 {
            if pos + 1 >= pkt.len() || jumps >= 16 {
                return None;
            }
            let ptr = (((len & 0x3F) as usize) << 8) | (pkt[pos + 1] as usize);
            if ptr >= pkt.len() {
                return None;
            }
            if end_pos.is_none() {
                end_pos = Some(pos + 2);
            }
            pos = ptr;
            jumps += 1;
            continue;
        }
        if (len & 0xC0) != 0 {
            return None;
        }
        let seg_len = len as usize;
        pos += 1;
        if pos + seg_len > pkt.len() {
            return None;
        }
        labels.push(String::from_utf8_lossy(&pkt[pos..pos + seg_len]).into_owned());
        pos += seg_len;
    }
}

struct ParsedSrv {
    instance: String,
    target: String,
    port: u16,
}

fn parse_mdns_packet(
    pkt: &[u8],
    srvs: &mut Vec<ParsedSrv>,
    a_records: &mut HashMap<String, String>,
) {
    if pkt.len() < 12 {
        return;
    }
    let flags = u16::from_be_bytes([pkt[2], pkt[3]]);
    if (flags & 0x8000) == 0 {
        return;
    }
    let qdcount = u16::from_be_bytes([pkt[4], pkt[5]]) as usize;
    let ancount = u16::from_be_bytes([pkt[6], pkt[7]]) as usize;
    let nscount = u16::from_be_bytes([pkt[8], pkt[9]]) as usize;
    let arcount = u16::from_be_bytes([pkt[10], pkt[11]]) as usize;

    let mut pos = 12usize;
    for _ in 0..qdcount {
        match parse_dns_name(pkt, pos) {
            Some((_, next)) if next + 4 <= pkt.len() => pos = next + 4,
            _ => return,
        }
    }

    let total_rr = ancount.saturating_add(nscount).saturating_add(arcount);
    for _ in 0..total_rr {
        let (name, next) = match parse_dns_name(pkt, pos) {
            Some(v) => v,
            None => return,
        };
        if next + 10 > pkt.len() {
            return;
        }
        let rtype = u16::from_be_bytes([pkt[next], pkt[next + 1]]);
        let rdlength = u16::from_be_bytes([pkt[next + 8], pkt[next + 9]]) as usize;
        let rdata_start = next + 10;
        let rdata_end = rdata_start + rdlength;
        if rdata_end > pkt.len() {
            return;
        }

        match rtype {
            1 if rdlength == 4 => {
                let ip = Ipv4Addr::new(
                    pkt[rdata_start],
                    pkt[rdata_start + 1],
                    pkt[rdata_start + 2],
                    pkt[rdata_start + 3],
                );
                if !ip.is_unspecified() {
                    a_records.insert(name.to_ascii_lowercase(), ip.to_string());
                }
            }
            33 if rdlength >= 7 => {
                let port = u16::from_be_bytes([pkt[rdata_start + 4], pkt[rdata_start + 5]]);
                if port > 0 {
                    if let Some((target, _)) = parse_dns_name(pkt, rdata_start + 6) {
                        srvs.push(ParsedSrv {
                            instance: name,
                            target: target.to_ascii_lowercase(),
                            port,
                        });
                    }
                }
            }
            _ => {}
        }
        pos = rdata_end;
    }
}

pub fn scan_mdns_services(
    local_ips: &BTreeSet<String>,
    adb_bin: Option<&Path>,
    timeout_ms: u64,
) -> (
    Vec<MdnsServiceRecord>,
    Vec<MdnsServiceRecord>,
    Vec<MdnsServiceRecord>,
) {
    let ipv4s: Vec<Ipv4Addr> = local_ips
        .iter()
        .filter_map(|s| s.parse::<Ipv4Addr>().ok())
        .collect();

    let mut sockets = Vec::new();
    if let Some(s5353) = bind_reusable_mdns_socket() {
        configure_multicast_socket(&s5353, &ipv4s);
        sockets.push(s5353);
    }
    if let Ok(ephem) = UdpSocket::bind("0.0.0.0:0") {
        configure_multicast_socket(&ephem, &ipv4s);
        sockets.push(ephem);
    }

    let q_qu = build_mdns_query(MDNS_SERVICES, 0x8001);
    let q_qm = build_mdns_query(MDNS_SERVICES, 0x0001);
    let dest = SocketAddr::V4(SocketAddrV4::new(MDNS_ADDR, MDNS_PORT));

    for sock in &sockets {
        let _ = sock.send_to(&q_qu, dest);
        let _ = sock.send_to(&q_qm, dest);
    }

    let mut global_a: HashMap<String, String> = HashMap::new();
    let mut pending_srvs: Vec<(ParsedSrv, Ipv4Addr)> = Vec::new();
    let started = Instant::now();
    let deadline = started + Duration::from_millis(timeout_ms.clamp(200, 5000));
    let mut resent = false;
    let mut buf = [0u8; 4096];

    while Instant::now() < deadline {
        if !resent && started.elapsed() >= Duration::from_millis(220) {
            for sock in &sockets {
                let _ = sock.send_to(&q_qu, dest);
            }
            resent = true;
        }
        let mut got_any = false;
        for sock in &sockets {
            loop {
                match sock.recv_from(&mut buf) {
                    Ok((len, src)) => {
                        got_any = true;
                        let src_ip = match src {
                            SocketAddr::V4(v4) => *v4.ip(),
                            _ => Ipv4Addr::UNSPECIFIED,
                        };
                        let mut local_srvs = Vec::new();
                        parse_mdns_packet(&buf[..len], &mut local_srvs, &mut global_a);
                        for srv in local_srvs {
                            pending_srvs.push((srv, src_ip));
                        }
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                    Err(_) => break,
                }
            }
        }
        if !got_any {
            std::thread::sleep(Duration::from_millis(15));
        }
    }

    let mut ssh_map: BTreeMap<String, MdnsServiceRecord> = BTreeMap::new();
    let mut adb_conn_map: BTreeMap<String, MdnsServiceRecord> = BTreeMap::new();
    let mut adb_pair_map: BTreeMap<String, MdnsServiceRecord> = BTreeMap::new();

    for (srv, src_ip) in pending_srvs {
        let ip = global_a
            .get(&srv.target)
            .cloned()
            .or_else(|| {
                if !src_ip.is_unspecified() && !src_ip.is_loopback() {
                    Some(src_ip.to_string())
                } else {
                    None
                }
            })
            .unwrap_or_default();
        if ip.is_empty() {
            continue;
        }
        let lower = srv.instance.to_ascii_lowercase();
        let is_self = local_ips.contains(&ip);
        let key = format!("{ip}:{}", srv.port);

        if lower.contains("_ssh._tcp") || lower.contains("_sftp-ssh._tcp") || lower.contains("_workstation._tcp") {
            let stype = if lower.contains("_sftp-ssh") {
                "_sftp-ssh._tcp"
            } else if lower.contains("_workstation") {
                "_workstation._tcp"
            } else {
                "_ssh._tcp"
            };
            ssh_map.entry(key).or_insert(MdnsServiceRecord {
                ip,
                port: srv.port,
                service_type: stype.to_string(),
                service_name: srv.instance.trim_end_matches('.').to_string(),
                is_self,
                source: "mdns-udp".to_string(),
            });
        } else if lower.contains("_adb-tls-connect._tcp") || lower.contains("_adb._tcp") {
            adb_conn_map.entry(key).or_insert(MdnsServiceRecord {
                ip,
                port: srv.port,
                service_type: "_adb-tls-connect._tcp".to_string(),
                service_name: srv.instance.trim_end_matches('.').to_string(),
                is_self,
                source: "mdns-udp".to_string(),
            });
        } else if lower.contains("_adb-tls-pairing._tcp") {
            adb_pair_map.entry(key).or_insert(MdnsServiceRecord {
                ip,
                port: srv.port,
                service_type: "_adb-tls-pairing._tcp".to_string(),
                service_name: srv.instance.trim_end_matches('.').to_string(),
                is_self,
                source: "mdns-udp".to_string(),
            });
        }
    }

    // Complementary `adb mdns services`
    if let Some(adb) = adb_bin {
        let mut cmd = prefix_command(adb);
        cmd.args(["mdns", "services"]);
        if let Ok(res) = run_command_timeout(cmd, 800) {
            if res.exit_code == 0 {
                for line in res.stdout.lines() {
                    let trimmed = line.trim();
                    if trimmed.is_empty()
                        || trimmed.starts_with("List of")
                        || trimmed.contains("not supported")
                    {
                        continue;
                    }
                    let parts: Vec<&str> = trimmed.split_whitespace().collect();
                    if parts.len() >= 3 {
                        let ep = parts[parts.len() - 1];
                        if let Some((ip, port_s)) = ep.rsplit_once(':') {
                            if let Ok(port) = port_s.parse::<u16>() {
                                let svc_name = parts[..parts.len() - 1].join(" ");
                                let lower = svc_name.to_ascii_lowercase();
                                let is_self = local_ips.contains(ip);
                                let key = format!("{ip}:{port}");
                                if lower.contains("_adb-tls-pairing") {
                                    adb_pair_map.entry(key).or_insert(MdnsServiceRecord {
                                        ip: ip.to_string(),
                                        port,
                                        service_type: "_adb-tls-pairing._tcp".to_string(),
                                        service_name: svc_name,
                                        is_self,
                                        source: "adb-mdns".to_string(),
                                    });
                                } else if lower.contains("_adb") {
                                    adb_conn_map.entry(key).or_insert(MdnsServiceRecord {
                                        ip: ip.to_string(),
                                        port,
                                        service_type: "_adb-tls-connect._tcp".to_string(),
                                        service_name: svc_name,
                                        is_self,
                                        source: "adb-mdns".to_string(),
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    (
        ssh_map.into_values().collect(),
        adb_conn_map.into_values().collect(),
        adb_pair_map.into_values().collect(),
    )
}

fn discover_tailscale_peers() -> Vec<TailscalePeer> {
    let Some(ts) = find_prefix_or_path_bin("tailscale") else {
        return Vec::new();
    };
    let mut cmd = prefix_command(&ts);
    cmd.args(["status", "--json"]);
    let Ok(res) = run_command_timeout(cmd, 2_000) else {
        return Vec::new();
    };
    if res.exit_code != 0 {
        return Vec::new();
    }
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&res.stdout) else {
        return Vec::new();
    };
    let mut peers = Vec::new();
    if let Some(obj) = val.get("Peer").and_then(|v| v.as_object()) {
        for (_k, p) in obj {
            let hostname = p
                .get("HostName")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let dns_name = p
                .get("DNSName")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim_end_matches('.')
                .to_string();
            let os = p
                .get("OS")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            let online = p.get("Online").and_then(|v| v.as_bool()).unwrap_or(false);
            let ips = p
                .get("TailscaleIPs")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            peers.push(TailscalePeer {
                hostname,
                dns_name,
                os,
                ips,
                online,
            });
        }
    }
    peers
}

/// Full zero-config discovery across USB Tethering, LAN/Hotspot neighbors, mDNS (SSH + remote ADB), Tailscale, and USB OTG Bridge.
pub fn discover_all(cfg: &HubConfig, scan_ms: u64) -> DiscoverAllResult {
    let local_interfaces = list_local_interfaces();
    let local_ips: BTreeSet<String> = local_interfaces.iter().map(|i| i.ipv4.clone()).collect();
    let usb_tethering_active = local_interfaces.iter().any(|i| i.kind == "usb_tethering");

    let neighbors = collect_neighbors();
    let probed = probe_neighbor_hosts(neighbors, &local_ips);

    let mut usb_tethering_hosts = Vec::new();
    let mut neighbor_hosts = Vec::new();
    for h in probed {
        if h.transport_hint == "usb_tethering_pc" {
            usb_tethering_hosts.push(h);
        } else {
            neighbor_hosts.push(h);
        }
    }

    let (mdns_ssh_services, mdns_adb_connect, mdns_adb_pairing) =
        scan_mdns_services(&local_ips, adb_bin_path().as_deref(), scan_ms);
    let tailscale_peers = discover_tailscale_peers();
    let otg = list_otg_devices(cfg);

    DiscoverAllResult {
        local_interfaces,
        usb_tethering_active,
        usb_tethering_hosts,
        neighbor_hosts,
        mdns_ssh_services,
        mdns_adb_connect,
        mdns_adb_pairing,
        tailscale_peers,
        otg,
    }
}
