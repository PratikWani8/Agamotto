# Prerequisites

Verify the following tools before installing Agamotto:

| Tool | Requirement | Purpose |
|---|---|---|
| **Rust (stable)** | Edition 2021 (`rustc` + `cargo`) | Builds `agamotto-server` and `agamotto-hook` |
| **C/C++ Build Tools (Windows)** | Visual Studio Build Tools / MSVC (`vcvars64.bat`) | Required for linking Rust binaries on Windows (note: Git's `link.exe` must not shadow MSVC's `link.exe`) |
| **Node.js & npm** | Node 18+ (20+ recommended) | Runs Vite dev server, Vitest, TypeScript, and production builds |
| **Git** | Any recent version | Cloning and branch management |
| **MongoDB Atlas (optional)** | M0 or higher | Only needed if you want cloud metadata mirroring; local enforcement works offline |
| **Browser with WebGPU (optional)** | Chromium / modern browser | Optional for landing page `AeroShards` background (falls back to Canvas 2D automatically) |

> [!TIP]
> Agamotto uses pure-Rust `webauthn-rs` v0.6, so **no OpenSSL SDK** is required to compile on Windows or Unix.

## Related Documentation

- [Installation](./installation.md)
- [Local Development](./local-development.md)
- [Environment Configuration](./environment-configuration.md)
