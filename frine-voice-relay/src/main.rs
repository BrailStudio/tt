//! Frine voice relay. Forwards voice packets between players on the same server, in the same
//! dimension and within range. It never decodes audio. Run it on any machine with a public UDP port:
//!
//!     frine-voice-relay 0.0.0.0:24470
//!
//! Packet layout (big endian) is documented in frine-client/.../voice/VoiceChat.java.
use std::collections::HashMap;
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use tokio::net::UdpSocket;

const HEADER: usize = 45;
const RANGE: f32 = 48.0;
const PEER_TTL: Duration = Duration::from_secs(10);
const MAX_PACKET: usize = 1200;

struct Peer {
    addr: SocketAddr,
    pos: [f32; 3],
    dim: i32,
    seen: Instant,
}

type Room = HashMap<[u8; 16], Peer>;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let bind = std::env::args().nth(1).unwrap_or_else(|| "0.0.0.0:24470".to_string());
    let sock = UdpSocket::bind(&bind).await?;
    eprintln!("frine-voice-relay listening on {bind}");

    let mut rooms: HashMap<[u8; 8], Room> = HashMap::new();
    let mut buf = [0u8; 2048];
    let mut sweep = tokio::time::interval(Duration::from_secs(5));

    loop {
        tokio::select! {
            _ = sweep.tick() => {
                let now = Instant::now();
                for room in rooms.values_mut() {
                    room.retain(|_, p| now.duration_since(p.seen) < PEER_TTL);
                }
                rooms.retain(|_, r| !r.is_empty());
            }
            got = sock.recv_from(&mut buf) => {
                let Ok((len, from)) = got else { continue };
                if len < HEADER || len > MAX_PACKET || &buf[0..2] != b"FV" { continue; }
                let kind = buf[2];
                let room_id: [u8; 8] = buf[3..11].try_into().unwrap();
                let uuid: [u8; 16] = buf[11..27].try_into().unwrap();
                let f = |i: usize| f32::from_be_bytes(buf[i..i + 4].try_into().unwrap());
                let pos = [f(29), f(33), f(37)];
                let dim = i32::from_be_bytes(buf[41..45].try_into().unwrap());
                if pos.iter().any(|v| !v.is_finite()) { continue; }

                let now = Instant::now();
                let room = rooms.entry(room_id).or_default();

                if kind == 3 {
                    if room.get(&uuid).map(|p| p.addr == from).unwrap_or(false) { room.remove(&uuid); }
                    continue;
                }
                // first address to claim a player id keeps it until it goes quiet
                match room.get_mut(&uuid) {
                    Some(p) if p.addr != from && now.duration_since(p.seen) < PEER_TTL => continue,
                    Some(p) => { p.addr = from; p.pos = pos; p.dim = dim; p.seen = now; }
                    None => { room.insert(uuid, Peer { addr: from, pos, dim, seen: now }); }
                }

                if kind == 1 {
                    let packet = &buf[..len];
                    for (id, peer) in room.iter() {
                        if *id == uuid || peer.dim != dim || now.duration_since(peer.seen) >= PEER_TTL { continue; }
                        let d = ((peer.pos[0] - pos[0]).powi(2) + (peer.pos[1] - pos[1]).powi(2) + (peer.pos[2] - pos[2]).powi(2)).sqrt();
                        if d <= RANGE { let _ = sock.send_to(packet, peer.addr).await; }
                    }
                }
            }
        }
    }
}
