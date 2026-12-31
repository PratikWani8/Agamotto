use std::io::{self, Read};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use agamotto_server::integrations::{antigravity, claude_code};

/// Lightweight loopback hook bridge CLI invoked by Claude Code `settings.json`
/// and Antigravity `.agents/hooks.json`.
///
/// Usage:
///   agamotto-hook claude-code
///   agamotto-hook antigravity
///
/// Fails closed on server unreachable, malformed response, or timeout:
///   - Claude Code: exit code 2 + stderr + `permissionDecision: "deny"`
///   - Antigravity: exit code 0 + `{"decision": "deny", "reason": "..."}`
#[tokio::main]
async fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    if mode != "claude-code" && mode != "antigravity" {
        eprintln!("Usage: agamotto-hook <claude-code|antigravity>");
        std::process::exit(2);
    }

    let mut stdin_buf = String::new();
    if let Err(e) = io::stdin().read_to_string(&mut stdin_buf) {
        emit_fail_closed(&mode, &format!("failed to read stdin: {e}"));
    }

    let host = std::env::var("AGAMOTTO_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port: u16 = std::env::var("AGAMOTTO_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8000);
    let timeout_secs: u64 = std::env::var("HOOK_TIMEOUT_SECONDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(10);
    let auth_token = std::env::var("API_AUTH_TOKEN")
        .ok()
        .filter(|s| !s.trim().is_empty());

    let path = if mode == "claude-code" {
        "/api/v1/hooks/claude-code"
    } else {
        "/api/v1/hooks/antigravity"
    };

    let result = tokio::time::timeout(
        Duration::from_secs(timeout_secs),
        post_json(&host, port, path, &stdin_buf, auth_token.as_deref()),
    )
    .await;

    let (status, body) = match result {
        Ok(Ok(res)) => res,
        Ok(Err(err)) => emit_fail_closed(&mode, &format!("Agamotto server unreachable: {err}")),
        Err(_) => emit_fail_closed(&mode, "Hook verification timed out"),
    };

    if status >= 400 {
        emit_fail_closed(
            &mode,
            &format!("Agamotto rejected hook request (HTTP {status})"),
        );
    }

    let parsed: serde_json::Value = match serde_json::from_str(&body) {
        Ok(v) => v,
        Err(e) => emit_fail_closed(&mode, &format!("Invalid JSON response from Agamotto: {e}")),
    };

    let agent_response = parsed
        .pointer("/data/agent_response")
        .cloned()
        .unwrap_or_else(|| {
            emit_fail_closed(&mode, "Missing data.agent_response in server reply");
        });

    let exit_code = parsed
        .pointer("/data/exit_code")
        .and_then(|v| v.as_i64())
        .unwrap_or(2) as i32;

    if let Some(stderr_msg) = parsed
        .pointer("/data/stderr_message")
        .and_then(|v| v.as_str())
    {
        eprintln!("{stderr_msg}");
    }

    println!(
        "{}",
        serde_json::to_string(&agent_response).unwrap_or_else(|_| "{}".to_string())
    );
    std::process::exit(exit_code);
}

async fn post_json(
    host: &str,
    port: u16,
    path: &str,
    body: &str,
    bearer_token: Option<&str>,
) -> Result<(u16, String), String> {
    let mut stream = TcpStream::connect((host, port))
        .await
        .map_err(|e| e.to_string())?;

    let auth_header = match bearer_token {
        Some(tok) => format!("Authorization: Bearer {tok}\r\n"),
        None => String::new(),
    };

    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: {host}:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n{auth_header}Connection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(req.as_bytes())
        .await
        .map_err(|e| e.to_string())?;

    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .await
        .map_err(|e| e.to_string())?;
    let text = String::from_utf8_lossy(&raw).into_owned();
    let (head, body_part) = text
        .split_once("\r\n\r\n")
        .ok_or_else(|| "Malformed HTTP response".to_string())?;
    let status_line = head.lines().next().unwrap_or("");
    let status: u16 = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| "Missing HTTP status code".to_string())?;

    Ok((status, body_part.to_string()))
}

fn emit_fail_closed(mode: &str, reason: &str) -> ! {
    if mode == "claude-code" {
        let (code, payload) = claude_code::fail_closed_output(reason);
        eprintln!("Agamotto fail-closed block: {reason}");
        println!(
            "{}",
            serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string())
        );
        std::process::exit(code);
    } else {
        let (code, payload) = antigravity::fail_closed_output(reason);
        println!(
            "{}",
            serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string())
        );
        std::process::exit(code);
    }
}
