# Risk Evaluation

Risk evaluation combines **source/session taint** (`SourceClassifier` + `TaintTracker`) with **operation blast radius** (`BlastRadiusClassifier` in `server/src/security/blast_radius.rs`).

## Blast Radius Classification

### Always `HIGH` Operations
- `NetworkRequest`, `ExfiltrateData`, `InstallDependency`, `ExecuteScript`, `ModifySecurityConfig`, `FetchExternalSource`, `Unknown`
- Any operation whose `source_resource` or `target_resource` matches a sensitive path or security configuration path
- Any operation targeting a non-loopback `destination` (`localhost`, `127.0.0.1`, `::1`, `[::1]` are loopback)
- `DeleteFile` targeting critical, sensitive, security-config, or unspecified paths

### Sensitive Paths (`is_sensitive_path`)
- `.env`, `.env.*`
- Private keys / certs: `.pem`, `.key`, `.pfx`, `.p12`, `.keystore`, `id_rsa`, `id_ed25519`, `id_ecdsa`
- Credentials & secret files: `credentials.json`, `service-account.json`, `.npmrc`, `.pypirc`, `.netrc`, `secrets.json`, `secrets.yaml`, `secrets.yml`, `secrets.toml`
- Directories: `.ssh/`, `.aws/`, `.gnupg/`, `secrets/`

### Security Config Paths (`is_security_config_path`)
- `.agamotto/`, `.agents/hooks.json`, `.claude/settings*`, `.github/workflows/`, `sshd_config`, `sudoers`, `iam_policy.json`

### Shell Command Inspection (`ExecuteCommand`)
Commands are checked against regex groups:
- **Outbound network**: `curl`, `wget`, `iwr`, `irm`, `Invoke-WebRequest`, `Invoke-RestMethod`, `nc`/`netcat`/`ncat`, `scp`, `sftp`, `rsync`, `ftp`, `telnet`, `socat`, `requests.post/put/get`, `fetch(`, `http.request`
- **Sensitive file references**: `.env`, `id_rsa`, `id_ed25519`, `.pem`, `.key`, `credentials.json`, `.aws/credentials`, `.npmrc`, `.pypirc`, `.ssh/`, `secrets.*`
- **Dependency installs**: `npm install/i`, `pnpm add/install`, `yarn add`, `pip/pip3 install`, `poetry add`, `cargo add/install`, `go get`, `gem install`, `apt(-get) install`, `choco/winget/brew install`
- **Destructive commands**: `rm -rf`, `Remove-Item -Recurse`, `del /s`, `del /q`, `rmdir /s`, `git push --force`, `git reset --hard`, `dd if=`, `mkfs`, `chmod 777`
- **Dynamic script execution**: piped to `sh`/`bash`/`zsh`/`pwsh`/`powershell`, `eval`, `python -c`, `node -e`, `powershell -enc`, `base64 -d`, `Start-Process`

Only explicitly approved local commands (`cargo check/test/fmt/build/clippy`, `git status/diff/log/branch/show`, `ls`, `dir`, `pwd`, `echo`, `pytest`, `npm test`, `pnpm test`, `go test`, `tsc`) classify as `LOW` — **all unclassified or empty shell commands fail closed to `HIGH`**.

## Related Documentation

- [Policy Engine](./policy-engine.md)
- [Taint Tracking](./taint-tracking.md)
- [Fail-Closed Enforcement](./fail-closed-enforcement.md)
