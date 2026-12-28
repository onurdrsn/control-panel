/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/core/src/parse/net/tests.rs                              */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Unit tests for the network parsers.                             */
/*                                                                            */
/* ************************************************************************** */

//! Unit tests for the network parsers.

use super::*;

#[test]
fn ss_listening_ports() {
    let t = "tcp LISTEN 0 128 0.0.0.0:22 0.0.0.0:* users:((\"sshd\",pid=812,fd=3))\n\
tcp LISTEN 0 128 127.0.0.1:631 0.0.0.0:* users:((\"cupsd\",pid=9,fd=7))\n\
tcp LISTEN 0 128 [::]:22 [::]:* users:((\"sshd\",pid=812,fd=4))\n\
udp UNCONN 0 0 [fe80::1%wlan0]:546 [::]:* users:((\"NetworkManager\",pid=5,fd=1))\n";
    let v = ss_listen(t);
    assert_eq!(v.len(), 3, "v4/v6 sshd collapse into one public entry");
    assert_eq!((v[0].port, v[0].process.as_str(), v[0].public), (22, "sshd", true));
    assert!(v.iter().any(|p| p.port == 546 && !p.public && p.addr == "fe80::1"));
}

#[test]
fn ss_connections() {
    let v = ss_conns(
        "ESTAB 0 0 10.0.0.2:5555 [::ffff:93.184.216.34]:443 users:((\"curl\",pid=1,fd=3))\nLISTEN 0 0 *:1 *:*\n",
    );
    assert_eq!(v.len(), 1);
    assert_eq!((v[0].remote_ip.as_str(), v[0].process.as_str()), ("93.184.216.34", "curl"));
}

#[test]
fn proc_net_tcp_v4_and_v6() {
    let v4 = "  sl  local_address rem_address   st\n   0: 0100007F:0277 00000000:0000 0A 0\n   1: 0200000A:D431 \
        22D8B85D:01BB 01 0\n";
    let e = proc_tcp(v4, false);
    assert_eq!((e[0].local_ip.as_str(), e[0].local_port, e[0].state), ("127.0.0.1", 631, TcpState::Listen));
    assert_eq!((e[1].remote_ip.as_str(), e[1].remote_port), ("93.184.216.34", 443));
    let v6 = "h\n 0: 00000000000000000000000001000000:0016 00000000000000000000000000000000:0000 0A 0\n";
    assert_eq!(proc_tcp(v6, true)[0].local_ip, "::1");
    let full = "h\n   0: 0200000A:D431 22D8B85D:01BB 01 00000000:00000000 00:00000000 00000000  1000  \
                0 98765 1\n";
    let e = proc_tcp(full, false);
    assert_eq!((e[0].uid, e[0].inode), (Some(1000), 98765));
}

#[test]
fn windows_and_macos_netstat() {
    let win = "  TCP    0.0.0.0:135     0.0.0.0:0      LISTENING     1044\n  TCP    10.0.0.2:5050   20.1.2.3:44\
        3   ESTABLISHED   99\n";
    let e = netstat(win, false);
    assert_eq!((e[0].pid, e[1].pid), (Some(1044), Some(99)));
    assert_eq!((e[1].state, e[1].remote_ip.as_str()), (TcpState::Established, "20.1.2.3"));
    let lp = netstat_listen(win, false);
    assert_eq!((lp[0].port, lp[0].pid.as_str(), lp[0].public), (135, "1044", true));
    let mac =
        "tcp4  0  0  192.168.1.5.52341  17.57.146.10.443  ESTABLISHED\ntcp46 0  0  *.22   *.*   LISTEN\n";
    let m = netstat(mac, true);
    assert_eq!((m[0].local_port, m[0].remote_ip.as_str()), (52341, "17.57.146.10"));
    assert_eq!(netstat_listen(mac, true)[0].port, 22);
}

#[test]
fn public_address_detection() {
    assert!(is_public("8.8.8.8"));
    assert!(!is_public("192.168.1.1"));
    assert!(!is_public("100.64.0.1"));
    assert!(!is_public("fe80::1"));
    assert!(is_public("2001:4860::8888"));
    assert!(!is_public("not-an-ip"));
}

#[test]
fn kernel_counters_and_netdev() {
    let ns = "TcpExt: SyncookiesSent ListenDrops\nTcpExt: 3 7\n";
    let m = counters(&[ns]);
    assert_eq!((m["TcpExt.SyncookiesSent"], m["TcpExt.ListenDrops"]), (3, 7));
    let dev = "h1\nh2\n  eth0: 100 1 0 0 0 0 0 0 200 2 0 0 0 0 0 0\n";
    assert_eq!(netdev(dev)["eth0"], (100, 200));
}
