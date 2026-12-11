# Terminal environment fixtures

These fixtures model child process environments assembled by terminal source code. UUIDs, process
IDs, pane IDs, and versions in the tests are representative values in the formats used upstream.
They are not captures from a running Windows or Linux machine. Source links are pinned to commits.

| Terminal         | Source                   | Main fixture marker      |
| ---------------- | ------------------------ | ------------------------ |
| Windows Terminal | [connection][wt]         | `WT_SESSION`             |
| WezTerm          | [config][wez-config]     | `TERM_PROGRAM=WezTerm`   |
| Alacritty        | [PTY][alacritty-pty]     | `TERM=alacritty`         |
| Kitty            | [child][kitty-child]     | `KITTY_WINDOW_ID`        |
| Tilix            | [environment][tilix-env] | `TILIX_ID`               |
| GNOME Terminal   | [screen][gnome-screen]   | `GNOME_TERMINAL_SERVICE` |
| Konsole          | [session][konsole]       | `KONSOLE_VERSION`        |
| foot             | [slave][foot-slave]      | `TERM=foot`              |
| Terminator       | [terminal][terminator]   | `TERMINATOR_UUID`        |
| ConEmu           | [environment][conemu]    | `ConEmuPID`              |
| Cmder            | [launcher][cmder-launch] | `CMDER_ROOT`             |
| mintty           | [child][mintty-child]    | `TERM_PROGRAM=mintty`    |
| Contour          | [config][contour-env]    | `TERM_PROGRAM=contour`   |
| Orca             | [PTY][orca-env]          | `TERM_PROGRAM=Orca`      |
| Rex              | Recorded session         | `TERM_PROGRAM=rex`       |
| Zed              | [terminal][zed-env]      | `TERM_PROGRAM=zed`       |

## Apple Terminal color

Terminal.app's `TERM_PROGRAM_VERSION` is its build. These are third-party reports, not captures made
by this project. A reported `COLORTERM` could have been exported by the user, though build 466's
[capture][apple-466] shows it among Terminal's other variables.

| Build | macOS        | RGB rendering                                | `COLORTERM`                  |
| ----- | ------------ | -------------------------------------------- | ---------------------------- |
| 455.1 | 15.8         | [Misrenders][apple-455], sampled             | Unset                        |
| 464   | 26.0 (Tahoe) | [Renders][apple-464], checked by eye         | [`truecolor`][apple-464-env] |
| 466   | 26.2–26.3    | Disputed: [no][apple-zsh], [yes][apple-raku] | [`truecolor`][apple-466]     |
| 470.2 | 26           | [Renders][apple-470], gradient test          | `truecolor` reported         |

Build 466's negative report gives no method. No public release was found using builds 456 through
463. The detector treats every build before 464 as 256-color, so at worst an early Tahoe beta uses
indexed colors. Build 464 is the first reported to work; 470 is the first uncontested.

[apple-455]: https://github.com/vshylov/mindfork-rs/pull/716
[apple-464]: https://github.com/ratatui/ratatui/issues/1972
[apple-464-env]: https://github.com/iwadon/terse/blob/main/docs/research/terminal-inspection.md
[apple-466]: https://github.com/kishankalandoor/DevOps/blob/main/env.html
[apple-470]: https://github.com/OmarMusayev/terminaltui/blob/main/src/style/colors.ts
[apple-raku]: https://github.com/japhb/Terminal-Capabilities/commit/0393e87db4d0c33f211c65fa3cc04467741ebd33
[apple-zsh]: https://www.zsh.org/mla/workers/2026/msg00252.html

## Other color evidence

- `TERM=xterm` and `TERM=xterm-256color` are not color evidence. Terminals with and without RGB
  support use them, including Terminal.app on both sides of its cutoff.
- tmux 3.2 first sets `TERM_PROGRAM=tmux` and its version for panes; 3.6 also
  [sets `COLORTERM=truecolor`][tmux-env]. Local checks of 3.2, 3.3a, 3.4, 3.5a, and 3.8 with
  simulated outer environments passed RGB through for Ghostty and converted it to indexed color for
  a plain `xterm-256color` client.
- The terminfo entries for [Contour][contour-tc], [foot][foot-tc], [Ghostty][ghostty-tc],
  [Kitty][kitty-tc], [Rio][rio-tc], and [WezTerm][wez-tc] include `Tc`, the extension that
  advertises RGB support. The `xterm-rex` entry embedded in Rex's server binary does too.
- Contour [parses RGB sequences][contour-rgb] in its first release, 0.1.0, before its terminfo entry
  gained `Tc`.
- st [parses RGB sequences][st-rgb] since 0.5 (2014), and its `st-256color` default inherits
  [`Tc`][st-tc]. Releases through 0.4.1 (2013) use the same `TERM`, but
  [handle only indexed color][st-old] after SGR 38 and then read the RGB values as separate
  attributes. st reports no version, so the two cannot be told apart. The detector accepts being
  wrong for those releases because reporting `Unknown` would withhold a correct answer from every
  release since.
- xterm [renders RGB directly][xterm-direct] since patch 331 (2017), where its `directColor`
  resource and [build option][xterm-build] default to on. With either off, it uses the nearest
  palette color. It has [set `XTERM_VERSION`][xterm-version] since patch 202 (2005). In a local
  check of patch 407, a color query returned the exact RGB value sent, or a palette index with
  `directColor` off. An inherited `COLORTERM` did not reach its shell.
- The Linux console [parses indexed and RGB sequences][linux-color] but reduces them to 16 colors.
- Alacritty's plain `alacritty` entry does not include `Tc`, but Alacritty has
  [set `COLORTERM=truecolor`][alacritty-color] since 0.2.1.
- mintty [parses RGB sequences][mintty-color] in every tagged release since 2.0.1 (2015). It first
  [set `TERM_PROGRAM`][mintty-program] in 3.1.5 (2020), so any mintty identified by that marker
  supports RGB.
- The termstandard list says Windows Terminal supports [24-bit color][wt-color].
- iTerm2 [parses RGB sequences][iterm-color] in every tagged build since the 2.9 betas (2015). It
  first [set `TERM_PROGRAM_VERSION`][iterm-version] during those betas, in 2.9.20160422. Releases
  through 2.1.1 have no RGB support and set only `TERM_PROGRAM`, so a missing version is
  inconclusive.

[alacritty-color]: https://github.com/alacritty/alacritty/blob/3eb15387addf2861e07fbc02c3aa628725199333/CHANGELOG.md#version-021
[contour-rgb]: https://github.com/contour-terminal/contour/blob/v0.1.0/src/terminal/Sequencer.cpp#L208
[contour-tc]: https://github.com/contour-terminal/contour/blob/6adc5717cd2aa64a9c3efff6b8599dd1b5b501c7/src/vtbackend/vt/Capabilities.cpp#L65
[foot-tc]: https://codeberg.org/dnkl/foot/src/commit/87aac8708d56e53919d8e2a79318293233a49b01/foot.info
[ghostty-tc]: https://github.com/ghostty-org/ghostty/blob/358818ebddb9e4d0bcfb16fb2d3f559cb7c70257/src/terminfo/ghostty.zig#L68-L71
[kitty-tc]: https://github.com/kovidgoyal/kitty/blob/47caef8823e8ac32653eba950121a6a6104f3f79/kitty/terminfo.py#L57-L58
[linux-color]: https://github.com/torvalds/linux/blob/5d1d814408c1c8e797031eac8ddd40de1a9e8e93/drivers/tty/vt/vt.c#L1768-L1843
[rio-tc]: https://github.com/raphamorim/rio/blob/353efbccb8e19ac38a340d295027ab119c9163f9/misc/rio.terminfo
[wez-tc]: https://github.com/wezterm/wezterm/blob/01821526971234923bc13a67bb3296556b56260f/termwiz/data/wezterm.terminfo
[iterm-color]: https://github.com/gnachman/iTerm2/blob/v2.9.20160422/sources/VT100Terminal.m#L703-L756
[iterm-version]: https://github.com/gnachman/iTerm2/blob/v2.9.20160422/sources/PTYSession.m#L1317-L1319
[mintty-color]: https://github.com/mintty/mintty/commit/8e1f4c260b5e1b3311caf10e826d87c85b3c9433
[mintty-program]: https://github.com/mintty/mintty/commit/13e03acdda27e4ed9ed086bde141d39a62117dab
[st-old]: https://git.suckless.org/st/commit/8dde8cde41caa311718d2b990ea3356272ee25ee.html
[st-rgb]: https://git.suckless.org/st/file/st.c.html
[st-tc]: https://git.suckless.org/st/file/st.info.html
[tmux-env]: https://github.com/tmux/tmux/blob/3.6/environ.c
[xterm-build]: https://github.com/ThomasDickey/xterm-snapshots/blob/xterm-331/configure.in#L455
[xterm-direct]: https://github.com/ThomasDickey/xterm-snapshots/blob/xterm-331/charproc.c#L1824
[xterm-version]: https://github.com/ThomasDickey/xterm-snapshots/blob/xterm-331/main.c#L4381
[wt-color]: https://github.com/termstandard/colors

## Windows Terminal

Its [connection code][wt] adds `WT_SESSION` as a GUID and `WT_PROFILE_ID` as a braced GUID, then
passes both through `WSLENV`. Detection selects Windows Terminal from a nonempty `WT_SESSION`.

Because `WSLENV` carries `WT_SESSION` into WSL, a Linux terminal launched from a WSL shell can
inherit it. Markers of those terminals are therefore checked first, and a `TERM` that belongs to one
application, such as `foot`, also wins. `TERM=xterm-256color` does not, because Windows Terminal
sessions can use it too.

When Windows Terminal [attaches as the default console host][wt-default] after the shell starts, it
cannot inject `WT_SESSION` into that already-running process. Detection then returns `Unknown` or a
`TERM` emulation family if no other marker matches. `TERM_PROGRAM=WindowsTerminal` is a
[user-configured profile value][wt-profile], not a variable injected by this connection path.

## WezTerm

Its [config][wez-config] sets `TERM_PROGRAM=WezTerm`, a version, `COLORTERM=truecolor`, and
configured `TERM`; [pane creation][wez-pane] adds `WEZTERM_PANE`. Windows and WSL receive `WSLENV`
entries for the terminal variables. The fixture uses the default `TERM=xterm-256color`, but the
program marker makes detection select WezTerm rather than Xterm. Users can opt in to
[`TERM=wezterm`][wez-term], which still identifies WezTerm when the program marker is lost, for
example over SSH.

`WEZTERM_VERSION` is not a marker. WezTerm's source uses it only as
[metadata in a recording's header][wez-record], not in the environment of child processes.

## Alacritty

Its [PTY setup][alacritty-pty] sets `COLORTERM=truecolor` and `TERM=alacritty` only when that
terminfo entry exists. Otherwise it uses `TERM=xterm-256color`. Its [Unix IPC code][alacritty-ipc]
can add `ALACRITTY_SOCKET`. With no socket or program marker, that fallback makes detection return
Xterm; Alacritty is not identifiable from the shared terminfo name.

## Kitty

Its [child setup][kitty-child] adds `KITTY_PID`, configured `TERM`, and `COLORTERM=truecolor`;
[window creation][kitty-window] adds `KITTY_WINDOW_ID`. It removes inherited `VTE_VERSION` before
launching children. The fixture selects Kitty from `KITTY_WINDOW_ID`.

## Tilix

Its [environment assembly][tilix-env] adds `TILIX_ID`, `TERM=xterm-256color`, and numeric
`VTE_VERSION`, then [copies many parent variables][tilix-inherit]. `TILIX_ID` wins over an inherited
`WT_SESSION`, but a marker checked earlier, such as `KITTY_WINDOW_ID`, would win over `TILIX_ID`.
This is a possible inherited-variable outcome, not a live observation.

## GNOME Terminal

Its [screen setup][gnome-screen] adds `GNOME_TERMINAL_SERVICE` and `GNOME_TERMINAL_SCREEN` after
removing inherited variables including `WT_SESSION`, `TMUX`, `STY`, `TERM`, and `VTE_VERSION`; see
its [filters][gnome-filters]. The fixture selects GNOME Terminal from the service marker.

## Konsole

Its [session setup][konsole] adds numeric `KONSOLE_VERSION` to the profile environment. The
fixture's six-digit value follows the source's version format and selects Konsole before the
fixture's `TERM=xterm-256color` value.

## foot

Its [slave setup][foot-slave] sets configured `TERM` and `COLORTERM=truecolor`. The
[build default][foot-default] changes from `foot` to `xterm-256color` without foot terminfo. With
only that shared `TERM`, detection returns Xterm rather than foot.

## Terminator

Its [terminal setup][terminator] adds configured `TERM`, `COLORTERM`, and `TERMINATOR_UUID`. The
fixture selects Terminator from its UUID rather than the shared `TERM` value.

## ConEmu

Its [environment setup][conemu] sets `ConEmuHWND` as a hexadecimal handle and `ConEmuPID` as a
decimal process ID. The fixture selects ConEmu from the process ID. If `CMDER_ROOT` remains set from
an earlier Cmder session, detection selects Cmder first. This is a possible inherited-variable
outcome, not a live observation.

ConEmu's hook [handles RGB sequences][conemu-rgb], but the window renders them only with its
TrueColor setting, which is [on by default][conemu-truecolor]. No variable was found that reports
the setting. `ConEmuANSI` [reports ANSI processing][conemu-ansi] instead, so it is not color
evidence.

## Cmder

Its [launcher][cmder-launch] sets `CMDER_ROOT` before starting ConEmu; its [init script][cmder-init]
can also set the root. A Cmder session can carry both Cmder and ConEmu markers. The fixture selects
Cmder because `CMDER_ROOT` precedes `ConEmuPID`.

Cmder also [supports Windows Terminal][cmder-wt], where its init script sets `CMDER_ROOT`. Detection
checks `WT_SESSION` first so that setup reports Windows Terminal. The cost is that Cmder or ConEmu
started from a Windows Terminal shell can inherit `WT_SESSION` and be reported as Windows Terminal.

## mintty

Its [child setup][mintty-child] sets configured `TERM`, `TERM_PROGRAM=mintty`, and
`TERM_PROGRAM_VERSION`. The fixture selects mintty from the program marker. The source cautions that
environment identity can be unreliable.

## Contour

Its [default settings][contour-env] set `TERM_PROGRAM=contour` and `TERM_PROGRAM_VERSION`, replacing
inherited values. `COLORTERM=truecolor` and `TERM` are set unless configured; `TERM` is `contour`
when that terminfo entry is installed and otherwise usually `xterm-256color`.

## Orca and Zed

Both applications set `TERM_PROGRAM`, `TERM_PROGRAM_VERSION`, `TERM=xterm-256color`, and
`COLORTERM=truecolor` on top of the environment they were started with: see [Orca][orca-env] and
[Zed][zed-env]. The program marker is therefore the only one that identifies them, and variables
from the terminal that launched them can remain.

A terminal that this crate does not know can be in the same position, which is why an unrecognized
`TERM_PROGRAM` makes detection skip the other markers and use only `TERM`. The crate documentation's
"Unrecognized terminals" section lists the cases where this gives a less specific answer.

## Rex

Rex's source is not public. A session recorded on macOS in December 2026 had `TERM_PROGRAM=rex` with
`REX_BIN_DIR`, `REX_BLOCK`, `REX_SERVER`, and `REX_SESSION`. The installed server binary also
contains `TERM=xterm-rex`, `TERM_PROGRAM_VERSION`, `COLORTERM=truecolor`, and an `xterm-rex`
terminfo entry. The `REX_*` values are not markers because applications started inside Rex can
inherit them.

## Rio

Rio [prefers `TERM=xterm-rio`][rio-term] when that terminfo entry is installed, then `rio`.

## GNU Screen

The detector recognizes `TERM=screen*` as Screen emulation. That terminfo name alone does not prove
that a Screen session is active. With no multiplexer marker, it still yields a Screen result.

Screen [copies its environment][screen-env] into each window, replacing `STY`, `TERM`, and a few
others but not `TERM_PROGRAM`. The program marker in a window can therefore name the terminal that
started Screen.

## tmux

tmux can use `TERM=screen*`. A nonempty `TMUX` marker prevents the fallback from claiming Screen. An
opted-in client probe can recover a client terminfo name, but several attached clients can make the
selected client ambiguous.

tmux [builds a pane's environment][tmux-pane-env] from its global and session environments, then
sets `TERM`, `TERM_PROGRAM=tmux`, and, in recent versions, `COLORTERM`. Other terminal markers can
therefore remain from the terminal that started the server.

## Zellij

Zellij can also use the `screen` terminfo family. A nonempty `ZELLIJ` marker prevents the fallback
from claiming Screen; if that marker is absent, the same `TERM` alone can yield Screen. Zellij sets
`ZELLIJ` and [`ZELLIJ_SESSION_NAME`][zellij-env]. Its source does not set a `ZELLIJ_VERSION`
variable.

These fixtures establish how detection responds to source-backed inputs. They do not establish how
every terminal version or launch route configures its environment.

[wt]: https://github.com/microsoft/terminal/blob/bb0541e7a972a1f9e39318c1f6b4e70347a86696/src/cascadia/TerminalConnection/ConptyConnection.cpp#L55-L98
[wt-default]: https://github.com/microsoft/terminal/wiki/Frequently-Asked-Questions-%28FAQ%29
[wez-config]: https://github.com/wezterm/wezterm/blob/b09b56c29c1e367e598b60ca266e2cc9038751e0/config/src/config.rs#L1600-L1623
[wez-pane]: https://github.com/wezterm/wezterm/blob/b09b56c29c1e367e598b60ca266e2cc9038751e0/mux/src/domain.rs#L475-L485
[wez-term]: https://wezterm.org/config/lua/config/term.html
[wez-record]: https://github.com/wezterm/wezterm/blob/01821526971234923bc13a67bb3296556b56260f/wezterm/src/asciicast.rs#L61-L69
[zellij-env]: https://github.com/zellij-org/zellij/blob/34193e2753feaa30971fa67b1953683d7bf83788/zellij-utils/src/envs.rs
[contour-env]: https://github.com/contour-terminal/contour/blob/6adc5717cd2aa64a9c3efff6b8599dd1b5b501c7/src/contour/config/Config.cpp#L4829-L4881
[orca-env]: https://github.com/stablyai/orca/blob/5ad260a3a52a054b3b6d95464d536409795ac740/src/main/providers/local-pty/local-pty-spawn-environment.ts
[zed-env]: https://github.com/zed-industries/zed/blob/9d8742092a526bc4ed23267ffca6d72cbbd701bf/crates/terminal/src/terminal.rs#L648-L659
[rio-term]: https://github.com/raphamorim/rio/blob/353efbccb8e19ac38a340d295027ab119c9163f9/frontends/rioterm/src/main.rs
[alacritty-pty]: https://github.com/alacritty/alacritty/blob/d692748d3f61253ebe9f5094320120d22f6a046f/alacritty_terminal/src/tty/mod.rs#L98-L109
[alacritty-ipc]: https://github.com/alacritty/alacritty/blob/d692748d3f61253ebe9f5094320120d22f6a046f/alacritty/src/polling/ipc.rs#L28-L45
[kitty-child]: https://github.com/kovidgoyal/kitty/blob/4136c93c38d7125e10ae8560545c31ce93f6bc36/kitty/child.py#L375-L390
[kitty-window]: https://github.com/kovidgoyal/kitty/blob/4136c93c38d7125e10ae8560545c31ce93f6bc36/kitty/tabs.py#L773-L780
[tilix-env]: https://github.com/gnunn1/tilix/blob/46b6a7c6b318257bba145d527cbf4a09fa9fbb43/source/gx/tilix/terminal/terminal.d#L2734-L2740
[tilix-inherit]: https://github.com/gnunn1/tilix/blob/46b6a7c6b318257bba145d527cbf4a09fa9fbb43/source/gx/tilix/terminal/terminal.d#L2858-L2885
[gnome-screen]: https://github.com/GNOME/gnome-terminal/blob/b23813aa7d9fbfa978f8389a8ba0f738421e76c1/src/terminal-screen.cc#L1935-L1965
[gnome-filters]: https://github.com/GNOME/gnome-terminal/blob/b23813aa7d9fbfa978f8389a8ba0f738421e76c1/src/terminal-client-utils.cc#L230-L258
[konsole]: https://github.com/KDE/konsole/blob/0a86b379f87cca2a2432dbc0a9a4ea73159f20ab/src/session/SessionManager.cpp#L184-L208
[foot-slave]: https://github.com/r-c-f/foot/blob/1dabc10494ac6626398c99507b791a21b923a616/slave.c#L287-L291
[foot-default]: https://github.com/r-c-f/foot/blob/1dabc10494ac6626398c99507b791a21b923a616/config.h#L10-L16
[terminator]: https://github.com/gnome-terminator/terminator/blob/9f2d0b6ccc2c0f9be10ba18f85df90acb413fc39/terminatorlib/terminal.py#L1718-L1730
[conemu]: https://github.com/ConEmu/ConEmu/blob/c8cebb921e69d26fde43ba0a2af79115d1a07977/src/common/SetEnvVar.cpp#L39-L67
[conemu-ansi]: https://github.com/ConEmu/ConEmu/blob/c8cebb921e69d26fde43ba0a2af79115d1a07977/src/ConEmuHk/Entry.cpp#L417-L422
[conemu-rgb]: https://github.com/ConEmu/ConEmu/blob/c8cebb921e69d26fde43ba0a2af79115d1a07977/src/ConEmuHk/Ansi.cpp#L3573-L3602
[conemu-truecolor]: https://github.com/ConEmu/ConEmu/blob/c8cebb921e69d26fde43ba0a2af79115d1a07977/src/ConEmu/Options.cpp#L548
[cmder-launch]: https://github.com/cmderdev/cmder/blob/1d6777b5c087c7e31ab9b2a1237276c9fe8a0d3a/launcher/src/CmderLauncher.cpp
[cmder-init]: https://github.com/cmderdev/cmder/blob/1d6777b5c087c7e31ab9b2a1237276c9fe8a0d3a/vendor/init.bat#L32-L45
[cmder-wt]: https://github.com/cmderdev/cmder/wiki/Seamless-Windows-Terminal-Integration
[screen-env]: https://cgit.git.savannah.gnu.org/cgit/screen.git/tree/src/screen.c?id=9d8b0ff3901bdcb8d3bc05d94fce2ef987562768#n1446
[tmux-pane-env]: https://github.com/tmux/tmux/blob/b2e969c4866688682bcf935524476e3e4c4d75a5/environ.c#L251-L286
[mintty-child]: https://github.com/mintty/mintty/blob/6696ab14fdb9ce0082b3a6ccbf0be21fdbbf3f5a/src/child.c#L572-L579
[wt-profile]: https://github.com/microsoft/terminal/issues/20242
