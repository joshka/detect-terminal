//! Color support inference. See [Color support](crate#color-support) for its limits.

use std::fmt;

use crate::detect::term_kind;
use crate::{DetectionSource, MultiplexerKind, TerminalInfo, TerminalKind};

/// First Apple Terminal build reported to render RGB sequences, from macOS 26.0 (Tahoe).
///
/// No public release is known to use builds 456 through 463. Treating them as 256-color means that
/// at worst an early Tahoe beta uses indexed colors, rather than an older build garbling RGB.
const APPLE_FIRST_TRUECOLOR_BUILD: u32 = 464;

/// First iTerm2 major version that can report itself and accepts 24-bit color.
///
/// Releases through 2.1 lack RGB support but do not set `TERM_PROGRAM_VERSION`. The 2.9 betas that
/// first set it already accept RGB.
const ITERM2_FIRST_TRUECOLOR_MAJOR: u32 = 2;

/// First xterm patch that renders RGB sequences directly by default.
///
/// Patches from 282 can accept RGB too, but substitute the nearest palette color.
const XTERM_FIRST_TRUECOLOR_PATCH: u32 = 331;

/// First tmux release that identifies itself and its version to panes.
///
/// Earlier releases can also accept RGB, but their environment does not establish the version.
const TMUX_FIRST_IDENTIFIED: (u32, u32) = (3, 2);

/// Color encodings a terminal is inferred to support, not a measured capability.
///
/// [`Unknown`](Self::Unknown) means there is not enough evidence. It does not mean that color is
/// unsupported, so each application should choose its own default. The enum is non-exhaustive.
///
/// User preferences such as `NO_COLOR` and whether output is a TTY do not affect this value.
///
/// # Exact and minimum checks
///
/// Use a `supports_*` method to decide whether a color encoding can be used. Each is true for its
/// level and every higher one. Use an `is_*` method only to ask which variant was inferred, as each
/// matches exactly one.
///
/// | Method                  | `Unknown` | `Ansi16` | `Ansi256` | `TrueColor` |
/// | ----------------------- | --------- | -------- | --------- | ----------- |
/// | `is_unknown()`          | true      | false    | false     | false       |
/// | `is_ansi16()`           | false     | true     | false     | false       |
/// | `is_ansi256()`          | false     | false    | true      | false       |
/// | `is_true_color()`       | false     | false    | false     | true        |
/// | `supports_ansi16()`     | false     | true     | true      | true        |
/// | `supports_ansi256()`    | false     | false    | true      | true        |
/// | `supports_true_color()` | false     | false    | false     | true        |
///
/// For `Unknown`, false from a `supports_*` method means that support was not inferred, not that it
/// is absent. Check [`is_unknown`](Self::is_unknown) first to apply a different default.
///
/// ```
/// use detect_terminal::ColorSupport;
///
/// // A truecolor terminal can use the 256-color palette, but that is not its inferred variant.
/// assert!(ColorSupport::TrueColor.supports_ansi256());
/// assert!(!ColorSupport::TrueColor.is_ansi256());
///
/// // Nothing is inferred for an unknown terminal.
/// assert!(!ColorSupport::Unknown.supports_ansi16());
/// assert!(ColorSupport::Unknown.is_unknown());
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ColorSupport {
    /// The available hints do not establish color support.
    Unknown,
    /// The 16 ANSI colors, such as on the Linux console.
    Ansi16,
    /// The 256-color indexed palette, without reliable RGB support.
    Ansi256,
    /// 24-bit RGB colors are accepted, though tmux can convert them for its outer terminal.
    TrueColor,
}

impl ColorSupport {
    /// Returns whether there is not enough evidence to infer color support.
    ///
    /// This does not mean that color is unsupported.
    #[must_use]
    pub const fn is_unknown(self) -> bool {
        matches!(self, Self::Unknown)
    }

    /// Returns whether the inferred support is exactly the 16 ANSI colors.
    ///
    /// False for variants with more colors; use [`supports_ansi16`](Self::supports_ansi16) to
    /// include them.
    #[must_use]
    pub const fn is_ansi16(self) -> bool {
        matches!(self, Self::Ansi16)
    }

    /// Returns whether the inferred support is exactly the 256-color palette.
    ///
    /// False for [`TrueColor`](Self::TrueColor); use [`supports_ansi256`](Self::supports_ansi256)
    /// to include it.
    #[must_use]
    pub const fn is_ansi256(self) -> bool {
        matches!(self, Self::Ansi256)
    }

    /// Returns whether 24-bit RGB colors are inferred to be accepted.
    ///
    /// False for [`Unknown`](Self::Unknown), where the terminal might still accept RGB.
    #[must_use]
    pub const fn is_true_color(self) -> bool {
        matches!(self, Self::TrueColor)
    }

    /// Returns whether at least the 16 ANSI colors are inferred to be supported.
    ///
    /// False for [`Unknown`](Self::Unknown), where the terminal might still support them.
    #[must_use]
    pub const fn supports_ansi16(self) -> bool {
        matches!(self, Self::Ansi16 | Self::Ansi256 | Self::TrueColor)
    }

    /// Returns whether at least the 256-color palette is inferred to be supported.
    ///
    /// False for [`Unknown`](Self::Unknown), where the terminal might still support it.
    #[must_use]
    pub const fn supports_ansi256(self) -> bool {
        matches!(self, Self::Ansi256 | Self::TrueColor)
    }

    /// Returns whether 24-bit RGB colors are inferred to be accepted.
    ///
    /// Currently equivalent to [`is_true_color`](Self::is_true_color), as no variant has more
    /// colors. False for [`Unknown`](Self::Unknown), where the terminal might still accept RGB.
    #[must_use]
    pub const fn supports_true_color(self) -> bool {
        matches!(self, Self::TrueColor)
    }
}

impl fmt::Display for ColorSupport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Unknown => "unknown",
            Self::Ansi16 => "ansi16",
            Self::Ansi256 => "ansi256",
            Self::TrueColor => "truecolor",
        })
    }
}

/// Inferred color support and its evidence, separate from terminal identity evidence.
///
/// See [Color support](crate#color-support) for the rules.
///
/// # Example
///
/// ```
/// use detect_terminal::{ColorSupport, EnvMap, detect_from_env};
///
/// let env = EnvMap::from([
///     ("TERM_PROGRAM".into(), "Apple_Terminal".into()),
///     ("TERM_PROGRAM_VERSION".into(), "455.1".into()),
/// ]);
/// assert_eq!(detect_from_env(&env).color.support, ColorSupport::Ansi256);
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColorInfo {
    /// Inferred color support.
    pub support: ColorSupport,

    /// Evidence for the inference, empty when support is unknown.
    ///
    /// The raw values are in [`TerminalInfo`], including [`TerminalInfo::colorterm`].
    pub inferred_via: Vec<DetectionSource>,
}

impl ColorInfo {
    /// Start without a claim about color support.
    pub(crate) fn unknown() -> Self {
        Self::from_env(ColorSupport::Unknown, &[])
    }

    /// Keep the inference and the variables that support it together.
    fn from_env(support: ColorSupport, keys: &[&str]) -> Self {
        let inferred_via = keys
            .iter()
            .map(|key| DetectionSource::EnvVar((*key).into()))
            .collect();
        Self {
            support,
            inferred_via,
        }
    }
}

/// Infer color support after terminal identity and raw hints have been assigned.
pub(crate) fn infer_color(info: &TerminalInfo) -> ColorInfo {
    if tmux_accepts_truecolor(info) {
        let keys = ["TMUX", "TERM_PROGRAM", "TERM_PROGRAM_VERSION"];
        return ColorInfo::from_env(ColorSupport::TrueColor, &keys);
    }
    if hints_may_describe_another_terminal(info) {
        return ColorInfo::unknown();
    }

    let is_apple = info.kind == TerminalKind::AppleTerminal;
    let major = info.version.as_deref().and_then(leading_integer);
    if is_apple && let Some(build) = major {
        let keys = ["TERM_PROGRAM", "TERM_PROGRAM_VERSION"];
        let support = if build < APPLE_FIRST_TRUECOLOR_BUILD {
            ColorSupport::Ansi256
        } else {
            ColorSupport::TrueColor
        };
        return ColorInfo::from_env(support, &keys);
    }

    // Every mintty release that sets `TERM_PROGRAM`, its only marker, accepts RGB.
    if matches!(
        info.kind,
        TerminalKind::Mintty | TerminalKind::WindowsTerminal
    ) {
        return ColorInfo {
            support: ColorSupport::TrueColor,
            inferred_via: info.detected_via.clone(),
        };
    }
    if info.kind == TerminalKind::ITerm2
        && major.is_some_and(|major| major >= ITERM2_FIRST_TRUECOLOR_MAJOR)
    {
        let keys = ["TERM_PROGRAM", "TERM_PROGRAM_VERSION"];
        return ColorInfo::from_env(ColorSupport::TrueColor, &keys);
    }

    if xterm_patch(info).is_some_and(|patch| patch >= XTERM_FIRST_TRUECOLOR_PATCH) {
        return ColorInfo::from_env(ColorSupport::TrueColor, &["XTERM_VERSION"]);
    }

    let advertises_truecolor = info.colorterm.as_deref().is_some_and(|value| {
        value.eq_ignore_ascii_case("truecolor") || value.eq_ignore_ascii_case("24bit")
    });
    if advertises_truecolor {
        return ColorInfo::from_env(ColorSupport::TrueColor, &["COLORTERM"]);
    }

    if term_implies_truecolor(info) {
        return ColorInfo::from_env(ColorSupport::TrueColor, &["TERM"]);
    }

    // An Apple Terminal of unknown age cannot be assumed to honor a configured `TERM`.
    let term = info.term.as_deref().unwrap_or_default();
    if !is_apple && term.to_ascii_lowercase().ends_with("-direct") {
        return ColorInfo::from_env(ColorSupport::TrueColor, &["TERM"]);
    }

    if names_linux_console(info) {
        return ColorInfo::from_env(ColorSupport::Ansi16, &["TERM"]);
    }
    ColorInfo::unknown()
}

/// Whether `TERM` names the Linux console and no other hint names an application.
///
/// The kernel parses indexed and RGB sequences, but reduces them to its 16 colors.
fn names_linux_console(info: &TerminalInfo) -> bool {
    let program = info.term_program.as_deref().unwrap_or_default();
    info.kind == TerminalKind::Unknown
        && program.is_empty()
        && info
            .term
            .as_deref()
            .is_some_and(|term| term.eq_ignore_ascii_case("linux"))
}

/// Whether `TERM` names the detected application, and that application accepts RGB.
///
/// SSH forwards `TERM` but not usually `COLORTERM`, so this is often the only color hint on a
/// remote host. Requiring the same kind avoids trusting a `TERM` configured in some other
/// application. Add a kind only with evidence, as recorded in docs/terminal-environments.md.
fn term_implies_truecolor(info: &TerminalInfo) -> bool {
    let accepts_rgb = matches!(
        info.kind,
        TerminalKind::Alacritty
            | TerminalKind::Contour
            | TerminalKind::Foot
            | TerminalKind::Ghostty
            | TerminalKind::Kitty
            | TerminalKind::Rex
            | TerminalKind::Rio
            | TerminalKind::St
            | TerminalKind::WezTerm
    );
    accepts_rgb && info.term.as_deref().and_then(term_kind) == Some(info.kind)
}

/// Whether the detected tmux supplied the program hints and is known to accept RGB.
///
/// A terminal launched from a tmux pane can inherit `TMUX`, but replaces `TERM_PROGRAM` if it sets
/// one. Requiring tmux's own value also ties the version to tmux.
fn tmux_accepts_truecolor(info: &TerminalInfo) -> bool {
    let Some(mux) = &info.multiplexer else {
        return false;
    };
    // A version known only from a probe may belong to a tmux that does not own this environment.
    let version_is_from_env = info.term_program.as_deref() == Some("tmux")
        && info
            .term_program_version
            .as_deref()
            .is_some_and(|version| !version.is_empty());
    let version = mux.version.as_deref().and_then(tmux_version);
    mux.kind == MultiplexerKind::Tmux
        && version_is_from_env
        && info.term.as_deref() != Some("dumb")
        && version.is_some_and(|version| version >= TMUX_FIRST_IDENTIFIED)
}

/// Patch number from `XTERM_VERSION`, when that variable identified the terminal.
///
/// The value is a vendor name and patch, such as `XTerm(414)`. Vendors can change the name.
fn xterm_patch(info: &TerminalInfo) -> Option<u32> {
    let marker = info
        .identifiers
        .iter()
        .find(|identifier| identifier.key == "XTERM_VERSION")?;
    let (_, patch) = marker.value.strip_suffix(')')?.rsplit_once('(')?;
    patch.parse().ok()
}

/// Parse a tmux release such as `3.6a`; development versions such as `next-3.7` are not releases.
fn tmux_version(version: &str) -> Option<(u32, u32)> {
    let (major, minor) = version.split_once('.')?;
    let minor = minor.trim_end_matches(|c: char| c.is_ascii_lowercase());
    Some((major.parse().ok()?, minor.parse().ok()?))
}

/// Multiplexers, their emulation families, and `TERM=dumb` sessions can inherit outer hints.
///
/// `TERM` is checked separately because it names emulation, so it does not select a multiplexer.
fn hints_may_describe_another_terminal(info: &TerminalInfo) -> bool {
    let term = info.term.as_deref().unwrap_or_default();
    let term = term.to_ascii_lowercase();
    let family = term.split(['-', '.']).next().unwrap_or_default();
    info.multiplexer.is_some() || matches!(family, "tmux" | "screen" | "dumb")
}

/// Parse the part of a dotted version before its first dot.
fn leading_integer(version: &str) -> Option<u32> {
    version.split('.').next()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;
    use rstest::rstest;

    use super::*;
    use crate::{DetectOptions, EnvMap, detect_from_env, detect_with_options};

    /// Detect color from a controlled environment.
    fn color(pairs: &[(&str, &str)]) -> ColorInfo {
        let env: EnvMap = pairs
            .iter()
            .map(|(key, value)| ((*key).into(), (*value).into()))
            .collect();
        detect_from_env(&env).color
    }

    #[rstest]
    #[case::unknown(ColorSupport::Unknown, [true, false, false, false])]
    #[case::ansi16(ColorSupport::Ansi16, [false, true, false, false])]
    #[case::ansi256(ColorSupport::Ansi256, [false, false, true, false])]
    #[case::true_color(ColorSupport::TrueColor, [false, false, false, true])]
    fn predicates_match_one_variant(#[case] support: ColorSupport, #[case] expected: [bool; 4]) {
        let actual = [
            support.is_unknown(),
            support.is_ansi16(),
            support.is_ansi256(),
            support.is_true_color(),
        ];
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::unknown(ColorSupport::Unknown, [false, false, false])]
    #[case::ansi16(ColorSupport::Ansi16, [true, false, false])]
    #[case::ansi256(ColorSupport::Ansi256, [true, true, false])]
    #[case::true_color(ColorSupport::TrueColor, [true, true, true])]
    fn supports_includes_higher_levels(#[case] support: ColorSupport, #[case] expected: [bool; 3]) {
        let actual = [
            support.supports_ansi16(),
            support.supports_ansi256(),
            support.supports_true_color(),
        ];
        assert_eq!(actual, expected);
    }

    #[rstest]
    #[case::old("447.1", ColorSupport::Ansi256)]
    #[case::macos_15("455.1", ColorSupport::Ansi256)]
    #[case::below_cutoff("463.9", ColorSupport::Ansi256)]
    #[case::macos_26_0("464", ColorSupport::TrueColor)]
    #[case::macos_26_1("465", ColorSupport::TrueColor)]
    #[case::macos_26_2("466", ColorSupport::TrueColor)]
    #[case::dotted("470.2", ColorSupport::TrueColor)]
    fn known_apple_builds_do_not_depend_on_colorterm(
        #[case] version: &str,
        #[case] support: ColorSupport,
        #[values(None, Some(""), Some("truecolor"))] colorterm: Option<&str>,
    ) {
        let mut pairs = vec![
            ("TERM_PROGRAM", "Apple_Terminal"),
            ("TERM_PROGRAM_VERSION", version),
            ("TERM", "xterm-256color"),
        ];
        pairs.extend(colorterm.map(|value| ("COLORTERM", value)));
        let expected = ColorInfo::from_env(support, &["TERM_PROGRAM", "TERM_PROGRAM_VERSION"]);
        assert_eq!(color(&pairs), expected);
    }

    #[rstest]
    fn unparsable_apple_builds_rely_on_colorterm(
        #[values("", "unknown", "470beta", "99999999999")] version: &str,
    ) {
        let pairs = [
            ("TERM_PROGRAM", "Apple_Terminal"),
            ("TERM_PROGRAM_VERSION", version),
            ("TERM", "xterm-direct"),
        ];
        assert_eq!(color(&pairs), ColorInfo::unknown());

        let mut pairs = pairs.to_vec();
        pairs.push(("COLORTERM", "truecolor"));
        let expected = ColorInfo::from_env(ColorSupport::TrueColor, &["COLORTERM"]);
        assert_eq!(color(&pairs), expected);
    }

    #[test]
    fn apple_without_a_version_is_unknown() {
        let pairs = [("TERM_PROGRAM", "Apple_Terminal")];
        assert_eq!(color(&pairs), ColorInfo::unknown());
    }

    #[rstest]
    #[case("COLORTERM", "truecolor")]
    #[case("COLORTERM", "24BIT")]
    #[case("TERM", "xterm-direct")]
    fn generic_truecolor_hints(#[case] key: &str, #[case] value: &str) {
        let expected = ColorInfo::from_env(ColorSupport::TrueColor, &[key]);
        assert_eq!(color(&[(key, value)]), expected);
    }

    /// SSH commonly forwards `TERM` alone.
    #[rstest]
    #[case("xterm-ghostty")]
    #[case("xterm-kitty")]
    #[case("xterm-rex")]
    #[case("xterm-rio")]
    #[case("rio")]
    #[case("alacritty")]
    #[case("contour")]
    #[case("foot")]
    #[case("foot-extra")]
    #[case("st")]
    #[case("st-256color")]
    #[case("wezterm")]
    fn application_term_implies_truecolor(#[case] term: &str) {
        let expected = ColorInfo::from_env(ColorSupport::TrueColor, &["TERM"]);
        assert_eq!(color(&[("TERM", term)]), expected);
        for multiplexer in ["TMUX", "ZELLIJ", "STY"] {
            let pairs = [("TERM", term), (multiplexer, "session")];
            assert_eq!(color(&pairs), ColorInfo::unknown());
        }
    }

    #[rstest]
    #[case::other_program("TERM_PROGRAM", "Hyper", "xterm-kitty")]
    #[case::old_iterm2("TERM_PROGRAM", "iTerm.app", "alacritty")]
    #[case::other_marker("KITTY_WINDOW_ID", "1", "alacritty")]
    #[case::generic_term("TERM_PROGRAM", "ghostty", "xterm-256color")]
    fn application_term_must_match_the_detected_terminal(
        #[case] key: &str,
        #[case] value: &str,
        #[case] term: &str,
    ) {
        assert_eq!(color(&[(key, value), ("TERM", term)]), ColorInfo::unknown());
    }

    #[test]
    fn linux_console_has_16_colors() {
        let expected = ColorInfo::from_env(ColorSupport::Ansi16, &["TERM"]);
        assert_eq!(color(&[("TERM", "linux")]), expected);
    }

    #[rstest]
    #[case("TERM_PROGRAM", "Hyper")]
    #[case("TERM_PROGRAM", "NewTerminal")]
    #[case("KITTY_WINDOW_ID", "1")]
    #[case("TMUX", "session")]
    fn linux_term_does_not_limit_another_terminal(#[case] key: &str, #[case] value: &str) {
        assert_eq!(
            color(&[("TERM", "linux"), (key, value)]),
            ColorInfo::unknown()
        );
    }

    #[rstest]
    #[case("COLORTERM", "")]
    #[case("COLORTERM", "1")]
    #[case("COLORTERM", "not-truecolor")]
    #[case("TERM", "xterm-256color")]
    #[case("TERM", "xterm-indirect")]
    #[case("TERM", "rxvt-unicode-256color")]
    fn weak_hints_are_unknown(#[case] key: &str, #[case] value: &str) {
        assert_eq!(color(&[(key, value)]), ColorInfo::unknown());
    }

    #[rstest]
    #[case("TMUX", "session")]
    #[case("ZELLIJ", "0")]
    #[case("STY", "session")]
    #[case("TERM", "tmux-direct")]
    #[case("TERM", "screen.xterm-256color")]
    #[case("TERM", "dumb")]
    fn possibly_inherited_hints_are_unknown(#[case] key: &str, #[case] value: &str) {
        let mut pairs = vec![
            ("TERM_PROGRAM", "Apple_Terminal"),
            ("TERM_PROGRAM_VERSION", "470.2"),
            ("COLORTERM", "truecolor"),
        ];
        pairs.push((key, value));
        assert_eq!(color(&pairs), ColorInfo::unknown());
    }

    #[rstest]
    #[case("3.1c", None, ColorSupport::Unknown)]
    #[case("3.2", None, ColorSupport::TrueColor)]
    #[case("3.5a", None, ColorSupport::TrueColor)]
    #[case("3.6a", Some("screen-256color"), ColorSupport::TrueColor)]
    #[case("3.10", Some("tmux-256color"), ColorSupport::TrueColor)]
    #[case("4.0", None, ColorSupport::TrueColor)]
    #[case("3.8", Some("dumb"), ColorSupport::Unknown)]
    #[case("next-3.7", None, ColorSupport::Unknown)]
    #[case("", None, ColorSupport::Unknown)]
    fn tmux_support_depends_on_its_version(
        #[case] version: &str,
        #[case] term: Option<&str>,
        #[case] support: ColorSupport,
    ) {
        let mut pairs = vec![
            ("TMUX", "session"),
            ("TERM_PROGRAM", "tmux"),
            ("TERM_PROGRAM_VERSION", version),
            ("COLORTERM", "truecolor"),
        ];
        pairs.extend(term.map(|value| ("TERM", value)));
        let keys: &[&str] = match support {
            ColorSupport::TrueColor => &["TMUX", "TERM_PROGRAM", "TERM_PROGRAM_VERSION"],
            _ => &[],
        };
        assert_eq!(color(&pairs), ColorInfo::from_env(support, keys));
    }

    #[rstest]
    #[case("WT_SESSION", "session")]
    #[case("TERM_PROGRAM", "WindowsTerminal")]
    #[case("TERM_PROGRAM", "mintty")]
    fn product_support_reuses_identity_evidence(#[case] key: &str, #[case] value: &str) {
        let expected = ColorInfo::from_env(ColorSupport::TrueColor, &[key]);
        assert_eq!(color(&[(key, value)]), expected);
    }

    #[rstest]
    #[case("1.0.0", ColorSupport::Unknown)]
    #[case("2.9.20160422", ColorSupport::TrueColor)]
    #[case("3.0", ColorSupport::TrueColor)]
    #[case("3.6.5", ColorSupport::TrueColor)]
    #[case("", ColorSupport::Unknown)]
    fn iterm2_support_depends_on_its_version(#[case] version: &str, #[case] support: ColorSupport) {
        let pairs = [
            ("TERM_PROGRAM", "iTerm.app"),
            ("TERM_PROGRAM_VERSION", version),
        ];
        let keys: &[&str] = match support {
            ColorSupport::TrueColor => &["TERM_PROGRAM", "TERM_PROGRAM_VERSION"],
            _ => &[],
        };
        assert_eq!(color(&pairs), ColorInfo::from_env(support, keys));
    }

    #[rstest]
    #[case("XTerm(330)", ColorSupport::Unknown)]
    #[case("XTerm(331)", ColorSupport::TrueColor)]
    #[case("XTerm(414)", ColorSupport::TrueColor)]
    #[case("Vendor (build 2)(414)", ColorSupport::TrueColor)]
    #[case("XTerm", ColorSupport::Unknown)]
    #[case("XTerm()", ColorSupport::Unknown)]
    #[case("XTerm(414", ColorSupport::Unknown)]
    #[case("414", ColorSupport::Unknown)]
    fn xterm_support_depends_on_its_patch(#[case] version: &str, #[case] support: ColorSupport) {
        let pairs = [("XTERM_VERSION", version), ("TERM", "xterm-256color")];
        let keys: &[&str] = match support {
            ColorSupport::TrueColor => &["XTERM_VERSION"],
            _ => &[],
        };
        assert_eq!(color(&pairs), ColorInfo::from_env(support, keys));
    }

    /// A terminal started from xterm inherits its version.
    #[rstest]
    #[case("TERM_PROGRAM", "Hyper")]
    #[case("TERM_PROGRAM", "NewTerminal")]
    #[case("KONSOLE_VERSION", "250800")]
    #[case("TMUX", "session")]
    #[case("TERM", "dumb")]
    fn inherited_xterm_version_is_not_color_evidence(#[case] key: &str, #[case] value: &str) {
        let pairs = [("XTERM_VERSION", "XTerm(414)"), (key, value)];
        assert_eq!(color(&pairs), ColorInfo::unknown());
    }

    #[rstest]
    #[case("TMUX", "session")]
    #[case("TERM", "dumb")]
    fn product_hints_can_be_inherited(#[case] key: &str, #[case] value: &str) {
        for marker in [("WT_SESSION", "session"), ("TERM_PROGRAM", "mintty")] {
            assert_eq!(color(&[marker, (key, value)]), ColorInfo::unknown());
        }
    }

    #[test]
    fn inference_does_not_require_diagnostic_capture() {
        let env = EnvMap::from([("COLORTERM".into(), "truecolor".into())]);
        let options = DetectOptions {
            capture_env_subset: false,
            ..DetectOptions::default()
        };
        let info = detect_with_options(&env, options);
        assert_eq!(info.color.support, ColorSupport::TrueColor);
        assert_eq!(info.colorterm.as_deref(), Some("truecolor"));
        assert!(info.raw_env_subset.is_empty());
        assert!(info.detected_via.is_empty());
    }
}
