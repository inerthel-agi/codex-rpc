# Changelog

All notable changes to Codex RPC are documented here.

## [0.6.2] - 2026-12-22

### Changed

- Opened from the hidden-icons flyout, the tray panel sits above the flyout instead of covering it.
- The tray panel always shows the mode (Fast or Standard). The Fast mode option only decides what Discord shows.
- "Start on Windows" is on only when the entry starts this copy of the app, and it follows the switch in Task Manager.
- Codex RPC looks for Discord on all ten of its local pipes and moves on when one does not answer.

### Fixed

- The tray icon comes back after Explorer restarts.
- The tray panel has the right size and place on screens with different scale factors.
- A malformed timestamp in a Codex log no longer stops the presence.
- An empty usage report no longer hides the last known limits, and limits read from a session file use the time of their own line.
- Project settings in Codex's `config.toml` apply again when the path is written with escaped backslashes. Comments and a byte order mark in the file are ignored.
- With Codex Desktop, a project change shows at once, and the project shows without a recent conversation.
- The `codex` commands run in the background end with every process they started. A leftover one counted as a CLI session.
- Changing the Windows clock no longer freezes the refresh intervals.
- A settings file that is locked for a moment no longer resets the presence to the default settings, and a failed save is tried again.
- Usage history tells a weekly reset or another account from a stale reading.
- An update check without a connection keeps the last answer and is tried again after 20 minutes.
- `{credits}` stays empty when the balance is zero. The Discord preview shows the real project name and leaves out buttons Discord would refuse.
- A button link needs a host and at most 512 characters.
- In the tray panel, each switch is one stop for the Tab key and screen readers. Long names no longer push **Resume** out of view.
- Settings window: the profile chips and the status tokens fit on two rows, the text fields keep their text in view, and the chart labels line up with the bars.
- Installer: an update keeps "Start on Windows" working in a new folder and removes the registry values left by the Tauri builds. The uninstaller stops with a message when the app cannot be removed.

## [0.6.1] - 2026-11-23

### Fixed

- With Codex Desktop, the project shown is the one of the conversation on screen, also before a message is sent there and when you go back to a conversation opened earlier. It used to stay on the thread written to last, for example the CLI's home folder.
- A Codex Desktop conversation without a project shows no project instead of a folder name. On the home page and in a new chat, the project picked in the sidebar is shown.
- With only Codex Desktop or only the CLI running, a thread of the other one no longer supplies the project. With both running, the one used last wins.

### Removed

- macOS support: the macOS code, the native tray menu, the app bundle and DMG packaging, and the macOS release workflow. Codex RPC is Windows only. 0.5.1 is the last release with macOS files.

## [0.6.0] - 2026-11-23

### Changed

- The interface is drawn by Slint's software renderer instead of a web view (Tauri and WebView2 are gone). Measured on Windows 11: about 2 MB of private memory in the tray and 6 MB with the settings window open, down from about 110 MB across eight processes.
- The settings window is created when you open it and freed when you close it. It uses the system title bar. On Windows the title bar is empty: the name and the logo are in the sidebar, and still in the taskbar and Alt+Tab.
- Right-clicking the tray icon on Windows opens a panel drawn like the settings window: model and status, the most constrained limit with a bar, pause with 30 min / 1 h / until resumed, "Hide model name", the shortcuts and the Discord status. It is created when opened and freed when closed (about 4 MB while open), docks 12 px from the taskbar on any edge (also when the icon is in the hidden-icons flyout; 12 px from the screen edge when the taskbar auto-hides), and closes with `Escape` or a click elsewhere. The app draws its own notification-area icon for this. macOS keeps a native menu with the same entries.
- New OLED theme: the dark palette on pure black, with surfaces set apart by borders.
- One palette everywhere: the title bar (Windows 11), the window and panel borders and the Discord preview take the theme's colours instead of Windows' or Discord's.
- The theme choice is stored in `theme.txt` in the data folder; it starts on Dark.
- `--settings` opens the settings window at launch. The installer's Start menu shortcut and its "Run" option use it.
- Launching the app while it already runs opens its settings window instead of doing nothing.
- Animations: page changes fade in, the sidebar highlight slides to the current page, the limit bars and the daily chart grow, switches and the theme and idle selectors slide, and buttons fade on hover and press. They follow Windows' "Animation effects" and macOS' "Reduce motion" settings.
- The interface uses the Geist font, embedded in the app (SIL Open Font License 1.1), so Windows and macOS look the same. Text is 1 px larger than before, slightly heavier on the dark themes, and secondary text is brighter. Custom status tokens and the status line field use Cascadia Mono on Windows 11.
- "Hide model name" also hides the project name, and the Discord preview now shows it.
- `npm run build` replaces the `tauri:build` scripts on both platforms and no longer needs `npm ci`. The Windows installer comes from `installer/windows.nsi`; its install folder, Start menu shortcut and uninstall key match Tauri's template, so it upgrades earlier installs in place. It also deletes the old web view caches (about 100 MB). The macOS bundle and DMG are assembled by `scripts/build.js`.
- The version is read from `src-tauri/Cargo.toml` only; `package.json` no longer has one.
- The README carries the "Made with Slint" badge required by Slint's royalty-free license.

### Removed

- Hover details on the daily chart bars, and inserting a custom status value at the caret: values are appended at the end.

### Fixed

- The model and effort of a Codex sub-agent (for example a `gpt-5.6-luna` worker or a review thread) no longer replace the model you picked. Only threads you drive are read.
- The model and effort are found during a long turn, and the newest turn wins even when Windows has not updated the session file's date yet.
- The project name is detected again with recent Codex versions, whose session header grew past the 8 KB that were read.
- The project and "Clear when idle" follow the thread Codex last wrote to, using the time on each line instead of the file date, which Windows can leave at the thread's creation. Work done by sub-agents counts as activity.
- The "Start on Windows" switch shows the real setting again after a failed change.
- A change made just before "Quit" is saved.
- Only the CLI running no longer shows "CLI + Desktop": the background service recent Codex CLI versions start (`app-server-daemon`) is not counted as Codex Desktop.

## [0.5.1] - 2026-09-29

### Changed

- Pro subscriptions are named after the 100/200/500 switch on the pricing page: `prolite` is now "Pro 100" (was "Pro (Standard)"), `pro` is "Pro 200" (was "Pro (Plus)"), and the new `promax` tier is "Pro 500". The tray, the Usage page, the Plan option and `{plan}` in the custom status line use these names.
- README screenshots show the new plan names.

## [0.5.0] - 2026-09-27

### Added

- Pause the Discord presence from the tray for 30 minutes, 1 hour or until you resume it.
- "Hide model name" shows "Coding" instead of the model, effort and speed on Discord.
- Limits show when they reset ("Resets in 4d 11h") in the tray and the Usage page.
- Windows notifications when a limit drops to 25% and to 10%, and optionally when it resets (`tauri-plugin-notification`).
- The tray icon turns grey when Codex is off and gets a dot when the presence is paused or a limit is low; its tooltip shows the remaining limits.
- Elapsed timer toggle, "Clear when idle" (15, 30 or 60 minutes without Codex activity) and a custom status line with `{model}`, `{effort}`, `{speed}`, `{5h}`, `{week}`, `{credits}` and `{project}`.
- Usage page with credits, usage today, the last 7 days and a daily chart, stored locally in `usage-history.json`.
- Daily update check against GitHub releases (can be turned off), "Open Codex", "Open Codex CLI" (opens Command Prompt in your home folder and starts `codex`), "Reconnect" for Discord and "Open data folder".
- About section in Settings › General with links to the GitHub repo, the author's GitHub profile and the issue tracker.
- Plan badge names the exact subscription: Pro (Standard), Pro (Plus), Plus, Go, Free, Business, Enterprise or Edu.
- "Plan" option in Show on profile (off by default) adds the subscription to Discord, e.g. "ChatGPT Pro (Standard)", plus a `{plan}` template value. It is only available when Codex reports a ChatGPT subscription; API-key sign-ins have no plan.
- Profile buttons page explains that other people only see the buttons with Discord Nitro.

### Changed

- Settings window split into Presence, Usage, Profile buttons and General pages, with a Discord-style live preview and a "Switch to Watching" shortcut for profile buttons.
- Tray menu redesigned: status pill, large usage figure, low-usage banner and a Discord row; "Start on Windows" moved to Settings › General.
- The daemon and the Tauri commands share one `RpcSettings` definition, so a saved field can no longer be dropped by one side.
- CI now runs `cargo clippy` and `cargo test` for the app; `npm test` runs the Rust tests.
- README shows screenshots of the tray menu and each settings page.
- The status file carries three more fields (presence state, reset times, session start); older lines still parse.

### Removed

- The legacy Node CLI (`src/`, `test/`, `start.bat`, `stop.bat`, `install.ps1`, `.env.example`, its build scripts and npm dependencies). Use the Tauri app instead.
- Duplicate root images (`Codex.png`, `codex.ico`) and 51 unused generated icons (iOS, Android, Microsoft Store) from `assets/`.

### Fixed

- Settings are written atomically, so the daemon can no longer read a half-written file and fall back to defaults; tray and settings-window writes no longer overwrite each other.
- Usage alerts fire once per threshold even when the account and local usage sources disagree by a few points, and those disagreements no longer inflate the usage history.
- The update check runs off the tray thread, so a slow network no longer freezes the tray icon and alerts.
- A Discord name containing `|` can no longer shift the status fields.
- The "Credits" option now adds the remaining credits to Discord (e.g. "12 credits"); before, it only worked through a custom status line. An empty balance is not shown.
- Without a reported plan, the plan badge reads "API key / unknown" instead of "Subscription".

## [0.4.1] - 2026-09-25

### Changed

- Settings window: readable Codex status ("Connected to Codex Desktop"), plan shown once, usage and detail toggles merged into one "Show on profile" row, profile buttons flagged "Available in Watching mode" outside Watching mode. Removed the redundant Apply and Maximize buttons; default height reduced to 680.
- Tray menu: model line uses `·` like the Discord preview, new start-at-login icon, and "Discord: Not connected" replaces "Discord: RPC Disabled".
- OpenAI-style visual refresh: neutral monochrome palette, pill-shaped buttons and theme switch, toggle chips for "Show on profile", thinner usage bars, and green kept only for the connected status.
- Both windows share one color palette and stylesheet (`tauri-ui/common.css`) and theme helper.
- `load_status` and `tray_snapshot` now return the same parsed status fields; the unused `daemon_status` command is removed.
- App identifier is now `io.github.inerthel-agi.codex-rich-presence`. The theme choice resets once after the update. On macOS, a start-at-login agent created by an earlier version is still detected and is replaced on the next toggle.

## [0.4.0] - 2026-09-23

### Changed

- Redesigned the settings window and tray popup with visible usage bars. Pro subscriptions show the weekly limit; Plus shows 5-hour and weekly limits when Codex reports them.
- Removed Spark limits, cost and token estimates, and Always on mode from the Tauri app.

### Fixed

- Classify Codex Desktop helpers as Desktop and ignore Codex RPC's own usage probes, preventing false CLI + Desktop presence.
- Keep one Tauri instance across launches and release the instance lock after a crash.
- Validate the daemon lock before stopping a process from `stop.bat`.
- Avoid a slow process lookup when the Node daemon checks its own instance lock.

## [0.3.18] - 2026-05-10

### Changed

- Buttons panel and Watching-mode hint now flag the **Discord Nitro requirement** for custom RPC buttons to render on the user's profile.

## [0.3.17] - 2026-05-10

### Added

- **Always-on mode**: a new `Always on` toggle in Settings keeps Discord RPC active and rate-limit counters refreshing even when no `codex.exe` is running locally. Useful for third-party agents (Hermes Agent, etc.) that draw from your shared agentic usage limit. Discord shows `Monitoring Codex usage` / `Watching Codex usage` (in TV mode) with the configured model and live rate limits. Tauri only — the standalone Node CLI build is unchanged.

## [0.3.16] - 2026-05-10

### Added

- Two new Settings toggles under **Display** — `Effort` and `Credits` — to hide the reasoning effort label and the credits-remaining counter from status bar and Discord state independently.

## [0.3.15] - 2026-05-10

### Changed

- Tray menu trimmed to **Settings · 5h · Week · Spark 5h · Spark week · Start on Windows · Quit**. Mode selectors and per-toggle visibility items are now configured exclusively from the Settings window.
- The four rate-limit entries are read-only (greyed out) and refresh every ~2s with the live "remaining" percentage parsed from the daemon status file. Mode and Discord usage filters remain unchanged in Settings.

## [0.3.14] - 2026-05-10

### Added

- GPT-5.3-Codex-Spark rate limits (5h + Weekly) parsed from `rateLimitsByLimitId` and surfaced in tray status, Discord state, and large-image tooltip.
- Two new Settings toggles — "Spark 5h" and "Spark wk" — with matching tray menu entries.

### Fixed

- Account usage now appears immediately after Codex launches (no first-request needed). The probe spawns `codex app-server` directly with a JSON-RPC `initialize` + `account/rateLimits/read` handshake instead of `app-server proxy`, which required an existing control socket that the desktop app doesn't expose.
- Spark toggles now persist correctly: `RpcSettings` was duplicated between `daemon.rs` and `main.rs`; only the daemon copy carried the new fields, so saves dropped them silently and the daemon always reverted to defaults.

### Changed

- Settings panel label `RPC mode` → `IPC Mode` to match the underlying Discord IPC mechanism.
- Account-usage probe now caches results for 30 seconds (Rust) / refreshes asynchronously in the background (Node) to avoid spawning a fresh `codex app-server` on every detection tick.

## [0.3.13] - 2026-05-08

### Security

- Codex CLI invocations (Rust daemon + Node detector) now use only absolute trusted paths — bare `codex`/`codex.cmd` candidates removed, preventing PATH/search-order hijacking.
- `reg.exe` invocation on Windows now uses `%SystemRoot%\System32\reg.exe` instead of an unqualified name, preventing binary-planting attacks on the startup-toggle feature.
- macOS release workflow hardened: `contents: write` scoped to upload step only; tag input validated against `vX.Y.Z` format; checkout forced to `refs/tags/` with `persist-credentials: false`.

## [0.3.12] - 2026-05-07

### Fixed

- Local Codex usage refresh (login status) now respects its 60-second cooldown correctly in both the Rust daemon and Node detector.

## [0.3.11] - 2026-05-07

### Added

- Account usage sync via Codex CLI `app-server proxy` JSON-RPC — live rate-limit data is now preferred over local rollout file parsing.

### Fixed

- macOS release workflow added for automated DMG/binary publishing.

## [0.3.10] - 2026-05-03

### Fixed

- Usage reset fallback now trusts post-reset snapshots instead of forcing 5h usage to 100%.

## [0.3.9] - 2026-05-01

### Fixed

- Model and reasoning effort now sync from the latest Codex turn context instead of stale top-level config.

## [0.3.8] - 2026-05-01

### Fixed

- Usage limits now show 100% after their reset time even before Codex writes a fresh rate-limit snapshot.

## [0.3.7] - 2026-04-29

### Fixed

- Tauri desktop daemon now uses the same multi-rollout usage selection as the CLI daemon.

## [0.3.6] - 2026-04-29

### Fixed

- Discord RPC now refreshes when usage percentages change.
- Usage display now prefers global Codex limits over model-specific Spark limits.

## [0.3.5] - 2026-04-29

### Fixed

- Usage limits now fall back across recent Codex rollout logs when the newest CLI/Desktop session has no rate-limit snapshot.

## [0.3.4] - 2026-04-27

### Added

- macOS Tauri build with `.app`, `.dmg`, and portable arm64 binary artifacts.
- macOS Codex process detection for CLI and desktop activity.
- macOS Discord RPC IPC support through Unix `discord-ipc-*` sockets.
- macOS start-at-login support through a LaunchAgent.

### Changed

- Settings and status files now use `~/Library/Application Support/codex-rich-presence` on macOS.
- Build scripts now export platform-specific Tauri binaries and validate the signed macOS app bundle.

## [0.3.3] - 2026-04-27

### Added

- Start on Windows toggle in the tray menu.

## [0.3.2] - 2026-04-26

### Changed

- Refreshed settings UI with glass panels, softer backgrounds, and stronger focus states.

## [0.3.1] - 2026-04-26

### Added

- Native Windows process scanner in the integrated Tauri daemon.
- Live autosave for settings.
- Local Discord RPC preview with Codex logo.
- Preview of Discord buttons in Watching mode.
- Separate 5h and weekly usage visibility toggles.
- Tray quick toggles for all RPC modes.
- Tray quick toggles for 5h/week usage visibility.
- Resizable settings window.
- Neutral dark/light UI palette.

### Changed

- Settings and RPC refresh every 500ms.
- Process scanning remains at 5s by default.
- Settings window now uses a calmer grey-first palette, keeping blue for active and primary controls.

### Removed

- PowerShell/CIM process polling from the Tauri daemon.

### Validation

- `npm run build`
- `npm test` - 76 passed
- `npm audit --json` - 0 vulnerabilities
- `cargo check`
- `npm run tauri:build`
- Runtime smoke test: no `codex-rpc-daemon.exe` sidecar.

## [0.3.0] - 2026-04-26

### Changed

- Integrated the RPC daemon into the Tauri process.
- Removed the daemon sidecar from the shipped Tauri app.
- Kept Discord RPC, status file, and tray behavior inside one main app process.

## [0.2.1] - 2026-04-26

### Changed

- Updated app metadata and process description to `Codex RPC`.

## [0.2.0] - 2026-04-26

### Added

- Tauri settings window.
- Discord RPC button configuration.
- RPC mode selection.
- Usage visibility controls.
- Dark, System, and Light themes.
- NSIS installer artifact.

## [0.1.2] - 2026-04-26

### Fixed

- Tray state now reflects Discord disconnects within one tick.

## [0.1.1] - 2026-04-26

### Added

- Discord RPC connection state in tray/status output.

## [0.1.0] - 2026-04-26

### Added

- Initial public release.
- Codex process detection.
- Discord Rich Presence updates.
- Windows executable packaging.
