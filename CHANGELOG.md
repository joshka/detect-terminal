# Changelog

## Unreleased

## [0.2.1](https://github.com/joshka/detect-terminal/compare/v0.2.0...v0.2.1) - 2027-01-01

### Other

- Update Rust crate rstest to 0.29 ([#35](https://github.com/joshka/detect-terminal/pull/35))
- Infer truecolor from xterm versions ([#29](https://github.com/joshka/detect-terminal/pull/29))
- update Cargo.lock dependencies

## [0.2.0](https://github.com/joshka/detect-terminal/compare/v0.1.4...v0.2.0) - 2026-12-11

### Other

- Document color hints that stay unknown ([#28](https://github.com/joshka/detect-terminal/pull/28))
- Infer 16 colors on the Linux console ([#27](https://github.com/joshka/detect-terminal/pull/27))
- Infer truecolor from st ([#26](https://github.com/joshka/detect-terminal/pull/26))
- Infer truecolor from any iTerm2 that reports its version ([#25](https://github.com/joshka/detect-terminal/pull/25))
- Detect Contour ([#24](https://github.com/joshka/detect-terminal/pull/24))
- Infer truecolor from mintty ([#23](https://github.com/joshka/detect-terminal/pull/23))
- Mark MultiplexerInfo and Identifier non-exhaustive ([#22](https://github.com/joshka/detect-terminal/pull/22))
- Infer truecolor from application-specific TERM values ([#19](https://github.com/joshka/detect-terminal/pull/19))
- Ignore terminal markers when TERM_PROGRAM is unrecognized ([#18](https://github.com/joshka/detect-terminal/pull/18))
- Prefer other terminal markers over an inherited WT_SESSION ([#17](https://github.com/joshka/detect-terminal/pull/17))
- Detect Rex, Orca, Zed, and more WezTerm and Rio sessions ([#16](https://github.com/joshka/detect-terminal/pull/16))

## [0.1.4](https://github.com/joshka/detect-terminal/compare/v0.1.3...v0.1.4) - 2026-11-23

### Other

- Add color support predicates ([#14](https://github.com/joshka/detect-terminal/pull/14))

## [0.1.3](https://github.com/joshka/detect-terminal/compare/v0.1.2...v0.1.3) - 2026-11-23

### Other

- Detect tmux version and truecolor support from the environment ([#6](https://github.com/joshka/detect-terminal/pull/6))
- Infer terminal color support ([#5](https://github.com/joshka/detect-terminal/pull/5))

## [0.1.2](https://github.com/joshka/detect-terminal/compare/v0.1.1...v0.1.2) - 2026-09-27

### Fixed

- Publish CLI usage documentation on docs.rs alongside the library API documentation.

### Maintenance

- Check both packages with docs.rs-style Rustdoc in local and hosted CI before release.

## [0.1.1](https://github.com/joshka/detect-terminal/compare/v0.1.0...v0.1.1) - 2026-09-27

### Fixed

- Recognize user-configured `TERM_PROGRAM=WindowsTerminal` as Windows Terminal.

### Documentation

- Explain Windows and Linux terminal detection limits with source-backed environment fixtures.

## 0.1.0 - 2026-09-26

Initial release:

- Identify terminal applications from program markers and retain raw program and terminfo values.
- Ignore inherited `GHOSTTY_RESOURCES_DIR` when identifying the terminal.
- Recognize Rio through `TERM_PROGRAM=rio` or the `rio` terminfo family.
- Report tmux, GNU Screen, and Zellij separately from terminal identity.
- Use environment-only detection by default, with optional blocking multiplexer probes.
- Explain matches with environment identifiers and command diagnostics, including failed attempts.
- Provide the `detect-terminal` CLI with human-readable output and versioned JSON reports.
- Support Rust 1.88 and newer, under MIT OR Apache-2.0.
