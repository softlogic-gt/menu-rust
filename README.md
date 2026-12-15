# csgt-menu

Builds the CSGT sidebar menu from a flat list of menu items.

Port of [`csgt/menu`](https://github.com/csgt/menu) `v9.0.2` to [Laravel for Rust](https://laravel.com/rust). It works on its own and composes with the other `csgt-*` packages.

## Installation

```toml
[dependencies]
csgt-menu = { git = "https://github.com/softlogic-gt/menu-rust", tag = "v0.3.0" }
```

## Usage

See [docs/](docs/README.md). Coming from the PHP package? [docs/parity.md](docs/parity.md) maps every PHP feature to its Rust counterpart.

## Development

See [AGENTS.md](AGENTS.md). It is written for coding agents and is the shortest complete guide for people too.
