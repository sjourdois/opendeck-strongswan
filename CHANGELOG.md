# Changelog

All notable changes to this project are documented in this file. The format is
based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project
adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.1]

### Fixed

- Run by hand, `--help` (or any argument but `--status`) prints the usage
  instead of panicking.
- When charon's socket is found at neither of its two paths, `--status` and the
  plugin log name both instead of the first one only.

## [0.1.0]

### Added

- **VPN Connection** action (Keypad · Encoder): connect or disconnect one
  strongSwan connection over charon's VICI socket. The key is a globe in a
  colour of your choice over the connection's name or a label of yours, and
  shows the connection's state — disconnected, connected, connecting,
  unavailable — kept live from charon's events. The VICI socket is looked up
  at `/run/strongswan/charon.vici` (Debian since strongSwan 6.2), then at
  `/run/charon.vici`.
- **Exclusive connections**: pairs of connections, kept in the plugin's global
  settings, where connecting one first disconnects the other.
- `--status` prints the connections and their state as the plugin sees them.

[Unreleased]: https://github.com/sjourdois/opendeck-strongswan/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/sjourdois/opendeck-strongswan/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/sjourdois/opendeck-strongswan/releases/tag/v0.1.0
