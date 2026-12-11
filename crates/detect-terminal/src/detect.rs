//! Detection orchestration. See [Detection logic](crate#detection-logic) for precedence.

use crate::color::infer_color;
use crate::command::{CommandRunner, DefaultCommandRunner, probe_multiplexer};
use crate::env::{EnvView, env_map_from_os};
use crate::{
    DetectOptions, DetectionSource, EnvMap, Identifier, MultiplexerKind, TerminalInfo, TerminalKind,
};

/// Detect the terminal and multiplexer from the current process environment.
///
/// This never executes commands. Use [`detect_with_options`] to opt into command probes.
/// Returns [`TerminalKind::Unknown`] when no supported marker matches.
///
/// # Example
///
/// ```
/// let info = detect_terminal::detect();
/// println!("terminal: {}", info.kind);
/// ```
pub fn detect() -> TerminalInfo {
    detect_from_env(&env_map_from_os())
}

/// Detect the terminal and multiplexer from an environment snapshot without executing commands.
///
/// Non-Unicode values are converted lossily for matching and diagnostics. The input is borrowed
/// without mutation. See [Detection logic](crate#detection-logic) for precedence and limitations.
///
/// # Example
///
/// ```
/// use detect_terminal::{EnvMap, TerminalKind, detect_from_env};
///
/// let env = EnvMap::from([("TERM_PROGRAM".into(), "iTerm.app".into())]);
/// assert_eq!(detect_from_env(&env).kind, TerminalKind::ITerm2);
/// ```
pub fn detect_from_env(env: &EnvMap) -> TerminalInfo {
    detect_with_options(env, DetectOptions::default())
}

/// Detect from a snapshot with explicit command and diagnostic options.
///
/// Opted-in commands inherit the supplied environment, not the calling process's environment.
/// Executables are resolved by the platform using `PATH`; include it in custom snapshots when
/// probing. Commands are synchronous and have no timeout. Failed probes leave optional metadata
/// absent and are recorded in [`TerminalInfo::command_probes`].
///
/// # Disable diagnostic capture
///
/// Keep environment-only detection while omitting the diagnostic map. Other result fields still
/// retain matching identifiers and raw hints. For enabling external commands, see
/// [Optional command probes](crate#optional-command-probes).
///
/// ```
/// use detect_terminal::{DetectOptions, detect_with_options};
///
/// let env = std::env::vars_os().collect();
/// let options = DetectOptions {
///     capture_env_subset: false,
///     ..DetectOptions::default()
/// };
/// let info = detect_with_options(&env, options);
/// assert!(info.command_probes.is_empty());
/// assert!(info.raw_env_subset.is_empty());
/// ```
pub fn detect_with_options(env: &EnvMap, options: DetectOptions) -> TerminalInfo {
    let runner = DefaultCommandRunner { env };
    detect_with_runner(env, options, &runner)
}

/// Keep command execution injectable while sharing the public detection path.
fn detect_with_runner(
    env: &EnvMap,
    options: DetectOptions,
    runner: &dyn CommandRunner,
) -> TerminalInfo {
    let mut env = EnvView::new(env, options.capture_env_subset);
    let mut info = TerminalInfo::unknown();
    info.term_program = env.get("TERM_PROGRAM");
    info.term_program_version = env.get("TERM_PROGRAM_VERSION");
    info.term = env.get("TERM");
    info.colorterm = env.get("COLORTERM");
    info.raw_name = info.term_program.clone().or_else(|| info.term.clone());

    info.multiplexer = detect_multiplexer(&mut env);
    if options.allow_commands
        && let Some(mux) = &mut info.multiplexer
    {
        probe_multiplexer(mux, runner, &mut info.command_probes);
    }
    detect_terminal(&mut env, &mut info);
    info.color = infer_color(&info);
    info.raw_env_subset = env.into_used();
    info
}

/// Select one multiplexer using the documented marker order.
fn detect_multiplexer(env: &mut EnvView<'_>) -> Option<crate::MultiplexerInfo> {
    for (key, kind) in [
        ("TMUX", MultiplexerKind::Tmux),
        ("ZELLIJ", MultiplexerKind::Zellij),
        ("STY", MultiplexerKind::Screen),
    ] {
        if env.get(key).is_some_and(|value| !value.is_empty()) {
            return Some(crate::MultiplexerInfo {
                kind,
                version: multiplexer_version(env, kind),
                client_term: None,
                client_type: None,
            });
        }
    }
    None
}

/// Read the version tmux exports, rejecting one that belongs to another program.
fn multiplexer_version(env: &mut EnvView<'_>, kind: MultiplexerKind) -> Option<String> {
    if kind != MultiplexerKind::Tmux || env.get("TERM_PROGRAM")? != "tmux" {
        return None;
    }
    env.get("TERM_PROGRAM_VERSION")
        .filter(|version| !version.is_empty())
}

/// Assign a single terminal match, preferring program identity over emulation hints.
fn detect_terminal(env: &mut EnvView<'_>, info: &mut TerminalInfo) {
    if let Some(program) = info.term_program.clone()
        && let Some(kind) = program_kind(&program)
    {
        record_env_match(info, kind, "TERM_PROGRAM", program);
        info.version = info.term_program_version.clone();
        return;
    }

    // A terminal that names itself did not necessarily clear its parent's markers, so an unknown
    // name makes them unreliable. `TERM` is still usable because terminals normally replace it.
    if has_unrecognized_program(info) {
        detect_from_term(info);
        return;
    }

    // Ordered marker pairs keep precedence visible and record the exact successful lookup.
    // `WT_SESSION` crosses into WSL, so terminals launched from there inherit it: their markers
    // come first. Cmder and ConEmu come after it because Cmder's shell setup also runs in Windows
    // Terminal.
    for (key, kind) in [
        ("WEZTERM_EXECUTABLE", TerminalKind::WezTerm),
        ("WEZTERM_PANE", TerminalKind::WezTerm),
        ("KITTY_WINDOW_ID", TerminalKind::Kitty),
        ("KITTY_PID", TerminalKind::Kitty),
        ("ALACRITTY_SOCKET", TerminalKind::Alacritty),
        ("TERMINAL_EMULATOR", TerminalKind::JetBrains),
        ("KONSOLE_VERSION", TerminalKind::Konsole),
        ("GNOME_TERMINAL_SERVICE", TerminalKind::GnomeTerminal),
        ("GNOME_TERMINAL_SCREEN", TerminalKind::GnomeTerminal),
        ("TILIX_ID", TerminalKind::Tilix),
        ("TERMINATOR_UUID", TerminalKind::Terminator),
        ("XTERM_VERSION", TerminalKind::Xterm),
        ("RXVT_SOCKET", TerminalKind::Rxvt),
        ("RXVT_TERM", TerminalKind::Rxvt),
        ("VTE_VERSION", TerminalKind::Vte),
        ("WT_SESSION", TerminalKind::WindowsTerminal),
        ("CMDER_ROOT", TerminalKind::Cmder),
        ("ConEmuPID", TerminalKind::ConEmu),
        ("ConEmuHWND", TerminalKind::ConEmu),
    ] {
        let Some(value) = env.get(key).filter(|value| !value.is_empty()) else {
            continue;
        };
        if key == "TERMINAL_EMULATOR" && !value.to_ascii_lowercase().contains("jetbrains") {
            continue;
        }
        if key == "WT_SESSION" && term_names_another_application(info) {
            continue;
        }
        record_env_match(info, kind, key, value);
        return;
    }
    detect_from_term(info);
}

/// Whether `TERM_PROGRAM` names a program that this crate does not know.
///
/// Only call this after [`program_kind`] has found no match. An empty value names nothing. tmux
/// names itself rather than the terminal it runs in, so it does not cast doubt on other markers.
fn has_unrecognized_program(info: &TerminalInfo) -> bool {
    info.term_program
        .as_deref()
        .is_some_and(|program| !program.is_empty() && program != "tmux")
}

/// Fall back to the emulation named by a probed tmux client, then by `TERM`.
fn detect_from_term(info: &mut TerminalInfo) {
    if let Some(mux) = &info.multiplexer
        && let Some(client_term) = &mux.client_term
        && let Some(kind) = term_kind(client_term)
    {
        info.kind = kind;
        info.detected_via.push(DetectionSource::Command(
            "tmux display-message -p #{client_termname}".into(),
        ));
        return;
    }

    if let Some(term) = info.term.clone()
        && let Some(kind) = term_kind(&term)
    {
        // screen's terminfo is also used by tmux and zellij; it does not identify their host.
        if kind == TerminalKind::Screen
            && info
                .multiplexer
                .as_ref()
                .is_some_and(|mux| mux.kind != MultiplexerKind::Screen)
        {
            return;
        }
        record_env_match(info, kind, "TERM", term);
    }
}

/// Whether the pane's or tmux client's `TERM` belongs to a specific application.
///
/// Windows Terminal does not set any of these names, so one shows that `WT_SESSION` was inherited.
/// `xterm` and `screen` are shared emulation names and say nothing about the application.
fn term_names_another_application(info: &TerminalInfo) -> bool {
    let client_term = info
        .multiplexer
        .as_ref()
        .and_then(|mux| mux.client_term.as_deref());
    [client_term, info.term.as_deref()]
        .into_iter()
        .flatten()
        .filter_map(term_kind)
        .any(|kind| !matches!(kind, TerminalKind::Xterm | TerminalKind::Screen))
}

/// Map explicit program names case-insensitively.
fn program_kind(program: &str) -> Option<TerminalKind> {
    Some(match program.to_ascii_lowercase().as_str() {
        "apple_terminal" => TerminalKind::AppleTerminal,
        "iterm.app" => TerminalKind::ITerm2,
        "wezterm" => TerminalKind::WezTerm,
        "vscode" => TerminalKind::VSCode,
        "hyper" => TerminalKind::Hyper,
        "warpterminal" => TerminalKind::Warp,
        "ghostty" => TerminalKind::Ghostty,
        "rio" => TerminalKind::Rio,
        "rex" => TerminalKind::Rex,
        "orca" => TerminalKind::Orca,
        "zed" => TerminalKind::Zed,
        "mintty" => TerminalKind::Mintty,
        "contour" => TerminalKind::Contour,
        "windows_terminal" => TerminalKind::WindowsTerminal,
        "windowsterminal" => TerminalKind::WindowsTerminal,
        _ => return None,
    })
}

/// Recognize terminfo names at family boundaries rather than arbitrary substrings.
pub(crate) fn term_kind(term: &str) -> Option<TerminalKind> {
    let term = term.to_ascii_lowercase();
    for (name, kind) in [
        ("xterm-kitty", TerminalKind::Kitty),
        ("xterm-ghostty", TerminalKind::Ghostty),
        ("ghostty", TerminalKind::Ghostty),
        ("xterm-rex", TerminalKind::Rex),
        ("xterm-rio", TerminalKind::Rio),
        ("wezterm", TerminalKind::WezTerm),
        ("alacritty", TerminalKind::Alacritty),
        ("contour", TerminalKind::Contour),
        ("foot", TerminalKind::Foot),
        ("st", TerminalKind::St),
        ("rio", TerminalKind::Rio),
        ("rxvt", TerminalKind::Rxvt),
        ("screen", TerminalKind::Screen),
        ("xterm", TerminalKind::Xterm),
    ] {
        if term == name
            || term
                .strip_prefix(name)
                .is_some_and(|suffix| suffix.starts_with('-') || suffix.starts_with('.'))
        {
            return Some(kind);
        }
    }
    None
}

/// Store environment evidence together so the kind, source, and identifier cannot drift.
fn record_env_match(info: &mut TerminalInfo, kind: TerminalKind, key: &str, value: String) {
    info.kind = kind;
    info.detected_via.push(DetectionSource::EnvVar(key.into()));
    info.identifiers.push(Identifier {
        key: key.into(),
        value,
    });
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use pretty_assertions::assert_eq;
    use rstest::rstest;

    use super::*;
    use crate::ColorSupport;
    use crate::command::{CommandOutput, CommandSpec, parse_version};

    /// Build snapshots without changing the process environment.
    fn env(pairs: &[(&str, &str)]) -> EnvMap {
        pairs
            .iter()
            .map(|(key, value)| ((*key).into(), (*value).into()))
            .collect()
    }

    #[rstest]
    #[case("Apple_Terminal", TerminalKind::AppleTerminal)]
    #[case("iTerm.app", TerminalKind::ITerm2)]
    #[case("WezTerm", TerminalKind::WezTerm)]
    #[case("vscode", TerminalKind::VSCode)]
    #[case("Hyper", TerminalKind::Hyper)]
    #[case("WarpTerminal", TerminalKind::Warp)]
    #[case("ghostty", TerminalKind::Ghostty)]
    #[case("rio", TerminalKind::Rio)]
    #[case("RIO", TerminalKind::Rio)]
    #[case("rex", TerminalKind::Rex)]
    #[case("Orca", TerminalKind::Orca)]
    #[case("zed", TerminalKind::Zed)]
    #[case("mintty", TerminalKind::Mintty)]
    #[case("contour", TerminalKind::Contour)]
    #[case("Windows_Terminal", TerminalKind::WindowsTerminal)]
    #[case("GHOSTTY", TerminalKind::Ghostty)]
    fn program_marker_wins_over_other_hints(#[case] program: &str, #[case] kind: TerminalKind) {
        let snapshot = env(&[
            ("TERM_PROGRAM", program),
            ("TERM_PROGRAM_VERSION", "1.2.3"),
            ("WT_SESSION", "abc"),
            ("TERM", "xterm-kitty"),
        ]);
        let info = detect_from_env(&snapshot);
        assert_eq!(info.kind, kind);
        assert_eq!(info.version.as_deref(), Some("1.2.3"));
        assert_eq!(info.term.as_deref(), Some("xterm-kitty"));
        assert_eq!(
            info.detected_via,
            vec![DetectionSource::EnvVar("TERM_PROGRAM".into())]
        );
    }

    #[rstest]
    #[case("WT_SESSION", TerminalKind::WindowsTerminal)]
    #[case("WEZTERM_EXECUTABLE", TerminalKind::WezTerm)]
    #[case("WEZTERM_PANE", TerminalKind::WezTerm)]
    #[case("KITTY_WINDOW_ID", TerminalKind::Kitty)]
    #[case("KITTY_PID", TerminalKind::Kitty)]
    #[case("ALACRITTY_SOCKET", TerminalKind::Alacritty)]
    #[case("KONSOLE_VERSION", TerminalKind::Konsole)]
    #[case("GNOME_TERMINAL_SERVICE", TerminalKind::GnomeTerminal)]
    #[case("GNOME_TERMINAL_SCREEN", TerminalKind::GnomeTerminal)]
    #[case("TILIX_ID", TerminalKind::Tilix)]
    #[case("TERMINATOR_UUID", TerminalKind::Terminator)]
    #[case("XTERM_VERSION", TerminalKind::Xterm)]
    #[case("RXVT_SOCKET", TerminalKind::Rxvt)]
    #[case("RXVT_TERM", TerminalKind::Rxvt)]
    #[case("CMDER_ROOT", TerminalKind::Cmder)]
    #[case("ConEmuPID", TerminalKind::ConEmu)]
    #[case("ConEmuHWND", TerminalKind::ConEmu)]
    #[case("VTE_VERSION", TerminalKind::Vte)]
    fn reports_the_matching_marker(#[case] key: &str, #[case] kind: TerminalKind) {
        let info = detect_from_env(&env(&[(key, "marker value"), ("TERM", "screen-256color")]));
        assert_eq!(info.kind, kind);
        assert_eq!(info.detected_via, vec![DetectionSource::EnvVar(key.into())]);
        assert_eq!(
            info.identifiers,
            vec![Identifier {
                key: key.into(),
                value: "marker value".into()
            }]
        );
        assert_eq!(
            info.raw_env_subset.get(key).map(String::as_str),
            Some("marker value")
        );
    }

    /// These snapshots pair variables set together by terminal launch code. The pinned source
    /// locations are recorded in docs/terminal-environments.md.
    #[rstest]
    #[case(
        &[("WT_SESSION", "5720ee6d-6474-47b0-88db-fa7e10e60d37"),
          ("WT_PROFILE_ID", "{61c54bbd-c2c6-5271-96e7-009a87ff44bf}"),
          ("WSLENV", "WT_SESSION:WT_PROFILE_ID")],
        TerminalKind::WindowsTerminal,
        "WT_SESSION"
    )]
    #[case(
        &[("TERM_PROGRAM", "WezTerm"), ("TERM_PROGRAM_VERSION", "20240203-110809-5046fc22"),
          ("TERM", "xterm-256color"), ("COLORTERM", "truecolor"),
          ("WEZTERM_PANE", "1"), ("WSLENV", "TERM:COLORTERM:TERM_PROGRAM:TERM_PROGRAM_VERSION")],
        TerminalKind::WezTerm,
        "TERM_PROGRAM"
    )]
    #[case(
        &[("TERM", "alacritty"), ("COLORTERM", "truecolor")],
        TerminalKind::Alacritty,
        "TERM"
    )]
    #[case(
        &[("TERM", "xterm-kitty"), ("COLORTERM", "truecolor"),
          ("KITTY_PID", "12345"), ("KITTY_WINDOW_ID", "1")],
        TerminalKind::Kitty,
        "KITTY_WINDOW_ID"
    )]
    #[case(
        &[("TERM", "xterm-256color"), ("TILIX_ID", "27112661-2949-4e06-9abd-81b91fd68fd7"),
          ("VTE_VERSION", "7600")],
        TerminalKind::Tilix,
        "TILIX_ID"
    )]
    #[case(
        &[("TERM", "xterm-256color"),
          ("GNOME_TERMINAL_SERVICE", ":1.42"),
          ("GNOME_TERMINAL_SCREEN", "/org/gnome/Terminal/screen/1")],
        TerminalKind::GnomeTerminal,
        "GNOME_TERMINAL_SERVICE"
    )]
    #[case(
        &[("TERM", "xterm-256color"), ("KONSOLE_VERSION", "250800")],
        TerminalKind::Konsole,
        "KONSOLE_VERSION"
    )]
    #[case(
        &[("TERM", "foot"), ("COLORTERM", "truecolor")],
        TerminalKind::Foot,
        "TERM"
    )]
    #[case(
        &[("TERM", "xterm-256color"),
          ("TERMINATOR_UUID", "urn:uuid:27112661-2949-4e06-9abd-81b91fd68fd7")],
        TerminalKind::Terminator,
        "TERMINATOR_UUID"
    )]
    #[case(
        &[("ConEmuHWND", "0x001A022E"), ("ConEmuPID", "12345")],
        TerminalKind::ConEmu,
        "ConEmuPID"
    )]
    #[case(
        &[("CMDER_ROOT", "C:\\cmder"),
          ("ConEmuHWND", "0x001A022E"), ("ConEmuPID", "12345")],
        TerminalKind::Cmder,
        "CMDER_ROOT"
    )]
    #[case(
        &[("TERM_PROGRAM", "mintty"), ("TERM_PROGRAM_VERSION", "3.7.0"),
          ("TERM", "xterm")],
        TerminalKind::Mintty,
        "TERM_PROGRAM"
    )]
    #[case(
        &[("TERMINAL_NAME", "contour"), ("TERM", "contour"), ("COLORTERM", "truecolor"),
          ("TERM_PROGRAM", "contour"), ("TERM_PROGRAM_VERSION", "0.6.1")],
        TerminalKind::Contour,
        "TERM_PROGRAM"
    )]
    fn upstream_launch_environments_select_the_product(
        #[case] variables: &[(&str, &str)],
        #[case] kind: TerminalKind,
        #[case] marker: &str,
    ) {
        let info = detect_from_env(&env(variables));
        assert_eq!(info.kind, kind);
        assert_eq!(
            info.detected_via,
            vec![DetectionSource::EnvVar(marker.into())]
        );
        assert_eq!(info.identifiers[0].key, marker);
    }

    /// `REX_*` variables describe a Rex session, which applications started inside it inherit.
    #[test]
    fn inherited_rex_session_does_not_identify_the_terminal() {
        let info = detect_from_env(&env(&[
            (
                "REX_SESSION",
                "session:01a262e1-3e1a-71c1-820d-a5f960fc7657",
            ),
            ("REX_BLOCK", "block:01a262e1-3e1a-7530-8ea6-420aac4843a4"),
            ("TERM", "xterm-kitty"),
        ]));
        assert_eq!(info.kind, TerminalKind::Kitty);
        assert!(!info.raw_env_subset.contains_key("REX_SESSION"));
    }

    #[test]
    fn windows_terminal_accepts_common_profile_program_spelling() {
        let info = detect_from_env(&env(&[("TERM_PROGRAM", "WindowsTerminal")]));
        assert_eq!(info.kind, TerminalKind::WindowsTerminal);
        assert_eq!(
            info.detected_via,
            vec![DetectionSource::EnvVar("TERM_PROGRAM".into())]
        );
    }

    #[test]
    fn wezterm_launched_from_windows_terminal_uses_its_own_program_marker() {
        let info = detect_from_env(&env(&[
            ("WT_SESSION", "5720ee6d-6474-47b0-88db-fa7e10e60d37"),
            ("TERM_PROGRAM", "WezTerm"),
            ("TERM", "xterm-256color"),
            ("WEZTERM_PANE", "1"),
        ]));
        assert_eq!(info.kind, TerminalKind::WezTerm);
        assert_eq!(
            info.detected_via,
            vec![DetectionSource::EnvVar("TERM_PROGRAM".into())]
        );
    }

    /// An unknown terminal can inherit every one of these from the terminal that launched it.
    #[rstest]
    fn unrecognized_program_ignores_inherited_markers(
        #[values(
            "WT_SESSION",
            "WEZTERM_PANE",
            "KITTY_WINDOW_ID",
            "KONSOLE_VERSION",
            "GNOME_TERMINAL_SCREEN",
            "VTE_VERSION",
            "ConEmuPID"
        )]
        marker: &str,
    ) {
        let info = detect_from_env(&env(&[
            ("TERM_PROGRAM", "NewTerminal"),
            ("TERM_PROGRAM_VERSION", "1.2.3"),
            (marker, "inherited"),
        ]));
        assert_eq!(info.kind, TerminalKind::Unknown);
        assert!(info.detected_via.is_empty());
        assert_eq!(info.term_program.as_deref(), Some("NewTerminal"));
        assert_eq!(info.version, None);
        assert!(!info.raw_env_subset.contains_key(marker));
    }

    /// `TERM_PROGRAM` can itself be inherited, by terminals that set only `TERM` and own markers.
    #[rstest]
    #[case::specific("xterm-kitty", "KITTY_WINDOW_ID", TerminalKind::Kitty)]
    #[case::generic("xterm-256color", "KONSOLE_VERSION", TerminalKind::Xterm)]
    fn unrecognized_program_still_allows_term(
        #[case] term: &str,
        #[case] marker: &str,
        #[case] kind: TerminalKind,
    ) {
        let info = detect_from_env(&env(&[
            ("TERM_PROGRAM", "NewTerminal"),
            ("TERM", term),
            (marker, "1"),
        ]));
        assert_eq!(info.kind, kind);
        assert_eq!(
            info.detected_via,
            vec![DetectionSource::EnvVar("TERM".into())]
        );
    }

    /// Neither value names a terminal that could have inherited the marker.
    #[rstest]
    #[case("")]
    #[case("tmux")]
    fn empty_and_tmux_programs_still_allow_markers(#[case] program: &str) {
        let info = detect_from_env(&env(&[
            ("TERM_PROGRAM", program),
            ("KITTY_WINDOW_ID", "1"),
            ("TERM", "tmux-256color"),
        ]));
        assert_eq!(info.kind, TerminalKind::Kitty);
    }

    /// Windows Terminal exports `WT_SESSION` to WSL, where Linux terminals can be launched.
    #[rstest]
    #[case("KITTY_WINDOW_ID", "1", "xterm-kitty", TerminalKind::Kitty)]
    #[case(
        "ALACRITTY_SOCKET",
        "/run/a.sock",
        "alacritty",
        TerminalKind::Alacritty
    )]
    #[case("KONSOLE_VERSION", "250800", "xterm-256color", TerminalKind::Konsole)]
    #[case("TILIX_ID", "27112661", "xterm-256color", TerminalKind::Tilix)]
    #[case("VTE_VERSION", "7600", "xterm-256color", TerminalKind::Vte)]
    #[case(
        "TERMINAL_EMULATOR",
        "JetBrains-JediTerm",
        "xterm-256color",
        TerminalKind::JetBrains
    )]
    fn other_terminal_markers_win_over_inherited_windows_terminal_session(
        #[case] key: &str,
        #[case] value: &str,
        #[case] term: &str,
        #[case] kind: TerminalKind,
    ) {
        let info = detect_from_env(&env(&[("WT_SESSION", "id"), (key, value), ("TERM", term)]));
        assert_eq!(info.kind, kind);
        assert_eq!(info.detected_via, vec![DetectionSource::EnvVar(key.into())]);
    }

    #[rstest]
    #[case("foot", TerminalKind::Foot, "TERM")]
    #[case("alacritty", TerminalKind::Alacritty, "TERM")]
    #[case("xterm-ghostty", TerminalKind::Ghostty, "TERM")]
    #[case("xterm-256color", TerminalKind::WindowsTerminal, "WT_SESSION")]
    #[case("screen-256color", TerminalKind::WindowsTerminal, "WT_SESSION")]
    #[case("tmux-256color", TerminalKind::WindowsTerminal, "WT_SESSION")]
    #[case("", TerminalKind::WindowsTerminal, "WT_SESSION")]
    fn only_application_specific_term_wins_over_windows_terminal_session(
        #[case] term: &str,
        #[case] kind: TerminalKind,
        #[case] source: &str,
    ) {
        let info = detect_from_env(&env(&[("WT_SESSION", "id"), ("TERM", term)]));
        assert_eq!(info.kind, kind);
        assert_eq!(
            info.detected_via,
            vec![DetectionSource::EnvVar(source.into())]
        );
    }

    /// Cmder's shell setup sets `CMDER_ROOT` in whichever terminal runs it.
    #[rstest]
    #[case("CMDER_ROOT", "C:\\cmder")]
    #[case("ConEmuPID", "12345")]
    fn windows_terminal_session_wins_over_cmder_and_conemu(#[case] key: &str, #[case] value: &str) {
        let info = detect_from_env(&env(&[("WT_SESSION", "id"), (key, value)]));
        assert_eq!(info.kind, TerminalKind::WindowsTerminal);
    }

    #[rstest]
    #[case("TMUX", Some("tmux"), "3.6a", Some("3.6a"))]
    #[case("TMUX", Some("tmux"), "", None)]
    #[case("TMUX", Some("ghostty"), "1.2.3", None)]
    #[case("TMUX", None, "3.6a", None)]
    #[case("ZELLIJ", Some("tmux"), "3.6a", None)]
    fn tmux_version_requires_its_own_program_marker(
        #[case] marker: &str,
        #[case] program: Option<&str>,
        #[case] version: &str,
        #[case] expected: Option<&str>,
    ) {
        let mut pairs = vec![(marker, "session"), ("TERM_PROGRAM_VERSION", version)];
        pairs.extend(program.map(|program| ("TERM_PROGRAM", program)));
        let info = detect_from_env(&env(&pairs));
        assert_eq!(info.multiplexer.unwrap().version.as_deref(), expected);
    }

    #[rstest]
    #[case("JetBrains-JediTerm", TerminalKind::JetBrains)]
    #[case("unrelated", TerminalKind::Unknown)]
    fn jetbrains_requires_a_recognized_value(#[case] value: &str, #[case] kind: TerminalKind) {
        assert_eq!(
            detect_from_env(&env(&[("TERMINAL_EMULATOR", value)])).kind,
            kind
        );
    }

    #[rstest]
    #[case("xterm-kitty", TerminalKind::Kitty)]
    #[case("xterm-ghostty", TerminalKind::Ghostty)]
    #[case("alacritty", TerminalKind::Alacritty)]
    #[case("alacritty-direct", TerminalKind::Alacritty)]
    #[case("foot-extra", TerminalKind::Foot)]
    #[case("foot", TerminalKind::Foot)]
    #[case("st-256color", TerminalKind::St)]
    #[case("rxvt-unicode-256color", TerminalKind::Rxvt)]
    #[case("screen.xterm-256color", TerminalKind::Screen)]
    #[case("screen-256color", TerminalKind::Screen)]
    #[case("xterm-256color", TerminalKind::Xterm)]
    #[case("rio", TerminalKind::Rio)]
    #[case("rio-256color", TerminalKind::Rio)]
    #[case("xterm-rio", TerminalKind::Rio)]
    #[case("xterm-rex", TerminalKind::Rex)]
    #[case("wezterm", TerminalKind::WezTerm)]
    #[case("wezterminal", TerminalKind::Unknown)]
    #[case("xterm-rexx", TerminalKind::Xterm)]
    #[case("rex", TerminalKind::Unknown)]
    #[case("riot", TerminalKind::Unknown)]
    #[case("not-rio", TerminalKind::Unknown)]
    #[case("stupid", TerminalKind::Unknown)]
    #[case("not-xterm", TerminalKind::Unknown)]
    #[case("not-ghostty", TerminalKind::Unknown)]
    #[case("screenfake", TerminalKind::Unknown)]
    #[case("dumb", TerminalKind::Unknown)]
    #[case("", TerminalKind::Unknown)]
    fn term_matching_respects_name_boundaries(#[case] term: &str, #[case] kind: TerminalKind) {
        let info = detect_from_env(&env(&[("TERM", term)]));
        assert_eq!(info.kind, kind);
        assert_eq!(info.term.as_deref(), Some(term));
    }

    #[test]
    fn session_name_does_not_identify_conhost_or_mask_specific_markers() {
        assert_eq!(
            detect_from_env(&env(&[("SESSIONNAME", "Console")])).kind,
            TerminalKind::Unknown
        );
        let info = detect_from_env(&env(&[("SESSIONNAME", "Console"), ("ConEmuPID", "123")]));
        assert_eq!(info.kind, TerminalKind::ConEmu);
    }

    #[rstest]
    #[case("vscode", "xterm-256color", TerminalKind::VSCode)]
    #[case("tmux", "screen-256color", TerminalKind::Unknown)]
    #[case("tmux", "tmux-256color", TerminalKind::Unknown)]
    #[case("tmux", "xterm-kitty", TerminalKind::Kitty)]
    fn inherited_ghostty_resources_do_not_identify_the_terminal(
        #[case] program: &str,
        #[case] term: &str,
        #[case] expected: TerminalKind,
    ) {
        let snapshot = env(&[
            (
                "GHOSTTY_RESOURCES_DIR",
                "/Applications/Ghostty.app/Contents/Resources/ghostty",
            ),
            ("TERM_PROGRAM", program),
            ("TERM", term),
            ("TMUX", "synthetic-session"),
        ]);
        let info = detect_from_env(&snapshot);
        assert_eq!(info.kind, expected);
        assert_eq!(info.multiplexer.unwrap().kind, MultiplexerKind::Tmux);
        assert!(!info.raw_env_subset.contains_key("GHOSTTY_RESOURCES_DIR"));
        assert!(
            !info
                .identifiers
                .iter()
                .any(|id| id.key == "GHOSTTY_RESOURCES_DIR")
        );
    }

    #[test]
    fn ghostty_resources_alone_are_not_identity_evidence() {
        let info = detect_from_env(&env(&[("GHOSTTY_RESOURCES_DIR", "/usr/share/ghostty")]));
        assert_eq!(info.kind, TerminalKind::Unknown);
        assert!(info.detected_via.is_empty());
    }

    #[test]
    fn empty_markers_are_not_matches() {
        let info = detect_from_env(&env(&[
            ("WT_SESSION", ""),
            ("TMUX", ""),
            ("KITTY_WINDOW_ID", "42"),
        ]));
        assert_eq!(info.kind, TerminalKind::Kitty);
        assert!(info.multiplexer.is_none());
    }

    #[test]
    fn preserves_raw_versions_without_assigning_them_to_other_terminals() {
        for term in ["dumb", "xterm-kitty"] {
            let info = detect_from_env(&env(&[
                ("TERM_PROGRAM", "tmux"),
                ("TERM_PROGRAM_VERSION", "3.5"),
                ("TERM", term),
            ]));
            assert_eq!(info.term_program_version.as_deref(), Some("3.5"));
            assert_eq!(info.version, None);
        }
    }

    #[test]
    fn capture_can_be_disabled_without_hiding_match_evidence() {
        let snapshot = env(&[
            ("TERM_PROGRAM", "ghostty"),
            ("UNRELATED_SECRET", "never captured"),
        ]);
        let options = DetectOptions {
            capture_env_subset: false,
            ..DetectOptions::default()
        };
        let info = detect_with_options(&snapshot, options);
        assert!(info.raw_env_subset.is_empty());
        assert_eq!(info.identifiers.len(), 1);
        assert!(
            !detect_from_env(&snapshot)
                .raw_env_subset
                .contains_key("UNRELATED_SECRET")
        );
    }

    #[cfg(unix)]
    #[test]
    fn non_unicode_values_do_not_panic() {
        use std::os::unix::ffi::OsStringExt;
        let snapshot = EnvMap::from([(
            "TERM_PROGRAM".into(),
            std::ffi::OsString::from_vec(vec![0xff]),
        )]);
        let info = detect_from_env(&snapshot);
        assert_eq!(info.kind, TerminalKind::Unknown);
        assert_eq!(info.term_program.as_deref(), Some("\u{fffd}"));
    }

    #[cfg(windows)]
    #[test]
    fn windows_environment_keys_ignore_ascii_case() {
        let info = detect_from_env(&env(&[("term_program", "ghostty")]));
        assert_eq!(info.kind, TerminalKind::Ghostty);
    }

    /// Count actual invocations so disabled and duplicate probes cannot pass unnoticed.
    #[derive(Default)]
    struct Runner {
        outputs: BTreeMap<String, CommandOutput>,
        calls: RefCell<Vec<String>>,
    }

    impl CommandRunner for Runner {
        fn run(&self, spec: &CommandSpec) -> std::io::Result<CommandOutput> {
            let command = spec.as_command_string();
            self.calls.borrow_mut().push(command.clone());
            self.outputs
                .get(&command)
                .cloned()
                .ok_or_else(|| std::io::Error::from(std::io::ErrorKind::NotFound))
        }
    }

    #[test]
    fn default_detection_never_invokes_commands() {
        let runner = Runner::default();
        let snapshot = env(&[
            ("TMUX", "socket"),
            ("ZELLIJ", "1"),
            ("STY", "session"),
            ("TERM", "screen-256color"),
        ]);
        let info = detect_with_runner(&snapshot, DetectOptions::default(), &runner);
        assert!(runner.calls.borrow().is_empty());
        assert_eq!(info.multiplexer.unwrap().kind, MultiplexerKind::Tmux);
        assert_eq!(info.kind, TerminalKind::Unknown);
    }

    #[rstest]
    #[case("STY", MultiplexerKind::Screen, TerminalKind::Screen)]
    #[case("ZELLIJ", MultiplexerKind::Zellij, TerminalKind::Unknown)]
    #[case("TMUX", MultiplexerKind::Tmux, TerminalKind::Unknown)]
    fn separates_multiplexer_from_screen_emulation(
        #[case] marker: &str,
        #[case] mux: MultiplexerKind,
        #[case] terminal: TerminalKind,
    ) {
        let info = detect_from_env(&env(&[
            (marker, "session"),
            ("TERM", "screen.xterm-256color"),
        ]));
        assert_eq!(info.multiplexer.unwrap().kind, mux);
        assert_eq!(info.kind, terminal);
    }

    #[test]
    fn zellij_takes_precedence_over_screen() {
        let info = detect_from_env(&env(&[("ZELLIJ", "1"), ("STY", "session")]));
        assert_eq!(info.multiplexer.unwrap().kind, MultiplexerKind::Zellij);
    }

    #[test]
    fn reuses_tmux_client_probe_and_reports_command_evidence() {
        let mut runner = Runner::default();
        for (command, value) in [
            ("tmux -V", "tmux 3.5"),
            ("tmux display-message -p #{client_termname}", "xterm-kitty"),
            ("tmux display-message -p #{client_termtype}", "kitty"),
        ] {
            runner.outputs.insert(
                command.into(),
                CommandOutput {
                    stdout: value.into(),
                    stderr: String::new(),
                    status: Some(0),
                },
            );
        }
        let options = DetectOptions {
            allow_commands: true,
            ..DetectOptions::default()
        };
        // A live client's terminal also outranks a `WT_SESSION` kept from the tmux server's launch.
        let snapshot = env(&[
            ("TMUX", "socket"),
            ("TERM", "screen-256color"),
            ("WT_SESSION", "id"),
        ]);
        let info = detect_with_runner(&snapshot, options, &runner);
        assert_eq!(info.kind, TerminalKind::Kitty);
        assert_eq!(info.multiplexer.unwrap().version.as_deref(), Some("3.5"));
        assert_eq!(runner.calls.borrow().len(), 3);
        assert_eq!(info.command_probes.len(), 3);
        assert!(info.identifiers.is_empty());
        assert_eq!(
            info.detected_via,
            vec![DetectionSource::Command(
                "tmux display-message -p #{client_termname}".into()
            )]
        );
    }

    #[rstest]
    #[case(Some(1))]
    #[case(None)]
    fn failed_probes_cannot_supply_metadata(#[case] status: Option<i32>) {
        let mut runner = Runner::default();
        runner.outputs.insert(
            "zellij --version".into(),
            CommandOutput {
                stdout: "zellij 1.2.3".into(),
                stderr: "error".into(),
                status,
            },
        );
        let options = DetectOptions {
            allow_commands: true,
            ..DetectOptions::default()
        };
        let info = detect_with_runner(&env(&[("ZELLIJ", "1")]), options, &runner);
        assert_eq!(info.multiplexer.unwrap().version, None);
        assert_eq!(info.command_probes[0].status, status);
        assert_eq!(info.command_probes[0].stderr, "error");
    }

    #[rstest]
    #[case::probe_failed("tmux", "3.6a", None, Some("3.6a"), ColorSupport::TrueColor)]
    #[case::env_wins("tmux", "3.1c", Some("tmux 3.8"), Some("3.1c"), ColorSupport::Unknown)]
    #[case::gap("tmux", "", Some("tmux 3.8"), Some("3.8"), ColorSupport::Unknown)]
    #[case::inherited(
        "Apple_Terminal",
        "455.1",
        Some("tmux 3.8"),
        Some("3.8"),
        ColorSupport::Unknown
    )]
    fn tmux_probe_fills_version_without_color_evidence(
        #[case] program: &str,
        #[case] program_version: &str,
        #[case] banner: Option<&str>,
        #[case] version: Option<&str>,
        #[case] support: ColorSupport,
    ) {
        let options = DetectOptions {
            allow_commands: true,
            ..DetectOptions::default()
        };
        let mut runner = Runner::default();
        if let Some(banner) = banner {
            let output = CommandOutput {
                stdout: banner.into(),
                stderr: String::new(),
                status: Some(0),
            };
            runner.outputs.insert("tmux -V".into(), output);
        }
        let snapshot = env(&[
            ("TMUX", "session"),
            ("TERM_PROGRAM", program),
            ("TERM_PROGRAM_VERSION", program_version),
        ]);
        let info = detect_with_runner(&snapshot, options, &runner);
        assert_eq!(info.multiplexer.unwrap().version.as_deref(), version);
        assert_eq!(info.color.support, support);
        assert_eq!(info.command_probes.len(), 3);
    }

    #[test]
    fn missing_executable_is_recorded_as_a_failed_attempt() {
        let options = DetectOptions {
            allow_commands: true,
            ..DetectOptions::default()
        };
        let info = detect_with_runner(&env(&[("STY", "session")]), options, &Runner::default());
        assert_eq!(info.multiplexer.unwrap().version, None);
        assert_eq!(info.command_probes.len(), 1);
        assert!(info.command_probes[0].error.is_some());
    }

    #[rstest]
    #[case(MultiplexerKind::Tmux, "tmux 3.3a", Some("3.3a"))]
    #[case(MultiplexerKind::Tmux, "tmux next-3.6", Some("next-3.6"))]
    #[case(MultiplexerKind::Tmux, "tmux master", Some("master"))]
    #[case(MultiplexerKind::Tmux, "error connecting to server", None)]
    #[case(MultiplexerKind::Tmux, "tmux ", None)]
    #[case(MultiplexerKind::Tmux, "tmux failed", None)]
    #[case(MultiplexerKind::Zellij, "zellij 0.40.0-dev", Some("0.40.0-dev"))]
    #[case(MultiplexerKind::Zellij, "error: command failed", None)]
    #[case(
        MultiplexerKind::Screen,
        "Screen version 4.08.00 (GNU) 05-Feb-20",
        Some("4.08.00")
    )]
    #[case(MultiplexerKind::Screen, "wrong version 3.0", None)]
    fn parses_only_recognized_version_banners(
        #[case] kind: MultiplexerKind,
        #[case] banner: &str,
        #[case] expected: Option<&str>,
    ) {
        assert_eq!(parse_version(kind, banner).as_deref(), expected);
    }
}
