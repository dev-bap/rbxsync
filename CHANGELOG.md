# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2026-11-28

### Added

- **The API key can live in a `.env` file** next to `rbxsync.toml`, as
  `RBXSYNC_API_KEY=...`. Only that variable is read, only from the config
  file's directory, and nothing else in the file reaches the process.
  `--api-key` and an `RBXSYNC_API_KEY` already set in the environment take
  precedence. Thanks to @Ransomwave ([#5](https://github.com/dev-bap/rbxsync/pull/5)).

### Fixed

- **`--help` no longer prints the API key.** With `RBXSYNC_API_KEY` set, the
  help showed its value in plain text, which could land in a CI log or a
  screenshot. It now names the variable only. Thanks to @Ransomwave
  ([#4](https://github.com/dev-bap/rbxsync/pull/4)).

## [0.2.1] - 2026-10-05

### Fixed

- Generated configs no longer write `regional_pricing = false`.

## [0.2.0] - 2026-10-03

### Changed

- **Managed pricing**: `managed_pricing = true` sets Roblox's Managed Pricing,
  and the deprecated regional pricing flag is no longer sent unless asked for.

## [0.1.2] and earlier

See the [GitHub releases](https://github.com/dev-bap/rbxsync/releases).
