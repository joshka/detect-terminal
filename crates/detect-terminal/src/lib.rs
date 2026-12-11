//! Identify terminal applications and multiplexers from environment hints.
//!
//! [`detect()`] reads the current environment; [`detect_from_env`] accepts a snapshot for
//! repeatable detection. Both return [`TerminalInfo`] without running commands.
//! [`detect_with_options`] can opt into synchronous multiplexer probes. The library has no runtime
//! dependencies.
//!
//! # Usage
//!
//! ```
//! let info = detect_terminal::detect();
//! println!("Terminal: {}", info.kind);
//!
//! if let Some(multiplexer) = info.multiplexer {
//!     println!("Multiplexer: {}", multiplexer.kind);
//! }
//! ```
//!
//! # Interpret the result
//!
//! `TERM_PROGRAM` names an application; `TERM` names its terminfo description. Many applications
//! use `TERM=xterm-256color`, so an [`Xterm`](TerminalKind::Xterm) fallback identifies an emulation
//! family, not proof that the application is xterm. Prefer explicit program markers when present.
//! [`TerminalInfo::detected_via`] explains the chosen match, and raw values remain available even
//! when [`TerminalInfo::kind`] is [`Unknown`](TerminalKind::Unknown).
//!
//! [`TerminalInfo::version`] may be absent even when a terminal is recognized: it is populated
//! only when a recognized `TERM_PROGRAM` has a `TERM_PROGRAM_VERSION`. The raw version is retained
//! separately. [`TerminalInfo::multiplexer`] describes tmux, Screen, or Zellij independently of the
//! terminal; a recognized multiplexer can coexist with an unknown terminal.
//!
//! For an unfamiliar result, start with the selected kind and its evidence:
//!
//! ```
//! let info = detect_terminal::detect();
//! println!("Terminal: {}", info.kind);
//! for source in &info.detected_via {
//!     println!("Evidence: {source}");
//! }
//! if info.kind == detect_terminal::TerminalKind::Unknown {
//!     println!(
//!         "Unrecognized hints: {:?}, {:?}",
//!         info.term_program, info.term
//!     );
//! }
//! ```
//!
//! Environment hints may be inherited, overridden, or absent after SSH, sudo, or nested sessions.
//! This crate does not verify a live terminal, query escape sequences, detect whether stdout is a
//! TTY, or infer keyboard protocol support. Color support is inferred, not measured. Use
//! `std::io::IsTerminal` for a TTY check.
//!
//! # Choose an entry point
//!
//! | Input and purpose | Function |
//! | --- | --- |
//! | Inspect the current process environment | [`detect()`] |
//! | Reuse or construct an environment snapshot | [`detect_from_env`] |
//! | Enable probes or disable diagnostic capture | [`detect_with_options`] |
//!
//! All three return a result even if no terminal is recognized. [`EnvMap`] shows how to collect
//! a snapshot; [`DetectOptions`] documents the defaults and available overrides.
//!
//! # Optional command probes
//!
//! Set [`DetectOptions::allow_commands`] to query `tmux -V`, tmux client term name and type,
//! `screen --version`, or `zellij --version` after a matching mux marker is found. Commands use the
//! supplied snapshot as their environment and do not invoke a shell. They block without a timeout;
//! leave them disabled when latency must be bounded. Multiple tmux clients may make the selected
//! client ambiguous. Missing tools, failed commands, and unrecognized banners leave metadata
//! absent.
//!
//! This example requires a matching multiplexer environment and its executable on `PATH`.
//!
//! ```no_run
//! use detect_terminal::{DetectOptions, detect_with_options};
//!
//! let env = std::env::vars_os().collect();
//! let options = DetectOptions {
//!     allow_commands: true,
//!     ..DetectOptions::default()
//! };
//! let info = detect_with_options(&env, options);
//! for probe in &info.command_probes {
//!     println!("{}: {:?}", probe.command, probe.status);
//! }
//! ```
//!
//! # Detection logic
//!
//! When a result is surprising, compare its evidence with this precedence order.
//!
//! Detection selects one multiplexer and one terminal:
//!
//! 1. Nonempty `TMUX`, `ZELLIJ`, then `STY` select a multiplexer in that order. Multiple markers
//!    cannot reliably establish nesting order; the result does not model a session stack.
//! 2. A recognized `TERM_PROGRAM` wins over vendor markers. An unrecognized one, other than `tmux`,
//!    skips them and continues with the next rule, because the markers may belong to the terminal
//!    that launched the named program. Otherwise, vendor markers are checked in a fixed order,
//!    beginning with WezTerm, Kitty, and Alacritty. `WT_SESSION` comes after the markers of
//!    terminals that can inherit it through WSL, and before Cmder and ConEmu. It is skipped when
//!    `TERM`, or a probed tmux client term name, belongs to a specific application such as
//!    `xterm-kitty` or `foot`. Each successful environment match records the matching key and
//!    value. See [`TerminalKind`] for supported hints.
//! 3. With commands enabled, a recognized tmux client term name takes precedence over the pane's
//!    `TERM`. Each probe runs once and its full command string identifies any resulting match.
//! 4. `TERM` is a fallback. Matching uses complete family names followed by `-` or `.`, avoiding
//!    substring matches such as `stupid` or `not-xterm`. The `screen` family identifies Screen
//!    emulation only when neither tmux nor zellij was selected.
//!
//! Empty markers do not identify an application. An empty `TERM_PROGRAM` is treated as absent, and
//! an unrecognized value stays available in [`TerminalInfo::term_program`]. `TERM_PROGRAM_VERSION`
//! becomes [`TerminalInfo::version`] only when `TERM_PROGRAM` itself identifies the result;
//! otherwise it remains raw metadata in [`TerminalInfo::term_program_version`].
//! `SESSIONNAME=Console` does not identify Windows Console Host, and is not used for detection.
//! `GHOSTTY_RESOURCES_DIR` is also ignored: resource paths can survive into nested applications
//! such as VS Code and tmux. If those applications replace the program marker and no other
//! recognized hint remains, the result is `Unknown`.
//!
//! This controlled snapshot demonstrates why a program marker wins over a multiplexer
//! emulation name. It does not describe the environment of every tmux session.
//!
//! ```
//! use detect_terminal::{EnvMap, MultiplexerKind, TerminalKind, detect_from_env};
//!
//! let env = EnvMap::from([
//!     ("TMUX".into(), "/tmp/tmux-1000/default,1234,0".into()),
//!     ("TERM_PROGRAM".into(), "ghostty".into()),
//!     ("TERM".into(), "screen-256color".into()),
//! ]);
//! let info = detect_from_env(&env);
//! assert_eq!(info.kind, TerminalKind::Ghostty);
//! assert_eq!(info.multiplexer.unwrap().kind, MultiplexerKind::Tmux);
//! assert!(info.command_probes.is_empty());
//! ```
//!
//! # Color support
//!
//! [`TerminalInfo::color`] infers color support from the hints and keeps its evidence separate from
//! identity evidence. It does not decide whether to emit color: `NO_COLOR`, TTY checks, and the
//! default for [`Unknown`](ColorSupport::Unknown) belong to the application. Optional command
//! probes do not supply color evidence. The first matching rule applies:
//!
//! 1. Detected tmux with `TERM_PROGRAM=tmux`, a release version of 3.2 or later, and `TERM` other
//!    than `dumb` yields [`TrueColor`](ColorSupport::TrueColor). Such a tmux accepts RGB. It
//!    converts colors for an outer terminal it does not know supports RGB, so this does not
//!    establish what that terminal displays.
//! 2. Any other multiplexer, or a `TERM` family of `tmux`, `screen`, or `dumb`, yields `Unknown`.
//!    Remaining hints can be inherited from an outer terminal.
//! 3. Apple Terminal builds before 464 yield [`Ansi256`](ColorSupport::Ansi256); build 464 (macOS
//!    26.0 Tahoe) and later yield `TrueColor`. A dotted build uses its leading integer. A parsed
//!    build overrides `COLORTERM`.
//! 4. mintty, Windows Terminal, iTerm2 reporting version 2 or later, or xterm reporting patch 331
//!    or later in `XTERM_VERSION`, yields `TrueColor`.
//! 5. `COLORTERM` of `truecolor` or `24bit` yields `TrueColor`.
//! 6. `TERM` naming Alacritty, Contour, foot, Ghostty, Kitty, Rex, Rio, st, or WezTerm yields
//!    `TrueColor` when that application is also the detected terminal. This covers SSH sessions,
//!    which usually receive `TERM` but not `COLORTERM`. It does not apply when `TERM` is a shared
//!    name such as `xterm-256color`, even if another hint identifies the application.
//! 7. `TERM` ending in `-direct` yields `TrueColor`, except for Apple Terminal.
//! 8. `TERM=linux` yields [`Ansi16`](ColorSupport::Ansi16) when no other hint names an application.
//!    The Linux console accepts RGB but reduces it to 16 colors.
//! 9. Anything else yields `Unknown`, including Apple Terminal with no parsable build.
//!    `TERM=xterm-256color` is a common default that does not rule out RGB support.
//!
//! See the [Apple Terminal evidence](https://github.com/joshka/detect-terminal/blob/main/docs/terminal-environments.md#apple-terminal-color)
//! for the build reports and their limits.
//!
//! To choose a color encoding, use the `supports_*` methods, which include higher levels. The
//! `is_*` methods match one variant exactly. See [`ColorSupport`] for the comparison.
//!
//! # Edge cases and likely mismatches
//!
//! A matched hint is evidence about the process environment, not proof of the application
//! currently drawing the terminal. The following cases are especially relevant on Windows and
//! Linux. See [`TerminalInfo::detected_via`] and [`TerminalInfo::identifiers`] to check which hint
//! won when several are present.
//!
//! ## Unrecognized terminals
//!
//! A terminal launched from another terminal's shell normally inherits that shell's variables. If
//! it sets a `TERM_PROGRAM` this crate does not know, a marker such as `KITTY_WINDOW_ID` probably
//! describes the parent, so only `TERM` is used. In this example, a terminal named `NewTerminal`
//! was started from Kitty:
//!
//! ```
//! use detect_terminal::{EnvMap, TerminalKind, detect_from_env};
//!
//! let env = EnvMap::from([
//!     ("TERM_PROGRAM".into(), "NewTerminal".into()),
//!     ("KITTY_WINDOW_ID".into(), "1".into()),
//!     ("TERM".into(), "xterm-256color".into()),
//! ]);
//! let info = detect_from_env(&env);
//! assert_eq!(info.kind, TerminalKind::Xterm);
//! assert_eq!(info.term_program.as_deref(), Some("NewTerminal"));
//! ```
//!
//! The environment alone cannot always show which terminal is the parent:
//!
//! - In the other direction, a known terminal that does not set `TERM_PROGRAM` can inherit the
//!   unknown name. Kitty is still recognized by `TERM=xterm-kitty`. Konsole, GNOME Terminal, and
//!   others using `TERM=xterm-256color` are reported as [`Xterm`](TerminalKind::Xterm) even though
//!   their own marker is present.
//! - A `TERM_PROGRAM` set by hand in a shell profile has the same effect as an inherited one.
//! - A recognized `TERM_PROGRAM` can be inherited too. Kitty launched from Ghostty can be reported
//!   as Ghostty, because a recognized name is not checked against other hints.
//! - `TERM_PROGRAM=tmux` names the multiplexer, so markers are still checked. They come from the
//!   environment tmux was started or attached with, which may not be the terminal now in use.
//! - GNU Screen passes `TERM_PROGRAM` through unchanged. An unknown name there leaves only Screen's
//!   own `TERM`, so the result is normally [`Screen`](TerminalKind::Screen).
//!
//! ## Windows Terminal
//!
//! Its normal connection path supplies `WT_SESSION`. When Windows Terminal attaches as the
//! default host after the shell starts, that shell may receive no marker. With no other recognized
//! hint, detection returns [`Unknown`](TerminalKind::Unknown) or a `TERM` emulation family.
//!
//! `WT_SESSION` also crosses into WSL, where a Linux terminal launched from the shell inherits it.
//! Such a terminal is recognized by its own marker or specific `TERM`. If it has neither, such as
//! Alacritty without its terminfo entry or socket, the result is still Windows Terminal.
//!
//! ## Alacritty
//!
//! Without its terminfo entry, Alacritty uses `TERM=xterm-256color`. Its `ALACRITTY_SOCKET`
//! marker is Unix-only and can be absent. With only that shared `TERM`, detection returns
//! [`Xterm`](TerminalKind::Xterm), not Alacritty.
//!
//! ## foot
//!
//! A build without foot terminfo can also use `TERM=xterm-256color`. Without another marker, the
//! result is [`Xterm`](TerminalKind::Xterm), not foot.
//!
//! ## st
//!
//! `TERM=st` and `TERM=st-256color` yield [`TrueColor`](ColorSupport::TrueColor), which is wrong
//! for st 0.4.1 (2013) and earlier. Those releases use the same `TERM`, report no version, and can
//! misread RGB sequences as other text attributes. The rule favors every release since 0.5 (2014).
//!
//! ## xterm
//!
//! `XTERM_VERSION` yields [`TrueColor`](ColorSupport::TrueColor) from patch 331 (2017), although
//! xterm can be built or configured without direct color. It then shows the nearest palette color
//! instead. xterm does not set `COLORTERM`, and the version is usually lost over SSH, leaving only
//! the shared `TERM` and [`Unknown`](ColorSupport::Unknown) support.
//!
//! ## Tilix
//!
//! Tilix sets `TILIX_ID` but copies many parent variables. If it inherits a marker that is checked
//! earlier, such as `KITTY_WINDOW_ID`, this detector selects that terminal instead. This is a
//! possible precedence outcome, not a live observation.
//!
//! ## Cmder
//!
//! Cmder can run on ConEmu, supplying `CMDER_ROOT` alongside ConEmu markers. The Cmder marker wins
//! when both are present. Cmder's shell setup can also run inside Windows Terminal, so `WT_SESSION`
//! wins over both. As a result, Cmder or ConEmu started from a Windows Terminal shell can be
//! reported as Windows Terminal.
//!
//! ## ConEmu
//!
//! If `CMDER_ROOT` remains set in a later ConEmu session, detection selects Cmder before ConEmu's
//! own markers. This is a possible inherited-variable outcome, not a live observation.
//!
//! Color support is [`Unknown`](ColorSupport::Unknown) unless another hint such as `COLORTERM`
//! establishes it. ConEmu can render RGB, but a user setting controls that and no known variable
//! reports it. `ConEmuANSI=ON` shows only that ConEmu processes ANSI sequences.
//!
//! ## GNU Screen
//!
//! `TERM=screen*` describes emulation rather than proof of a Screen session. If no multiplexer
//! marker is present, this terminfo name alone can yield a misleading
//! [`Screen`](TerminalKind::Screen) result.
//!
//! ## tmux
//!
//! A nonempty `TMUX` marker prevents `TERM=screen*` from claiming Screen. With commands enabled,
//! the client term name is a terminfo name and may be ambiguous when several clients are attached.
//!
//! ## Zellij
//!
//! A nonempty `ZELLIJ` marker also prevents `TERM=screen*` from claiming Screen. If the marker is
//! absent, the shared terminfo name alone can still yield Screen.
//!
//! No combination of these environment hints can prove terminal capabilities or recover an
//! identity that was never passed to the process. See the repository's
//! [source-backed environment fixtures](https://github.com/joshka/detect-terminal/blob/main/docs/terminal-environments.md)
//! for upstream code and representative inputs.
//!
//! # Diagnostics and privacy
//!
//! [`TerminalInfo::raw_env_subset`] captures consulted variables by default. Disabling
//! [`DetectOptions::capture_env_subset`] removes that map, but matched [`Identifier`] values and
//! raw terminal names still appear in the result. Probe records include failures as well as output
//! from successful commands. Non-Unicode environment values and output are decoded lossily.
//! Review these fields before logging: session identifiers, paths, and command errors may contain
//! private information. Detection stops after a match, so the capture can omit existing variables
//! that were never consulted. Missing entries do not prove those variables were unset.
//! Use debug formatting or escape control characters when displaying raw values in a terminal;
//! the library preserves decoded input rather than sanitizing it for display.

#![forbid(unsafe_code)]
#![warn(missing_docs, missing_debug_implementations)]

mod color;
mod command;
mod detect;
mod env;
mod multiplexer;
mod options;
mod terminal;

pub use crate::color::{ColorInfo, ColorSupport};
pub use crate::detect::{detect, detect_from_env, detect_with_options};
pub use crate::env::EnvMap;
pub use crate::multiplexer::{MultiplexerInfo, MultiplexerKind};
pub use crate::options::DetectOptions;
pub use crate::terminal::{CommandProbe, DetectionSource, Identifier, TerminalInfo, TerminalKind};
