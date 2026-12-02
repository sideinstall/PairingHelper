# PairingHelper (retired)

> **Retired on 2026-12-02.** Sideinstall Web no longer speaks this helper's link (`SIWH`): it pairs through a Wisp relay with generic listen and UDP operations instead. Use [WISPProxy](https://github.com/sideinstall/WISPProxy):
>
> - Windows, Linux, macOS: `wispproxy --pairing` (or double-click it on Windows). `curl -fsSL https://sideinstall.github.io/relay.sh | sh` downloads and runs it; the old `helper.sh` address now does the same. Builds: [WISPProxy releases](https://github.com/sideinstall/WISPProxy/releases/latest).
> - iPad: the Swift relay, [`swift/wisp-relay.swift`](https://github.com/sideinstall/WISPProxy/tree/main/swift) in WISPProxy.
>
> In Sideinstall Web: Devices › Add an iPhone › Wireless Pair › Another Relay. What follows describes the helper as it was; its releases stay for reference.

The LAN helper that lets [Sideinstall Web](https://github.com/sideinstall/SideInstall) pair with an iPhone from Safari.

To pair, iOS's Settings › Privacy & Security › Developer Mode › "Pair with …" only lists a host announced over mDNS on the iPhone's own network, and the iPhone connects to that host. Safari can do neither. So a machine on the **same L2 network as the iPhone** (same Wi-Fi/LAN, where multicast reaches it) runs this helper. It announces what the page asks for and passes the iPhone's connection to and from the page. Pairing itself (keys, the code you type, SRP) runs in the page; the helper never sees the code or the keys.

## Run it

| System | How |
|---|---|
| Linux x86_64 or aarch64 (static; also a Linux VM with bridged networking, Android Termux, WSL1), macOS (universal) | `curl -fsSL https://sideinstall.github.io/helper.sh \| sh` downloads the build for this machine from the [latest release](https://github.com/sideinstall/PairingHelper/releases/latest) into `$TMPDIR` and runs it. Nothing to install. Options go after `sh -s --`, e.g. `\| sh -s -- --page-port 50892`. |
| Windows 10 and 11 (x64; ARM runs it emulated) | Download [`pair-helper-windows-x86_64.exe`](https://github.com/sideinstall/PairingHelper/releases/latest/download/pair-helper-windows-x86_64.exe) and double-click it. It's unsigned: if SmartScreen says "Windows protected your PC", click More info, then Run anyway. Allow it when Windows Firewall asks. Close the window to stop it. |
| A Mac, or an iPad with Swift Playgrounds | [`swift/pair-helper.swift`](swift/pair-helper.swift), one file, no packages. Mac: `curl -fsSLO https://sideinstall.github.io/pair-helper.swift && swift pair-helper.swift`. iPad: paste it into a new playground and run it (untested; it needs Local Network access). |

WSL2 doesn't work: its NAT hides it from the LAN.

It prints a QR code (Swift Playgrounds shows it as a picture). Scan it with the iPhone's camera: Sideinstall Web opens and connects to the helper. Then go to Settings › Privacy & Security › Developer Mode › "Pair with Sideinstall Web" and type the code the page shows. Each run makes a new QR code.

## Which site the QR code opens

The copy of Sideinstall Web the helper came from, wherever that's published. In order: `--site URL`; `$SIW_SITE`, which a site's `helper.sh` sets to that site; on Windows, the page the exe was downloaded from (the browser writes it in the file's Zone.Identifier as ReferrerUrl; a download straight from GitHub doesn't count); then https://sideinstall.github.io/. A site's copy of `pair-helper.swift` has that site written in (its `// published-site` line), as does its `helper.sh` (`# published-site`): SideInstall's `scripts/publish-site.sh` fills them in.

## How the page reaches it

- **WebRTC, from the QR code** (UDP 50891): straight over the LAN, no relay. The helper is an ICE-lite peer. Its offer (addresses, ICE ufrag and password, the SHA-256 of its DTLS certificate) is in the QR code as `rtc=<ufrag>.<password>.<fingerprint>`. The page builds the SDP from it, answers, and checks in; the answer never has to come back, because an ICE-lite peer only answers checks, and those are signed with its password. DTLS 1.2 runs with the helper as the server (ECDHE-ECDSA-AES128-GCM-SHA256), then SCTP with one pre-negotiated channel (id 0). [`src/rtc`](src/rtc) implements just that on RustCrypto; the Swift helper does the same with CryptoKit.
- **TCP, by address** (TCP 50891): the page types `IP:50891` or `[IPv6]:50891` and gets there through its own connection (a Wisp relay, or Tailscale with a subnet route to this network). An iPhone acting as a Tailscale exit node doesn't forward to its own LAN.

Either way, the same link runs on top:

```
page → helper  "SIWH" | 1 | interface IPv4 (4) | u16 len | announcement | u16 len | goodbye
helper → page  "SIWA" | u8 len | version       announcing
               "SIWD" | u8 len | iPhone's IP   then raw bytes both ways
               "SIWE" | u8 len | message       failed
```

The Rust helper listens on 50890 for the iPhone (or a free port when that one is taken) and writes its own announcement: the page's service name and TXT, with the IPv4 and up to two IPv6 addresses of the interface the page reached it through, and the port it really listens on. It leaves out link-local and deprecated IPv6 addresses and interfaces without multicast, and sends a goodbye when it stops. The Swift helper announces through the system's Bonjour on a port the system picks.

## Build and test

```bash
cargo test
```

```bash
sh scripts/build.sh
```

`scripts/build.sh` builds the release assets into `dist/`: Linux x86_64 and aarch64 (static musl, linked with rustup's rust-lld), Windows x86_64 (needs mingw-w64: `brew install mingw-w64`) and, on a Mac, a universal macOS binary. Local paths are remapped and symbols stripped. To try the installer against them: `SIW_HELPER_BASE=file://$PWD/dist sh install.sh --version`.

The tests include a run of the built binary through a whole session over TCP, and a WebRTC session against [str0m](https://github.com/algesten/str0m) playing the browser (not on Windows: str0m builds aws-lc). CI runs them on Linux, macOS and Windows (MSVC, and the GNU toolchain the release exe is built with). `--site URL` points the QR code at a development copy of the page, e.g. `--site http://localhost:5173/`.

Sideinstall Web's [docs/testing.md](https://github.com/sideinstall/SideInstall/blob/main/docs/testing.md) covers testing pairing end to end, with a fake iPhone.

## License

MIT. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) for what it includes from elsewhere.
