# Installation

## 1. Clone the Repository

```bash
git clone https://github.com/PratikWani8/Agamotto.git
cd Agamotto
```

## 2. Backend Setup (`server/`)

```bash
cd server
cp .env.example .env
cargo build --bin agamotto-server --bin agamotto-hook
```

### Windows PowerShell Note

If `git`'s `link.exe` shadows MSVC `link.exe` on your `PATH`, invoke Cargo from a Visual Studio Developer shell:

```cmd
"C:\Program Files\Microsoft Visual Studio\18\Community\VC\Auxiliary\Build\vcvars64.bat" >nul && cd /d server && cargo build --bin agamotto-server --bin agamotto-hook
```

To build the release hook bridge binary for Claude Code / Antigravity:

```bash
cargo build --release --bin agamotto-hook
```

Binary output path:
- Windows: `server/target/release/agamotto-hook.exe`
- Unix: `server/target/release/agamotto-hook`

## 3. Frontend Setup (`client/`)

```bash
cd ../client
cp .env.example .env
npm install
```

## Related Documentation

- [Local Development](./local-development.md)
- [Environment Configuration](./environment-configuration.md)
- [Hook Bridge](../05-integrations/hook-bridge.md)
