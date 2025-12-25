# Secrets Module Setup Guide

## Overview

The `swe-secrets` module provides secure secret storage using the operating system's native keychain. This guide covers platform-specific setup requirements.

## Platform Support

| Platform | Backend | Feature Flag | Requirements |
|----------|---------|--------------|--------------|
| macOS | Keychain Services | `keychain-apple` | None (built-in) |
| Windows | Credential Manager | `keychain-windows` | None (built-in) |
| Linux (Desktop) | D-Bus Secret Service | `keychain-linux` | D-Bus + Secret Service daemon |
| Linux (Headless) | Kernel keyutils | `keychain-linux-native` | None (kernel 2.6+) |

## macOS Setup

No setup required. Keychain Services is built into macOS.

```rust
use swe_secrets::from_keychain;

let secrets = from_keychain().await?;
secrets.set("API_KEY", "sk-...").await?;
```

## Windows Setup

No setup required. Credential Manager is built into Windows.

```rust
use swe_secrets::from_keychain;

let secrets = from_keychain().await?;
secrets.set("API_KEY", "sk-...").await?;
```

## Linux Desktop Setup

Linux desktop environments (GNOME, KDE, etc.) typically have a secret service running.

### Requirements

1. **D-Bus session bus** - Usually started automatically with desktop session
2. **Secret Service daemon** - One of:
   - `gnome-keyring-daemon` (GNOME)
   - `kwalletd5` / `kwalletd6` (KDE)
   - Any freedesktop.org Secret Service implementation

### Verify Setup

```bash
# Check D-Bus session
echo $DBUS_SESSION_BUS_ADDRESS

# Check for running secret service
pgrep -la gnome-keyring || pgrep -la kwalletd
```

### Install Secret Service (Ubuntu/Debian)

```bash
# GNOME Keyring
sudo apt install gnome-keyring libsecret-1-dev

# Or KDE Wallet
sudo apt install kwalletd5
```

### Install Secret Service (Fedora/RHEL)

```bash
# GNOME Keyring
sudo dnf install gnome-keyring libsecret-devel

# Or KDE Wallet
sudo dnf install kwalletd5
```

### Install Secret Service (Arch)

```bash
# GNOME Keyring
sudo pacman -S gnome-keyring libsecret

# Or KDE Wallet
sudo pacman -S kwallet
```

## Linux Headless Setup (Servers, CI, WSL)

For headless environments without a desktop session, you have two options:

### Option 1: Use Kernel Keyutils (Recommended for Headless)

Use the `keychain-linux-native` feature which uses Linux kernel keyutils instead of D-Bus:

```toml
# Cargo.toml
[dependencies]
swe-secrets = { version = "0.1", default-features = false, features = ["keychain-linux-native", "env"] }
```

**Pros:**
- No D-Bus required
- Works on any Linux 2.6+ kernel
- Simpler setup

**Cons:**
- Secrets tied to kernel session (cleared on reboot by default)
- Less integration with desktop tools

### Option 2: Start D-Bus Manually

If you need full Secret Service compatibility:

```bash
# Start D-Bus session
eval $(dbus-launch --sh-syntax)

# Start GNOME Keyring daemon
gnome-keyring-daemon --start --components=secrets

# Now run your application
cargo run
```

For systemd services:

```ini
# /etc/systemd/system/myapp.service
[Service]
Type=simple
Environment="DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/%U/bus"
ExecStartPre=/usr/bin/gnome-keyring-daemon --start --components=secrets
ExecStart=/path/to/myapp
```

## WSL (Windows Subsystem for Linux)

WSL typically doesn't have D-Bus or a secret service running.

### Option 1: Use Linux Native Keyutils

```toml
swe-secrets = { features = ["keychain-linux-native"] }
```

### Option 2: Start D-Bus in WSL

```bash
# Install dependencies
sudo apt install dbus gnome-keyring

# Start D-Bus
sudo service dbus start

# Start keyring daemon
dbus-run-session -- gnome-keyring-daemon --start --components=secrets &

# Run your app
dbus-run-session -- cargo run
```

### Option 3: Fall Back to Environment Variables

```rust
use swe_secrets::SecretServiceBuilder;

let secrets = SecretServiceBuilder::new()
    .with_keychain()  // Try keychain first
    .with_env()       // Fall back to env vars
    .build()
    .await?;
```

## CI/CD Environments

For CI environments (GitHub Actions, GitLab CI, etc.), use environment variables or the native keyutils:

```yaml
# GitHub Actions example
jobs:
  test:
    runs-on: ubuntu-latest
    env:
      OPENAI_API_KEY: ${{ secrets.OPENAI_API_KEY }}
    steps:
      - uses: actions/checkout@v4
      - run: cargo test
```

Or configure the test to skip keychain tests:

```rust
// Tests automatically skip when keychain is unavailable
#[test]
fn test_with_keychain() {
    if !keychain_available() {
        eprintln!("SKIPPED: Keychain not available");
        return;
    }
    // ... test code
}
```

## Troubleshooting

### Error: "Unable to autolaunch a dbus-daemon without a $DISPLAY"

**Cause:** No D-Bus session available (headless environment)

**Solutions:**
1. Use `keychain-linux-native` feature
2. Start D-Bus manually (see above)
3. Fall back to environment variables

### Error: "No keyring daemon found"

**Cause:** Secret service not running

**Solutions:**
1. Start gnome-keyring-daemon: `gnome-keyring-daemon --start --components=secrets`
2. Install a secret service (see platform-specific instructions above)

### Error: "Failed to unlock keyring"

**Cause:** Keyring is locked and requires password

**Solutions:**
1. Unlock via GUI (GNOME Keyring, KDE Wallet)
2. Use PAM integration to auto-unlock on login
3. For headless, use `keychain-linux-native` instead

### Tests Skip with "Keychain not available"

This is expected in headless environments. The tests skip gracefully and count as passed. To run actual keychain tests:

1. Run in a desktop session, OR
2. Start D-Bus + secret service manually

## Feature Flag Reference

```toml
[dependencies]
# All platforms (default)
swe-secrets = { version = "0.1" }

# macOS only
swe-secrets = { version = "0.1", default-features = false, features = ["keychain-apple", "env"] }

# Windows only
swe-secrets = { version = "0.1", default-features = false, features = ["keychain-windows", "env"] }

# Linux with D-Bus
swe-secrets = { version = "0.1", default-features = false, features = ["keychain-linux", "env"] }

# Linux headless (kernel keyutils)
swe-secrets = { version = "0.1", default-features = false, features = ["keychain-linux-native", "env"] }

# Environment variables only (no keychain)
swe-secrets = { version = "0.1", default-features = false, features = ["env"] }
```

## HashiCorp Vault / OpenBao Setup

The `vault` feature enables integration with HashiCorp Vault or OpenBao (the open-source fork).

### Configuration

Set these environment variables:

```bash
export VAULT_ADDR="http://127.0.0.1:8200"
export VAULT_TOKEN="hvs.your-token-here"
```

### Quick Development Setup with Docker

**HashiCorp Vault (dev mode):**

```bash
docker run --cap-add=IPC_LOCK -d --name vault -p 8200:8200 \
  -e VAULT_DEV_ROOT_TOKEN_ID=dev-token \
  hashicorp/vault:latest

# Set environment
export VAULT_ADDR="http://127.0.0.1:8200"
export VAULT_TOKEN="dev-token"
```

**OpenBao (dev mode):**

```bash
docker run --cap-add=IPC_LOCK -d --name openbao -p 8200:8200 \
  -e BAO_DEV_ROOT_TOKEN_ID=dev-token \
  ghcr.io/openbao/openbao:latest server -dev

# Set environment
export VAULT_ADDR="http://127.0.0.1:8200"
export VAULT_TOKEN="dev-token"
```

### Usage

```rust
use swe_secrets::{from_vault, SecretService};

#[tokio::main]
async fn main() -> swe_secrets::SecretsResult<()> {
    // Load from environment variables
    let secrets = from_vault().await?;

    // Store a secret
    secrets.set("API_KEY", "sk-...").await?;

    // Retrieve it
    let key = secrets.get("API_KEY").await?;
    println!("Got secret from: {}", key.source);

    Ok(())
}
```

### Builder Pattern

```rust
use swe_secrets::SecretServiceBuilder;

let secrets = SecretServiceBuilder::new()
    .with_vault_config("http://vault.internal:8200", "hvs.token")
    .with_env()  // fallback to env vars
    .build()
    .await?;
```

### Feature Flags

```toml
# Enable Vault support
swe-secrets = { version = "0.1", features = ["vault"] }

# Or with all providers
swe-secrets = { version = "0.1", features = ["vault", "keychain", "dotenv"] }
```

### License Considerations

| Product | License | Notes |
|---------|---------|-------|
| HashiCorp Vault ≤1.14 | MPL 2.0 | Open source |
| HashiCorp Vault ≥1.15 | BSL 1.1 | Source available, allows internal use |
| OpenBao | MPL 2.0 | Community fork, fully open source |

The `vaultrs` crate works with both HashiCorp Vault and OpenBao as they share the same API.

See [IBM HashiCorp Acquisition](/doc/news/2024-04-hashicorp-ibm-acquisition.md) for more context.

## See Also

- [Backlog](./backlog.md) - Planned features
- [keyring crate docs](https://docs.rs/keyring/3/keyring/) - Underlying library
- [vaultrs crate docs](https://docs.rs/vaultrs/) - Vault client library
- [OpenBao Project](https://openbao.org/) - Open source Vault fork
- [freedesktop.org Secret Service](https://specifications.freedesktop.org/secret-service/) - D-Bus API spec
