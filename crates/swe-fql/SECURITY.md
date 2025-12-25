# Security Policy

## Reporting a Vulnerability

See the root [SECURITY.md](../../SECURITY.md).

## FQL-Specific Considerations

- FQL queries can access the file system
- Path traversal is restricted to the configured root
- Regex patterns have timeout limits to prevent ReDoS
