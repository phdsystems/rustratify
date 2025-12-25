# DQL Deployment Guide

## Release Process

### Version Numbering

DQL follows semantic versioning (SemVer):

- **MAJOR**: Breaking API changes
- **MINOR**: New features, backward compatible
- **PATCH**: Bug fixes, backward compatible

### Pre-Release Checklist

1. **Update version** in `dql/Cargo.toml`
2. **Run full test suite**:
   ```bash
   cargo test -p dql
   ```
3. **Check formatting**:
   ```bash
   cargo fmt --check -p dql
   ```
4. **Run clippy**:
   ```bash
   cargo clippy -p dql -- -D warnings
   ```
5. **Update CHANGELOG.md**
6. **Update documentation** if needed

### Building Release

```bash
# Build release binary
cargo build --release -p dql

# Location of binary
ls -la target/release/libdql*
```

### Publishing to crates.io

```bash
# Dry run first
cargo publish -p dql --dry-run

# Publish
cargo publish -p dql
```

## Dependencies

### Runtime Dependencies

- **Docker CLI** (docker) - Must be in PATH
- **Docker Compose** (docker compose) - For compose operations

### Build Dependencies

All build dependencies are managed through Cargo.toml.

## Configuration

### Environment Variables

| Variable | Description | Default |
|----------|-------------|---------|
| `DOCKER_HOST` | Docker daemon socket | `unix:///var/run/docker.sock` |
| `DOCKER_CONFIG` | Docker config directory | `~/.docker` |
| `COMPOSE_FILE` | Default compose file | `docker-compose.yml` |

### Docker Requirements

- Docker Engine 20.10+ or Docker Desktop
- Docker Compose v2 (integrated into docker CLI)
- User must have Docker permissions (docker group on Linux)

## Distribution

### As Rust Crate

Add to `Cargo.toml`:

```toml
[dependencies]
dql = "0.1"
```

### As Part of swe-ql

DQL is distributed as part of the swe-ql workspace:

```toml
[dependencies]
swe-ql = { version = "0.1", features = ["dql"] }
```

## Monitoring & Health

### Health Check

```rust
use dql::Dql;

fn check_dql_health() -> bool {
    match Dql::new() {
        Ok(_) => true,
        Err(_) => false,
    }
}
```

### Logging

DQL uses the `log` crate for logging. Configure with your preferred logger:

```rust
env_logger::init();
```

Log levels:
- **ERROR**: Docker command failures
- **WARN**: Deprecated features, fallback behaviors
- **INFO**: Operation summaries
- **DEBUG**: Docker commands executed
- **TRACE**: Full command output

## Troubleshooting

### Common Issues

**Docker not found**:
```
Error: DockerNotAvailable
```
- Ensure Docker is installed and in PATH
- Check Docker service is running

**Permission denied**:
```
Error: Backend("permission denied")
```
- Add user to docker group (Linux)
- Check Docker Desktop is running (macOS/Windows)

**Compose not available**:
```
Error: Backend("docker compose not found")
```
- Ensure Docker Compose v2 is installed
- Update Docker Desktop to latest version

### Debug Mode

Enable debug logging:

```bash
RUST_LOG=dql=debug cargo run
```

## Security Considerations

### Docker Socket Access

DQL uses the Docker CLI, which requires access to the Docker socket. This has security implications:

- Docker group members have root-equivalent access
- Consider using rootless Docker for development
- Use Docker contexts for remote deployments

### Input Validation

DQL validates all input before passing to Docker:
- Container/image names are sanitized
- File paths are validated
- Commands are not shell-interpolated

## Rollback Procedure

If issues occur after deployment:

1. Revert to previous version:
   ```toml
   dql = "0.0.9"  # Previous version
   ```

2. Rebuild application:
   ```bash
   cargo build --release
   ```

3. Document issue and create bug report
