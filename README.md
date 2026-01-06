# qmid

A simple CLI tool to generate MongoDB ObjectIds from datetime and vice versa.

## Installation

```bash
cargo install --git https://github.com/YOUR_ORG/qmid
```

## Usage

```bash
# Generate ObjectId with current time + random suffix
qmid

# Generate ObjectId from datetime
qmid 20251201                    # Date only (compact)
qmid 20251201T143000             # Date + time (compact)
qmid 2025-12-01                  # ISO date
qmid 2025-12-01T14:30:00         # ISO datetime
qmid 2025-12-01T14:30:00Z        # ISO datetime with Z

# Generate ObjectId with random suffix
qmid -r 20251201
qmid -r 2025-12-01T14:30:00

# Decode ObjectId to ISO timestamp
qmid 692cda800000000000000000
```

## Examples

```bash
$ qmid 20251201
692cda800000000000000000

$ qmid 2025-12-01T14:30:00
692da6680000000000000000

$ qmid -r 20251201
692cda80a1b2c3d4e5f67890

$ qmid 692cda800000000000000000
2025-12-01T00:00:00Z
```

## License

MIT
