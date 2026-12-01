# Third-party notices

The pairing helper is MIT licensed (see [LICENSE](LICENSE)).

| Where | From | License | What |
|---|---|---|---|
| `src/dns.rs` | [barismd/BariStore](https://github.com/barismd/BariStore) `src/mdns.rs` (through Sideinstall Web's `crates/siw-engine/src/mdns.rs`) | MIT | The pairable host's mDNS announcement layout (PTR, SRV, TXT and address records in one response, cache-flush bits) |

The release binaries contain socket2, qrcodegen, ctrlc, bitflags and cfg-if
(MIT, or MIT / Apache-2.0); for the WebRTC link, RustCrypto's p256, ecdsa,
elliptic-curve, aes-gcm, sha1, sha2, hmac and the crates they use
(MIT / Apache-2.0), subtle (BSD-3-Clause), rand_core and getrandom
(MIT / Apache-2.0); libc and nix on Linux and macOS, plus block2, dispatch2
and objc2 on macOS (MIT; dispatch2 also Zlib); windows-sys on Windows
(MIT / Apache-2.0). The Linux builds link musl libc statically (MIT). The
Windows build links MinGW-w64's startup code (ZPL 2.1 and other permissive
licenses) and libgcc (GPL with the GCC Runtime Library Exception)
statically, and uses the system's Universal CRT.

The tests also use [str0m](https://github.com/algesten/str0m) (MIT /
Apache-2.0) as a browser stand-in; it isn't in the binaries.

## BariStore

```
MIT License

Copyright (c) 2026 BariStore contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
