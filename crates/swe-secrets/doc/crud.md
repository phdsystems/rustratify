# CRUD Operations

This document describes the Create, Read, Update, and Delete (CRUD) operations supported by the secrets management system.

## Overview

The secrets management system provides full CRUD support for managing secrets programmatically. All write operations (create, update, delete) are performed through writable providers, with changes persisted to the underlying storage.

### Supported Operations

- **Create**: Add a new secret (fails if already exists)
- **Read**: Retrieve an existing secret (covered in main documentation)
- **Update**: Modify an existing secret (fails if doesn't exist)
- **Set**: Create or update a secret (upsert operation)
- **Delete**: Remove an existing secret

## Provider Support

### Writable Providers

Only certain providers support write operations:

| Provider | Create | Update | Set | Delete | Notes |
|----------|--------|--------|-----|--------|-------|
| `DotEnvProvider` | Yes | Yes | Yes | Yes | Full CRUD with atomic writes |
| `EnvSecretProvider` | No | No | No | No | Read-only (environment variables) |
| Cloud Providers | No | No | No | No | Read-only (may be added in future) |

### Checking Write Support

You can check if your service has any writable providers:

```rust
use swe_secrets::{SecretServiceBuilder, SecretService};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secrets = SecretServiceBuilder::new()
        .with_dotenv_create(".env")
        .build()
        .await?;

    if secrets.supports_write() {
        println!("Write operations are supported!");
    }

    Ok(())
}
```

## API Reference

All CRUD methods are defined in the `SecretService` trait and accept flexible types that can be converted to `SecretKey` and `SecretValue` (like `&str`).

### Create

Creates a new secret. Returns an error if the secret already exists.

```rust
async fn create(
    &self,
    key: impl Into<SecretKey> + Send,
    value: impl Into<SecretValue> + Send,
) -> SecretsResult<SecretWriteResult>
```

**Behavior:**
- Checks if the key already exists in any provider
- Creates the secret in the first writable provider
- Returns `SecretsError::AlreadyExists` if the key exists
- Returns `SecretsError::NoWritableProviders` if no writable provider is configured

### Update

Updates an existing secret. Returns an error if the secret doesn't exist.

```rust
async fn update(
    &self,
    key: impl Into<SecretKey> + Send,
    value: impl Into<SecretValue> + Send,
) -> SecretsResult<SecretWriteResult>
```

**Behavior:**
- Checks if the key exists in any provider
- Updates the secret in the provider where it exists
- Returns `SecretsError::NotFound` if the key doesn't exist
- Returns `SecretsError::WriteNotSupported` if the provider is read-only

### Set

Creates or updates a secret (upsert operation). Always succeeds if a writable provider is available.

```rust
async fn set(
    &self,
    key: impl Into<SecretKey> + Send,
    value: impl Into<SecretValue> + Send,
) -> SecretsResult<SecretWriteResult>
```

**Behavior:**
- Creates the secret if it doesn't exist
- Updates the secret if it exists
- Uses the first writable provider for new secrets
- Returns the operation performed in `SecretWriteResult`

### Delete

Removes an existing secret. Returns an error if the secret doesn't exist.

```rust
async fn delete(
    &self,
    key: impl Into<SecretKey> + Send
) -> SecretsResult<SecretWriteResult>
```

**Behavior:**
- Checks if the key exists in any provider
- Deletes the secret from the provider where it exists
- Returns `SecretsError::NotFound` if the key doesn't exist
- Returns `SecretsError::WriteNotSupported` if the provider is read-only

### SecretWriteResult

All write operations return a `SecretWriteResult` containing:

```rust
pub struct SecretWriteResult {
    pub key: SecretKey,
    pub operation: CrudOperation,  // Create, Update, or Delete
    pub source: SecretSource,      // Where it was written
    pub timestamp: DateTime<Utc>,  // When it occurred
}
```

## Code Examples

### Basic CRUD Operations

```rust
use swe_secrets::{SecretServiceBuilder, SecretService, CrudOperation};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Build service with writable provider
    let secrets = SecretServiceBuilder::new()
        .with_dotenv_create(".env")
        .with_env()
        .build()
        .await?;

    // Create a new secret
    let result = secrets.create("API_KEY", "sk-1234567890").await?;
    assert_eq!(result.operation, CrudOperation::Create);
    println!("Created secret at: {}", result.source);

    // Read it back
    let secret = secrets.get("API_KEY").await?;
    println!("Secret value: {}", secret.value.expose());

    // Update the secret
    let result = secrets.update("API_KEY", "sk-0987654321").await?;
    assert_eq!(result.operation, CrudOperation::Update);

    // Delete the secret
    let result = secrets.delete("API_KEY").await?;
    assert_eq!(result.operation, CrudOperation::Delete);

    Ok(())
}
```

### Using Set (Upsert)

```rust
use swe_secrets::{SecretServiceBuilder, SecretService, CrudOperation};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secrets = SecretServiceBuilder::new()
        .with_dotenv_create(".env")
        .build()
        .await?;

    // Set will create if doesn't exist
    let result = secrets.set("DATABASE_URL", "postgres://localhost/db").await?;
    if result.operation == CrudOperation::Create {
        println!("Created new secret");
    }

    // Set again will update
    let result = secrets.set("DATABASE_URL", "postgres://prod/db").await?;
    if result.operation == CrudOperation::Update {
        println!("Updated existing secret");
    }

    Ok(())
}
```

### Working with Multiple .env Files

```rust
use swe_secrets::{SecretServiceBuilder, SecretService};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secrets = SecretServiceBuilder::new()
        .with_dotenv_create(".env.local")  // Highest priority (writable)
        .with_dotenv(".env")                // Fallback (read-only if exists)
        .with_env()                         // Environment variables
        .build()
        .await?;

    // Writes go to the first writable provider (.env.local)
    secrets.create("LOCAL_KEY", "local_value").await?;

    // Reads check all providers in priority order
    let secret = secrets.get("LOCAL_KEY").await?;
    println!("Found in: {}", secret.source);

    Ok(())
}
```

### Batch Operations

```rust
use swe_secrets::{SecretServiceBuilder, SecretService, SecretKey};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secrets = SecretServiceBuilder::new()
        .with_dotenv_create(".env")
        .build()
        .await?;

    // Create multiple secrets
    let keys_values = vec![
        ("API_KEY_1", "value1"),
        ("API_KEY_2", "value2"),
        ("API_KEY_3", "value3"),
    ];

    for (key, value) in keys_values {
        secrets.set(key, value).await?;
    }

    // Validate all exist
    let required: Vec<SecretKey> = vec![
        "API_KEY_1".into(),
        "API_KEY_2".into(),
        "API_KEY_3".into(),
    ];
    secrets.validate(&required).await?;

    println!("All secrets created and validated!");

    Ok(())
}
```

### Direct Provider Access

For advanced use cases, you can work directly with the `DotEnvProvider`:

```rust
use swe_secrets::{DotEnvProvider, SecretKey, SecretValue};
use secrets_spi::SecretProvider;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create or load .env file
    let provider = DotEnvProvider::new_or_create(".env")?;

    // CRUD operations
    provider.create(
        &SecretKey::new("DIRECT_KEY"),
        &SecretValue::new("direct_value")
    )?;

    provider.update(
        &SecretKey::new("DIRECT_KEY"),
        &SecretValue::new("updated_value")
    )?;

    provider.delete(&SecretKey::new("DIRECT_KEY"))?;

    Ok(())
}
```

## Error Handling

### Common Errors

All write operations return `SecretsResult<T>`, which can contain these errors:

```rust
use swe_secrets::{SecretServiceBuilder, SecretService, SecretsError};

#[tokio::main]
async fn main() {
    let secrets = SecretServiceBuilder::new()
        .with_dotenv_create(".env")
        .build()
        .await
        .unwrap();

    // Handle AlreadyExists error
    match secrets.create("EXISTING_KEY", "value").await {
        Ok(result) => println!("Created: {:?}", result),
        Err(SecretsError::AlreadyExists(msg)) => {
            println!("Secret already exists: {}", msg);
            // Use update or set instead
        }
        Err(e) => println!("Other error: {}", e),
    }

    // Handle NotFound error
    match secrets.update("MISSING_KEY", "value").await {
        Ok(result) => println!("Updated: {:?}", result),
        Err(SecretsError::NotFound(msg)) => {
            println!("Secret not found: {}", msg);
            // Use create or set instead
        }
        Err(e) => println!("Other error: {}", e),
    }

    // Handle NoWritableProviders error
    let readonly_secrets = SecretServiceBuilder::new()
        .with_env()  // Only read-only provider
        .build()
        .await
        .unwrap();

    match readonly_secrets.create("KEY", "value").await {
        Err(SecretsError::NoWritableProviders) => {
            println!("No writable providers configured!");
        }
        _ => {}
    }
}
```

### Error Types Reference

| Error | When It Occurs | How to Handle |
|-------|----------------|---------------|
| `AlreadyExists` | Creating a secret that exists | Use `update()` or `set()` instead |
| `NotFound` | Updating/deleting non-existent secret | Use `create()` or `set()` instead |
| `WriteNotSupported` | Provider is read-only | Check `supports_write()` first |
| `NoWritableProviders` | No writable providers configured | Add a writable provider |
| `PersistenceFailed` | Failed to write to storage | Check file permissions/disk space |

### Robust Error Handling Pattern

```rust
use swe_secrets::{SecretServiceBuilder, SecretService, SecretsError};

async fn ensure_secret(
    secrets: &impl SecretService,
    key: &str,
    value: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    match secrets.create(key, value).await {
        Ok(_) => Ok(()),
        Err(SecretsError::AlreadyExists(_)) => {
            // Already exists, update it
            secrets.update(key, value).await?;
            Ok(())
        }
        Err(e) => Err(e.into()),
    }
}

// Or more simply, use set():
async fn ensure_secret_simple(
    secrets: &impl SecretService,
    key: &str,
    value: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    secrets.set(key, value).await?;
    Ok(())
}
```

## Features

### Comment Preservation

The `DotEnvProvider` preserves comments and formatting in .env files:

```rust
use swe_secrets::DotEnvProvider;
use secrets_spi::SecretProvider;
use swe_secrets::{SecretKey, SecretValue};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Suppose .env contains:
    // # API Configuration
    // API_KEY=old_value
    // # Database settings
    // DB_URL=postgres://localhost

    let provider = DotEnvProvider::new(".env")?;

    // Update a value
    provider.update(
        &SecretKey::new("API_KEY"),
        &SecretValue::new("new_value")
    )?;

    // Result in .env:
    // # API Configuration
    // API_KEY=new_value
    // # Database settings
    // DB_URL=postgres://localhost
    //
    // Comments are preserved!

    Ok(())
}
```

**How it works:**
- The parser maintains a structured representation of the file
- Comments, empty lines, and formatting are preserved as `EnvLine` variants
- Write operations only modify the key-value pairs
- File structure is reconstructed when saving

### Atomic File Writes

The `DotEnvProvider` uses atomic writes to prevent data loss:

```rust
// When you call save(), the provider:
// 1. Writes to a temporary file (.env.tmp.{pid})
// 2. Syncs the temp file to disk
// 3. Atomically renames temp file to target file
// 4. Syncs parent directory

// This ensures:
// - No partial writes (even on crash/power loss)
// - No data corruption
// - Other processes never see partial updates
```

**Benefits:**
- **Crash safety**: Process crashes don't corrupt the file
- **Atomicity**: Readers never see partial updates
- **Reliability**: Safe even with concurrent writes from the same process

**Implementation:**

```rust
pub fn save(&self, path: impl AsRef<Path>) -> std::io::Result<()> {
    let path = path.as_ref();
    let content = self.to_string();

    // Create temp file in same directory
    let parent = path.parent().unwrap_or(Path::new("."));
    let temp_path = parent.join(format!(".env.tmp.{}", std::process::id()));

    // Write to temp file
    std::fs::write(&temp_path, &content)?;

    // Sync to ensure data is on disk
    let file = std::fs::File::open(&temp_path)?;
    file.sync_all()?;

    // Atomic rename
    std::fs::rename(&temp_path, path)?;

    // Sync parent directory (optional but safer)
    if let Ok(dir) = std::fs::File::open(parent) {
        let _ = dir.sync_all();
    }

    Ok(())
}
```

### Value Quoting

The provider automatically quotes values when necessary:

```rust
use swe_secrets::DotEnvProvider;
use secrets_spi::SecretProvider;
use swe_secrets::{SecretKey, SecretValue};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let provider = DotEnvProvider::new_or_create(".env")?;

    // Simple values (no quotes)
    provider.set(&SecretKey::new("SIMPLE"), &SecretValue::new("value123"))?;
    // Result: SIMPLE=value123

    // Values with spaces (quoted)
    provider.set(&SecretKey::new("SPACED"), &SecretValue::new("hello world"))?;
    // Result: SPACED="hello world"

    // Values with newlines (quoted and escaped)
    provider.set(&SecretKey::new("MULTILINE"), &SecretValue::new("line1\nline2"))?;
    // Result: MULTILINE="line1\nline2"

    // Values with special chars (quoted)
    provider.set(&SecretKey::new("SPECIAL"), &SecretValue::new("value#comment"))?;
    // Result: SPECIAL="value#comment"

    Ok(())
}
```

**Quoting rules:**
- Simple alphanumeric values: No quotes
- Values with spaces: Double quotes
- Values with newlines: Double quotes with `\n` escape
- Values with `#`: Double quotes (prevents inline comment parsing)
- Empty values: Double quotes

## Best Practices

### 1. Use Set for Idempotent Operations

When you want to ensure a secret has a specific value, use `set()`:

```rust
// Good: Idempotent
secrets.set("API_KEY", "new_value").await?;

// Avoid: Requires checking if exists first
if secrets.has("API_KEY").await {
    secrets.update("API_KEY", "new_value").await?;
} else {
    secrets.create("API_KEY", "new_value").await?;
}
```

### 2. Use Create for Strict Validation

When you want to ensure a secret is new, use `create()`:

```rust
// Ensures we're not accidentally overwriting an existing secret
secrets.create("NEW_API_KEY", "value").await?;
```

### 3. Check Write Support Early

```rust
let secrets = SecretServiceBuilder::new()
    .with_dotenv_create(".env")
    .build()
    .await?;

if !secrets.supports_write() {
    return Err("Write operations not supported".into());
}
```

### 4. Use with_dotenv_create for New Projects

```rust
// Creates .env if it doesn't exist
let secrets = SecretServiceBuilder::new()
    .with_dotenv_create(".env")  // Good for new projects
    .build()
    .await?;

// vs

let secrets = SecretServiceBuilder::new()
    .with_dotenv(".env")  // Skips if file doesn't exist
    .build()
    .await?;
```

### 5. Separate Local and Shared Configs

```rust
let secrets = SecretServiceBuilder::new()
    .with_dotenv_create(".env.local")  // Local overrides (gitignored)
    .with_dotenv(".env")                // Shared defaults (committed)
    .with_env()                         // Environment variables
    .build()
    .await?;

// Writes go to .env.local
// Reads check .env.local -> .env -> env vars
```

### 6. Handle Errors Appropriately

```rust
use swe_secrets::SecretsError;

match secrets.create("API_KEY", "value").await {
    Ok(result) => {
        println!("Created at: {}", result.source);
    }
    Err(SecretsError::AlreadyExists(_)) => {
        // Expected in some workflows
        println!("Secret already configured");
    }
    Err(e) => {
        // Unexpected errors should fail
        return Err(e.into());
    }
}
```

## Limitations

### 1. Single Writer Pattern

CRUD operations are safe within a single process but **not across multiple processes**:

```rust
// Safe: Single process
let secrets = create_service().await?;
secrets.set("KEY", "value1").await?;
secrets.set("KEY", "value2").await?;

// Unsafe: Multiple processes writing to same file
// Process A: secrets.set("KEY", "value1").await?;
// Process B: secrets.set("KEY", "value2").await?;
// Last write wins, but no corruption due to atomic writes
```

**Recommendation**: Use file locking if you need multi-process writes.

### 2. No Cloud Provider Writes

Currently, only `DotEnvProvider` supports writes. Cloud provider write support may be added in the future.

### 3. No Transactions

Operations are not transactional across multiple keys:

```rust
// If second operation fails, first is still committed
secrets.create("KEY1", "value1").await?;  // Committed
secrets.create("KEY2", "value2").await?;  // May fail, KEY1 remains
```

**Recommendation**: Use application-level transaction handling if needed.

## See Also

- [Main Documentation](../README.md) - Getting started and basic usage
- [API Documentation](https://docs.rs/swe-secrets) - Full API reference
- [Provider Documentation](providers.md) - Provider-specific details
