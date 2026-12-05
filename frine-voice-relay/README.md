# frine-voice-relay

Tiny UDP relay for Frine Client's voice chat. It only forwards packets: no audio is decoded or stored.

```bash
cargo build --release
./target/release/frine-voice-relay 0.0.0.0:24470
```
Open **UDP 24470** in your firewall/router. Players enter `your.host:24470` in the in-game Voice chat screen,
or the launcher passes it to the game from Settings -> Voice relay.

Limits of v0.1.0: audio is not encrypted, and the relay cannot verify that a player really is who they claim.
Use it for friends and servers you trust.
