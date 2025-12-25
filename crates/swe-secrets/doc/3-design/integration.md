# swe-secrets Integration

> **TLDR:** swe-secrets integrates with the GUI via Tauri commands in the Secrets bounded context. The `secrets` view mode (available in Deployment phase) connects to backend commands that wrap the swe-secrets facade. A Zustand store manages frontend state and caching.

## Table of Contents
- [Overview](#overview)
- [Architecture](#architecture)
- [Backend Integration](#backend-integration)
- [Frontend Integration](#frontend-integration)
- [Phase-Perspective Mapping](#phase-perspective-mapping)
- [Security Considerations](#security-considerations)
- [Implementation Checklist](#implementation-checklist)

## Overview

The `swe-secrets` module provides unified secrets management following the SEA (Stratified Encapsulation Architecture) pattern. Integration with the GUI follows the established bounded context pattern used by other crates.

### Module Structure

```
crates/swe-secrets/
├── secrets-common/     # L1: Types (SecretKey, SecretValue, Secret)
├── secrets-spi/        # L2: SecretProvider trait (sync)
├── secrets-api/        # L3: SecretService trait (async)
├── secrets-core/       # L4: EnvSecretProvider, DotEnvProvider, DefaultSecretService
└── swe-secrets/        # L5: Facade (from_env, from_dotenv, SecretServiceBuilder)
```

## Architecture

```mermaid
flowchart TB
    subgraph Frontend["Frontend (React)"]
        UI[SecretsPage Components]
        Store[secretsStore.ts]
        UI --> Store
    end

    subgraph Backend["Backend (Tauri)"]
        Commands[secrets/mod.rs]
        Commands --> |invoke| Store
    end

    subgraph Core["swe-secrets Crate"]
        Facade[swe-secrets facade]
        Service[DefaultSecretService]
        Providers[EnvProvider / DotEnvProvider]
        Facade --> Service
        Service --> Providers
    end

    Commands --> Facade
```

### Data Flow

```mermaid
sequenceDiagram
    participant UI as SecretsPage
    participant Store as secretsStore
    participant Tauri as Tauri IPC
    participant Cmd as secrets commands
    participant Svc as SecretService

    UI->>Store: getSecret("OPENAI_API_KEY")
    Store->>Tauri: invoke("get_secret", {key})
    Tauri->>Cmd: get_secret(key)
    Cmd->>Svc: service.get(&SecretKey)
    Svc-->>Cmd: Result<Secret>
    Cmd-->>Tauri: SecretInfo (without value)
    Tauri-->>Store: SecretInfo
    Store-->>UI: Update state

    Note over UI,Svc: Value only exposed on explicit "reveal" action
```

## Backend Integration

### Bounded Context: Secrets

Add a new bounded context for secrets management:

```
gui/backend/src/commands/
├── mod.rs              # Add: pub mod secrets;
└── secrets/
    ├── mod.rs          # Command exports
    ├── queries.rs      # Read operations (get, has, list)
    ├── mutations.rs    # Write operations (future: set, delete)
    └── types.rs        # Serializable DTOs
```

### Cargo.toml Dependency

```toml
# gui/backend/Cargo.toml
[dependencies]
swe-secrets = { path = "../../crates/swe-secrets/swe-secrets" }
```

### Tauri Commands

```rust
// gui/backend/src/commands/secrets/mod.rs

pub mod queries;
pub mod types;

pub use queries::*;
pub use types::*;
```

```rust
// gui/backend/src/commands/secrets/types.rs

use serde::{Deserialize, Serialize};

/// Secret metadata (value intentionally excluded for security)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretInfo {
    pub key: String,
    pub source: String,
    pub exists: bool,
    pub expires_at: Option<String>,
}

/// Secret with revealed value (only returned on explicit reveal)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevealedSecret {
    pub key: String,
    pub value: String,
    pub source: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub valid: bool,
    pub missing: Vec<String>,
    pub present: Vec<String>,
}
```

```rust
// gui/backend/src/commands/secrets/queries.rs

use super::types::*;
use swe_secrets::{from_env, SecretKey, SecretService};
use tauri::State;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct SecretsState {
    service: Arc<RwLock<Option<swe_secrets::DefaultSecretService>>>,
}

impl SecretsState {
    pub fn new() -> Self {
        Self {
            service: Arc::new(RwLock::new(None)),
        }
    }

    async fn get_or_init(&self) -> swe_secrets::DefaultSecretService {
        let mut guard = self.service.write().await;
        if guard.is_none() {
            *guard = Some(from_env().await.expect("Failed to init secrets service"));
        }
        guard.clone().unwrap()
    }
}

/// Check if a secret exists (does not reveal value)
#[tauri::command]
pub async fn has_secret(
    state: State<'_, SecretsState>,
    key: String,
) -> Result<bool, String> {
    let service = state.get_or_init().await;
    let secret_key = SecretKey::new(&key);
    Ok(service.has(&secret_key).await)
}

/// Get secret metadata without revealing value
#[tauri::command]
pub async fn get_secret_info(
    state: State<'_, SecretsState>,
    key: String,
) -> Result<SecretInfo, String> {
    let service = state.get_or_init().await;
    let secret_key = SecretKey::new(&key);

    let exists = service.has(&secret_key).await;
    let source = if exists {
        service.get_opt(&secret_key).await
            .ok()
            .flatten()
            .map(|s| s.source.to_string())
            .unwrap_or_default()
    } else {
        String::new()
    };

    Ok(SecretInfo {
        key,
        source,
        exists,
        expires_at: None,
    })
}

/// Reveal secret value (requires explicit user action)
#[tauri::command]
pub async fn reveal_secret(
    state: State<'_, SecretsState>,
    key: String,
) -> Result<RevealedSecret, String> {
    let service = state.get_or_init().await;
    let secret_key = SecretKey::new(&key);

    let secret = service.get(&secret_key).await
        .map_err(|e| e.to_string())?;

    Ok(RevealedSecret {
        key,
        value: secret.value.expose().to_string(),
        source: secret.source.to_string(),
    })
}

/// Validate that required secrets exist
#[tauri::command]
pub async fn validate_secrets(
    state: State<'_, SecretsState>,
    keys: Vec<String>,
) -> Result<ValidationResult, String> {
    let service = state.get_or_init().await;

    let mut missing = Vec::new();
    let mut present = Vec::new();

    for key in keys {
        let secret_key = SecretKey::new(&key);
        if service.has(&secret_key).await {
            present.push(key);
        } else {
            missing.push(key);
        }
    }

    Ok(ValidationResult {
        valid: missing.is_empty(),
        missing,
        present,
    })
}

/// Well-known keys - consumers can use any key names they define
const KNOWN_KEYS: &[&str] = &[
    "OPENAI_API_KEY",
    "ANTHROPIC_API_KEY",
    "GEMINI_API_KEY",
    "VOYAGE_API_KEY",
    "COHERE_API_KEY",
    "DATABASE_URL",
];

/// List well-known secret keys and their status
#[tauri::command]
pub async fn list_known_secrets(
    state: State<'_, SecretsState>,
) -> Result<Vec<SecretInfo>, String> {
    let service = state.get_or_init().await;

    let mut results = Vec::new();
    for name in KNOWN_KEYS {
        let key = SecretKey::new(*name);
        let exists = service.has(&key).await;
        let source = if exists {
            service.get_opt(&key).await
                .ok()
                .flatten()
                .map(|s| s.source.to_string())
                .unwrap_or_default()
        } else {
            String::new()
        };

        results.push(SecretInfo {
            key: name.to_string(),
            source,
            exists,
            expires_at: None,
        });
    }

    Ok(results)
}
```

### Register Commands in main.rs

```rust
// gui/backend/src/main.rs

mod commands;

use commands::secrets::{SecretsState, has_secret, get_secret_info, reveal_secret, validate_secrets, list_known_secrets};

fn main() {
    tauri::Builder::default()
        .manage(SecretsState::new())
        .invoke_handler(tauri::generate_handler![
            // ... existing commands ...
            has_secret,
            get_secret_info,
            reveal_secret,
            validate_secrets,
            list_known_secrets,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

## Frontend Integration

### Zustand Store

```typescript
// gui/frontend/src/stores/secretsStore.ts

import { create } from 'zustand';
import { invoke } from '@tauri-apps/api/core';

interface SecretInfo {
  key: string;
  source: string;
  exists: boolean;
  expiresAt?: string;
}

interface RevealedSecret {
  key: string;
  value: string;
  source: string;
}

interface ValidationResult {
  valid: boolean;
  missing: string[];
  present: string[];
}

interface SecretsState {
  // State
  knownSecrets: SecretInfo[];
  revealedSecrets: Map<string, RevealedSecret>;
  isLoading: boolean;
  error: string | null;

  // Actions
  loadKnownSecrets: () => Promise<void>;
  hasSecret: (key: string) => Promise<boolean>;
  getSecretInfo: (key: string) => Promise<SecretInfo>;
  revealSecret: (key: string) => Promise<RevealedSecret>;
  hideSecret: (key: string) => void;
  validateSecrets: (keys: string[]) => Promise<ValidationResult>;
  clearError: () => void;
}

export const useSecretsStore = create<SecretsState>((set, get) => ({
  knownSecrets: [],
  revealedSecrets: new Map(),
  isLoading: false,
  error: null,

  loadKnownSecrets: async () => {
    set({ isLoading: true, error: null });
    try {
      const secrets = await invoke<SecretInfo[]>('list_known_secrets');
      set({ knownSecrets: secrets, isLoading: false });
    } catch (e) {
      set({ error: String(e), isLoading: false });
    }
  },

  hasSecret: async (key: string) => {
    try {
      return await invoke<boolean>('has_secret', { key });
    } catch {
      return false;
    }
  },

  getSecretInfo: async (key: string) => {
    return await invoke<SecretInfo>('get_secret_info', { key });
  },

  revealSecret: async (key: string) => {
    set({ isLoading: true, error: null });
    try {
      const revealed = await invoke<RevealedSecret>('reveal_secret', { key });
      const current = get().revealedSecrets;
      current.set(key, revealed);
      set({ revealedSecrets: new Map(current), isLoading: false });

      // Auto-clear after 30 seconds for security
      setTimeout(() => get().hideSecret(key), 30000);

      return revealed;
    } catch (e) {
      set({ error: String(e), isLoading: false });
      throw e;
    }
  },

  hideSecret: (key: string) => {
    const current = get().revealedSecrets;
    current.delete(key);
    set({ revealedSecrets: new Map(current) });
  },

  validateSecrets: async (keys: string[]) => {
    return await invoke<ValidationResult>('validate_secrets', { keys });
  },

  clearError: () => set({ error: null }),
}));
```

### Component Usage

```tsx
// gui/frontend/src/components/secrets/SecretBrowserPage.tsx (updated)

import { useEffect } from 'react';
import { useSecretsStore } from '../../stores/secretsStore';
import { Eye, EyeOff, Check, X, RefreshCw } from 'lucide-react';

export function SecretBrowserPage() {
  const {
    knownSecrets,
    revealedSecrets,
    isLoading,
    loadKnownSecrets,
    revealSecret,
    hideSecret,
  } = useSecretsStore();

  useEffect(() => {
    loadKnownSecrets();
  }, [loadKnownSecrets]);

  return (
    <div className="h-full flex flex-col bg-content-bg">
      <div className="px-6 py-4 border-b border-border bg-surface flex justify-between">
        <div>
          <h1 className="text-xl font-bold text-text">Secret Browser</h1>
          <p className="text-sm text-text-muted mt-1">
            Browse secrets from environment and .env files
          </p>
        </div>
        <button
          onClick={() => loadKnownSecrets()}
          className="p-2 hover:bg-surface-hover rounded"
          disabled={isLoading}
        >
          <RefreshCw size={16} className={isLoading ? 'animate-spin' : ''} />
        </button>
      </div>

      <div className="flex-1 overflow-auto p-6">
        <table className="w-full">
          <thead>
            <tr className="text-left text-text-muted text-sm">
              <th className="pb-2">Key</th>
              <th className="pb-2">Status</th>
              <th className="pb-2">Source</th>
              <th className="pb-2">Value</th>
            </tr>
          </thead>
          <tbody>
            {knownSecrets.map((secret) => (
              <tr key={secret.key} className="border-t border-border">
                <td className="py-3 font-mono text-sm">{secret.key}</td>
                <td className="py-3">
                  {secret.exists ? (
                    <Check size={16} className="text-green-500" />
                  ) : (
                    <X size={16} className="text-red-500" />
                  )}
                </td>
                <td className="py-3 text-text-muted text-sm">
                  {secret.source || '-'}
                </td>
                <td className="py-3">
                  {secret.exists && (
                    revealedSecrets.has(secret.key) ? (
                      <div className="flex items-center gap-2">
                        <code className="text-sm bg-surface px-2 py-1 rounded">
                          {revealedSecrets.get(secret.key)?.value}
                        </code>
                        <button
                          onClick={() => hideSecret(secret.key)}
                          className="p-1 hover:bg-surface-hover rounded"
                        >
                          <EyeOff size={14} />
                        </button>
                      </div>
                    ) : (
                      <button
                        onClick={() => revealSecret(secret.key)}
                        className="flex items-center gap-1 text-sm text-primary hover:underline"
                      >
                        <Eye size={14} />
                        Reveal
                      </button>
                    )
                  )}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  );
}
```

## Phase-Perspective Mapping

The `secrets` view mode is available in specific perspectives:

```typescript
// gui/frontend/src/config/perspectiveTools.ts

// Deployment Phase - Production
'sdlc-deploy-production': {
  viewModes: ['deployments', 'terminal', 'secrets', 'monitoring'],
  ideViews: [],
  defaultViewMode: 'deployments',
},

// Operations Phase - Configuration
'sdlc-ops-config': {
  viewModes: ['secrets', 'infrastructure', 'monitoring'],
  ideViews: [],
  defaultViewMode: 'secrets',
},
```

### When Secrets View is Available

| Phase | Perspective | Has Secrets View |
|-------|-------------|------------------|
| Implementation | CI/CD Pipeline | No |
| Testing | E2E Tests | No |
| Deployment | Production | Yes |
| Deployment | Staging | Yes |
| Operations | Configuration | Yes |
| Operations | Incidents | No |

## Security Considerations

### Value Protection

1. **Never log values** - `SecretValue` implements `Debug` as `***`
2. **Explicit reveal** - Values only returned via `reveal_secret` command
3. **Auto-clear** - Revealed values auto-hide after 30 seconds in frontend
4. **No persistence** - Revealed values never persisted to localStorage

### Audit Trail

Future enhancement: Log all `reveal_secret` calls with timestamp and user context.

```rust
// Future: Audit logging
#[tauri::command]
pub async fn reveal_secret(key: String) -> Result<RevealedSecret, String> {
    // Log audit event
    tracing::info!(
        event = "secret_revealed",
        key = %key,
        timestamp = %chrono::Utc::now(),
    );

    // ... existing logic
}
```

## Implementation Checklist

### Backend

- [ ] Create `gui/backend/src/commands/secrets/` directory
- [ ] Add `mod.rs` with command exports
- [ ] Add `types.rs` with DTOs
- [ ] Add `queries.rs` with Tauri commands
- [ ] Add `swe-secrets` to `gui/backend/Cargo.toml`
- [ ] Register `SecretsState` in `main.rs`
- [ ] Register commands in `invoke_handler`

### Frontend

- [ ] Create `gui/frontend/src/stores/secretsStore.ts`
- [ ] Update `SecretBrowserPage.tsx` to use store
- [ ] Update `SecretEditorPage.tsx` (if applicable)
- [ ] Add loading states and error handling
- [ ] Test with mock data in browser mode

### Testing

- [ ] Add integration tests for Tauri commands
- [ ] Add Playwright E2E tests for secrets UI
- [ ] Verify secrets view appears in correct perspectives

## Related Documents

- [Architecture](./architecture.md) - Bounded context overview
- [Workflow Navigation](./uxui/workflow-phase-perspective-switcher-navigation.md) - Phase/perspective system
- [Tauri Sequence](./tauri-sequence.md) - Command invocation patterns
