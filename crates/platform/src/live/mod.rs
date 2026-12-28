/* ************************************************************************** */
/*                                                                            */
/*   File:    crates/platform/src/live/mod.rs                                 */
/*   By:      onurdrsn <github.com/onurdrsn>                                  */
/*   Created: 2026/12/27                                                      */
/*   Project: control-panel                                                   */
/*   Purpose: Live sampler: TCP states, traffic, CPU and memory every two     */
/*            seconds, without privileges.                                    */
/*                                                                            */
/* ************************************************************************** */

//! Live sampler: TCP states, traffic, CPU and memory every two seconds, without privileges.

mod owners;
mod tcp;

pub use owners::PeerProc;

use cp_core::parse::net::{TcpEntry, TcpState, is_public};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Samples kept in memory (6 minutes at 2 s).
pub const HISTORY: usize = 180;
const PERIOD: Duration = Duration::from_secs(2);

#[derive(Clone, Default, Debug)]
pub struct Sample {
    pub t: f64,
    pub established: usize,
    pub syn_recv: usize,
    pub syn_sent: usize,
    pub time_wait: usize,
    pub listen: usize,
    pub other: usize,
    pub rx_kbs: f64,
    pub tx_kbs: f64,
    pub cpu: f32,
    pub mem_used: u64,
    pub mem_total: u64,
    pub load1: f64,
    pub syncookies_delta: u64,
    pub listen_drops_delta: u64,
    pub rst_delta: u64,
}

/// Remote peer aggregated over its sockets.
#[derive(Clone, Default, Debug)]
pub struct Remote {
    pub ip: String,
    pub count: usize,
    pub syn_recv: usize,
    pub ports: Vec<u16>,
    pub local_ports: Vec<u16>,
    pub public: bool,
    /// Programs holding connections to this peer (one per process, or per user when hidden).
    pub procs: Vec<PeerProc>,
}

#[derive(Clone, Default, Debug)]
pub struct Iface {
    pub name: String,
    pub rx_kbs: f64,
    pub tx_kbs: f64,
}

#[derive(Default)]
pub struct LiveData {
    pub history: VecDeque<Sample>,
    pub remotes: Vec<Remote>,
    pub ifaces: Vec<Iface>,
}

pub type Shared = Arc<Mutex<LiveData>>;

/// Start the sampler thread; `notify` is called after every sample (e.g. request a repaint).
pub fn spawn(notify: impl Fn() + Send + 'static) -> Shared {
    let data: Shared = Arc::new(Mutex::new(LiveData::default()));
    let d = data.clone();
    std::thread::spawn(move || {
        let mut s = Sampler::new();
        loop {
            let (sample, remotes, ifaces) = s.next();
            if let Ok(mut g) = d.lock() {
                g.history.push_back(sample);
                while g.history.len() > HISTORY {
                    g.history.pop_front();
                }
                g.remotes = remotes;
                g.ifaces = ifaces;
            }
            notify();
            std::thread::sleep(PERIOD);
        }
    });
    data
}

struct Sampler {
    start: Instant,
    last: Instant,
    sys: Option<sysinfo::System>,
    nets: Option<sysinfo::Networks>,
    counters: HashMap<String, u64>,
    owners: owners::Owners,
}

impl Sampler {
    fn new() -> Self {
        let sys = sysinfo::System::new().ok();
        let nets = sysinfo::Networks::new_with_refreshed_list().ok();
        let owners = owners::Owners::default();
        Sampler { start: Instant::now(), last: Instant::now(), sys, nets, counters: tcp::counters(), owners }
    }

    fn next(&mut self) -> (Sample, Vec<Remote>, Vec<Iface>) {
        let mut s = Sample { t: self.start.elapsed().as_secs_f64(), ..Default::default() };
        let entries = tcp::entries();
        let procs = self.owners.resolve(&entries, self.sys.as_mut());
        let remotes = tcp_sample(&mut s, &entries, &procs);
        let dt = self.last.elapsed().as_secs_f64().max(0.1);
        self.last = Instant::now();
        let ifaces = self.traffic(&mut s, dt);
        self.system(&mut s);
        let c = tcp::counters();
        let delta = |k: &str| c.get(k).unwrap_or(&0).saturating_sub(*self.counters.get(k).unwrap_or(&0));
        (s.syncookies_delta, s.listen_drops_delta, s.rst_delta) =
            (delta("TcpExt.SyncookiesSent"), delta("TcpExt.ListenDrops"), delta("Tcp.OutRsts"));
        self.counters = c;
        (s, remotes, ifaces)
    }

    fn traffic(&mut self, s: &mut Sample, dt: f64) -> Vec<Iface> {
        let Some(nets) = self.nets.as_mut() else { return Vec::new() };
        nets.refresh(true);
        let virt = |n: &str| {
            n == "lo"
                || ["veth", "br-", "docker", "virbr", "utun", "awdl", "llw", "Loopback"]
                    .iter()
                    .any(|p| n.starts_with(p))
        };
        let mut v: Vec<Iface> = nets
            .iter()
            .map(|(n, d)| (n.to_string_lossy().into_owned(), d))
            .filter(|(n, _)| !virt(n))
            .map(|(name, d)| Iface {
                name,
                rx_kbs: d.received() as f64 / 1024.0 / dt,
                tx_kbs: d.transmitted() as f64 / 1024.0 / dt,
            })
            .collect();
        v.sort_by(|a, b| a.name.cmp(&b.name));
        s.rx_kbs = v.iter().map(|i| i.rx_kbs).sum();
        s.tx_kbs = v.iter().map(|i| i.tx_kbs).sum();
        v
    }

    fn system(&mut self, s: &mut Sample) {
        if let Some(sys) = self.sys.as_mut() {
            sys.refresh_cpu_usage();
            sys.refresh_memory();
            (s.cpu, s.mem_used, s.mem_total) =
                (sys.global_cpu_usage(), sys.used_memory(), sys.total_memory());
        }
        s.load1 = sysinfo::System::load_average().map(|l| l.one).unwrap_or(0.0);
    }
}

/// Count TCP states and aggregate remote peers.
fn tcp_sample(s: &mut Sample, entries: &[TcpEntry], procs: &[Option<PeerProc>]) -> Vec<Remote> {
    let mut remotes: HashMap<String, Remote> = HashMap::new();
    for (e, owner) in entries.iter().zip(procs) {
        match e.state {
            TcpState::Established => s.established += 1,
            TcpState::SynSent => s.syn_sent += 1,
            TcpState::SynRecv => s.syn_recv += 1,
            TcpState::TimeWait => s.time_wait += 1,
            TcpState::Listen => {
                s.listen += 1;
                continue;
            }
            TcpState::Other => s.other += 1,
        }
        if ["127.0.0.1", "::1", "0.0.0.0", "", "*", "::"].contains(&e.remote_ip.as_str()) {
            continue;
        }
        let r = remotes.entry(e.remote_ip.clone()).or_insert_with(|| Remote {
            public: is_public(&e.remote_ip),
            ip: e.remote_ip.clone(),
            ..Default::default()
        });
        r.count += 1;
        if let Some(o) = owner.as_ref().filter(|o| !r.procs.contains(o)) {
            r.procs.push(o.clone());
        }
        r.syn_recv += usize::from(e.state == TcpState::SynRecv);
        if !r.ports.contains(&e.remote_port) && r.ports.len() < 8 {
            r.ports.push(e.remote_port);
        }
        if e.local_port < 32768 && !r.local_ports.contains(&e.local_port) && r.local_ports.len() < 8 {
            r.local_ports.push(e.local_port);
        }
    }
    let mut v: Vec<Remote> = remotes.into_values().collect();
    v.sort_by(|a, b| b.count.cmp(&a.count).then(a.ip.cmp(&b.ip)));
    v
}
