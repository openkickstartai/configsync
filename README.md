# ConfigSync

High-performance configuration synchronization tool built in Rust with real-time syncing, conflict resolution, and cross-platform support for seamless config management across environments.

## Features

- **Real-time file watching and syncing** - Automatically detects changes and syncs configurations
- **Conflict detection and resolution** - Multiple strategies for handling conflicts
- **Cross-platform compatibility** - Works on Windows, macOS, and Linux
- **Encrypted configuration transport** - Secure your sensitive configuration data
- **CLI interface** - Intuitive commands for easy management
- **Configuration validation** - Schema checking and validation

## Installation

```bash
cargo install configsync
```

## Quick Start

1. Initialize a new sync configuration:
```bash
configsync init --path /path/to/source/config
```

2. Start syncing:
```bash
configsync sync --config configsync.toml
```

3. Validate configuration:
```bash
configsync validate --path configsync.toml
```

## Configuration

Create a `configsync.toml` file:

```toml
source_path = "/path/to/source"
target_paths = ["/path/to/target1", "/path/to/target2"]
watch_interval = 1000
conflict_resolution = "SourceWins"
encryption_enabled = false
```

## Conflict Resolution Strategies

- `SourceWins` - Source file always overwrites target
- `TargetWins` - Target file is preserved
- `Manual` - Requires manual intervention

## Development

```bash
# Build the project
cargo build

# Run tests
cargo test

# Run with logging
RUST_LOG=info cargo run -- sync --config example.toml
```

## License

MIT License - see LICENSE file for details.