# tzoff-cli

A small Rust command line tool that reports the UTC offset for a named time
zone at a specific instant. Zone rules live in a compact built-in table, so
there is no tzdata lookup and no network access.

## Quick start

```
cargo run -- Europe/Berlin --at 2024-03-31T01:30Z
```

```
instant 2024-03-31 01:30 UTC
Europe/Berlin        +01:00  2024-03-31 02:30 local
```

## Flags

| flag | argument | meaning |
| --- | --- | --- |
| `--at` | ISO-8601 instant | Evaluate the zone rules at this moment. Defaults to the current system time. |
| `--list` | none | Print every zone name in the built-in table and exit. |
| `-h`, `--help` | none | Print usage, options and exit codes. |
| *(positional)* | zone name | One or more zones to report, in order. |

Zone names follow the `Area/City` shape, for example `Europe/London`,
`America/New_York`, `Asia/Kolkata` or `Australia/Sydney`. `UTC` is always
available.

## Sample input and output

```
$ cargo run -- --at 2024-07-01T09:00Z UTC America/New_York Asia/Kolkata
instant 2024-07-01 09:00 UTC
UTC                      +00:00  2024-07-01 09:00 local
America/New_York         -04:00  2024-07-01 05:00 local
Asia/Kolkata             +05:30  2024-07-01 14:30 local
```

## Exit codes

| code | meaning |
| --- | --- |
| 0 | Every requested zone was reported. |
| 2 | Missing zone, unknown flag, unreadable instant or unknown zone name. |

## Development and tests

```
cargo test
cargo fmt --check
```

Tests cover the March and October European transitions, the US rules and
fixed-offset zones such as `Asia/Kolkata`.

## Limitations

The table carries current rules only: no historical offsets, no leap seconds
and no zone aliases. Sydney is handled with the southern-hemisphere rule set.
