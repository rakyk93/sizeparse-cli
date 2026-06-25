# sizeparse-cli

A deterministic parser for size literals. A literal is a decimal
magnitude followed by an optional suffix; the suffix is resolved
through a fixed index of binary (1024) and decimal (1000)
multipliers. Results are printed as a raw byte count or in a
requested unit, which helps when reconciling values copied out of
configuration files.

Source: https://github.com/rakyk93/sizeparse-cli

## Quick start

    cargo run --quiet -- 10MiB --to bytes
    10485760 bytes

    cargo run --quiet -- 1.5GB --to MiB
    1430.5115 MiB

    cargo run --quiet -- 4096
    4.00 KiB = 4096 bytes

## Flags

| Flag | Argument | Effect |
| --- | --- | --- |
| `--to UNIT` | unit name or `bytes` | convert before printing |
| `--list` | none | print the suffix index and exit |
| `--json` | none | emit one JSON object instead of text |
| `-h`, `--help` | none | print the usage block |

## Suffix index

| Family | Suffixes | Base |
| --- | --- | --- |
| binary | `B`, `KiB`, `MiB`, `GiB`, `TiB`, `PiB` | 1024 |
| decimal | `KB`, `MB`, `GB`, `TB`, `PB` | 1000 |
| shorthand | `K`, `M`, `G` | 1000 |

Lookup ignores letter case, so `10mib` and `10MiB` agree, and numeric
underscores are accepted: `1_024` reads as 1024 bytes.

## Output formats

Plain text prints `<value> <unit> = <bytes> bytes` when no target is
given, and the converted value otherwise. `--json` prints one object:

    {"input": "10MiB", "unit": "bytes", "value": 10485760}

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | parsed and printed |
| 1 | invalid literal or unknown unit |
| 2 | malformed command line |

## Development

    cargo test
    cargo check --all-targets

The library target `sizeparse` exposes `parse`, `lookup_unit` and
`Size::as_unit`; the binary of the same name is a thin wrapper.

## Limitations

Magnitudes are read as `f64` before rounding, so literals with more
than 15 significant digits can lose precision. Values beyond the
`u128` byte range are rejected with exit code 1. MIT licensed; see
LICENSE for the full text.
