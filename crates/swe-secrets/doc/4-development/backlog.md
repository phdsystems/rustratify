# Development Backlog

Planned features and enhancements for future implementation.

---

## swe-secrets

### OS Keychain Provider

**Status:** ✅ Completed
**Priority:** High

Secure local secret storage using the operating system's native credential store:

- [x] **macOS**: Keychain Services (`keychain-apple` feature)
- [x] **Windows**: Credential Manager (`keychain-windows` feature)
- [x] **Linux**: Secret Service via D-Bus (`keychain-linux` feature)
  - GNOME Keyring
  - KWallet
  - Any freedesktop.org Secret Service implementation

**Feature Flags:**

| Feature | Platform | Backend |
|---------|----------|---------|
| `keychain` | All | Enables all platform backends |
| `keychain-apple` | macOS/iOS | Keychain Services |
| `keychain-windows` | Windows | Credential Manager |
| `keychain-linux` | Linux/BSD | D-Bus Secret Service |
| `keychain-linux-native` | Linux | Kernel keyutils (no D-Bus) |

**Usage:**
```rust
use swe_secrets::{from_keychain, SecretService};

let secrets = from_keychain().await?;

// Store securely (encrypted at rest)
secrets.set("OPENAI_API_KEY", "sk-...").await?;

// Retrieve later
let key = secrets.get("OPENAI_API_KEY").await?;
```

**Platform Requirements:**

| Platform | Requirement |
|----------|-------------|
| macOS | None (built-in) |
| Windows | None (built-in) |
| Linux | D-Bus + Secret Service daemon (gnome-keyring-daemon, kwalletd, etc.) |

**Why use keychain instead of .env?**
- Encrypted at rest (not plain text files)
- Protected by OS authentication
- No accidental commits to git
- Cross-application isolation via service names

---

### Cloud Secret Providers

**Status:** Ready for implementation
**Priority:** Medium
**Depends on:** swe-secrets core (completed)

Add support for cloud-native secret managers:

- [ ] **AWS Secrets Manager** (`secrets-aws`)
  - Feature flag: `aws`
  - Dependencies: `aws-sdk-secretsmanager`, `aws-config`
  - Auto-configure from environment (`AWS_REGION`, `AWS_ACCESS_KEY_ID`)

- [ ] **GCP Secret Manager** (`secrets-gcp`)
  - Feature flag: `gcp`
  - Dependencies: `google-cloud-secretmanager`
  - Auto-configure from `GOOGLE_APPLICATION_CREDENTIALS`

- [ ] **Azure Key Vault** (`secrets-azure`)
  - Feature flag: `azure`
  - Dependencies: `azure_security_keyvault`
  - Auto-configure from `AZURE_TENANT_ID`, `AZURE_CLIENT_ID`

- [x] **HashiCorp Vault / OpenBao** (`secrets-vault`)
  - Feature flag: `vault`
  - Dependencies: `vaultrs`
  - Auto-configure from `VAULT_ADDR`, `VAULT_TOKEN`
  - Supports both HashiCorp Vault (BSL 1.1) and OpenBao (MPL 2.0)

#### Implementation Notes

Each provider should:
1. Implement `SecretProvider` trait from `secrets-spi`
2. Support lazy initialization and caching
3. Handle credential rotation gracefully
4. Log access for audit trails

#### Related Files

- `crates/swe-secrets/secrets-core/src/providers/` - Add new provider modules
- `doc/3-design/integration.md` - Architecture reference
