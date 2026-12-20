# tFiles

tFiles is a personal fork of [rustyfiles](https://github.com/gelenmedya/rustyfiles), the fast file manager for Windows
and macOS written in Rust. It installs and updates the way rustyfiles does, from this fork's own releases, and every upstream change lands here too.

## What is different

| Change | Where | Status |
|---|---|---|
| Home can list the drives as rows, like This PC's Details view | Settings › Appearance › Home sections | merged upstream ([PR #2661](https://github.com/gelenmedya/rustyfiles/pull/2661)) |
| Selected tab, address bar and command bar can take the accent colour | Settings › Appearance › Theme | merged upstream ([PR #2665](https://github.com/gelenmedya/rustyfiles/pull/2665)) |
| The menu's icon buttons can be ordinary rows instead | Settings › Menu | merged upstream ([PR #2668](https://github.com/gelenmedya/rustyfiles/pull/2668)) |
| Thirteen new themes, seven of them charcoal greys | Settings › Add-ons › Themes | merged upstream ([PR #2679](https://github.com/gelenmedya/rustyfiles/pull/2679)) |
| The tFiles logo (app icon) and the tFiles name on the About page | `crates/rf-app/assets/rustyfiles*.svg`, `.ico`, `.png` | tFiles only |
| About page links point at this repository | Settings › About | tFiles only |
| The interface says "tFiles" where it names the app (settings, window title, tray); paths, file names and commands keep `rustyfiles` | `i18n.rs` (`tfiles_name`) | tFiles only |
| About links to the original project ("Built on rustyfiles") | Settings › About | tFiles only |
| Every push to `tfiles` builds Windows x64 and publishes a release (Setup.exe + updates) on this fork; installed copies update from it, never from rustyfiles | `.github/workflows/tfiles-release.yml`, `installer.rs` (`REPO`), Settings › About | tFiles only |
| The installer's splash is the tFiles wordmark | `crates/rf-app/assets/splash.gif`, `splash.webp` | tFiles only |
| Upstream's workflows (CI, release, cache, badges, moderation, signing, VirusTotal) are switched off in this repo's Actions settings, not in the files, so syncing stays conflict-free | GitHub › Actions | tFiles only |
| The repository page shows `.github/README.md`; upstream's `README.md` is left as it is | `.github/README.md` | tFiles only |
| Task Manager, Open with and Properties name the app "tFiles" (the file is still `rustyfiles.exe`) | `crates/rf-app/rustyfiles.rc` | tFiles only |
| The repository's themes come with the app and show up in Settings › Appearance › Theme folder, no store trip needed | `tfiles_themes.rs`, `build.rs` (`tfiles_themes`) | tFiles only |
| Cards / List switch beside the Drives heading on Home | `folder_view.rs` (`drives_head`) | tFiles only |
| Faster right-click menu: the shell extensions are loaded a few seconds after start, and "Prepare the menu ahead" waits 150 ms instead of 350 | `ctx_menu.rs` (`warm_shell_menu`, `PREPARE_AFTER`) | tFiles only |
| Menu style (Settings › Menu): Classic, or the empty-space menu grouped into submenus like Nilesoft Shell (icons by kind, white, or in the accent colour, which then tints every menu) with icons coloured by kind or in the accent colour | `settings.rs` (`MenuStyle`), `ctx_menu.rs` (`background_menu`) | tFiles only |
| Removed: the speed test (Settings page, `bench`), and the donate strip | `bench.rs`, `bench_view.rs`, `donate.rs` | lighter app: chosen by the owner, 2026-12-15 |
| Removed: the Dock, Start panel, desktop, the Windows shell replacement and the shell guard; also the shell's Win+V clipboard history, new upstream in 2026-12 | `dock/`, `shell/`, `desktop_page.rs`, `crates/rf-shellguard`, `clip_panel.rs`, `cliphist/` | lighter app: chosen by the owner, 2026-12-15 |
| Removed: HyperDownload (downloads page, torrent chooser, link download) and the add-on store; the bundled themes stay | `hyperdownload.rs`, `addons.rs`, `addons_page.rs`, `downloads_view.rs` | lighter app: chosen by the owner, 2026-12-15 |
| Removed: the pointer motion blur and shake to find (HyperMouse) | `cursor_blur.rs` (rf-app and rf-win) | lighter app: chosen by the owner, 2026-12-15 |
| Menu density (Settings › Menu): five row heights, 36 to 20 px, in every look; Properties is the last row of every right-click menu; side buttons off by default; the folder's own menu is prepared ahead | `settings.rs` (`MenuDensity`), `liquid.rs` (`metrics`), `ctx_menu.rs` | tFiles only |

Features go to upstream as pull requests first.

## Branches

- `tfiles` (default): upstream's `main` plus the tFiles changes above. Build from here.
- `main`: an exact copy of upstream's `main`, never committed to. Feature branches for upstream pull requests start here.
- `pr-assets`: screenshots linked from pull requests.

## Staying in sync with upstream

On GitHub: **Sync fork** on the `main` branch page brings `main` up to date.

Locally, from the repository folder:

```powershell
./scripts/tfiles-sync.ps1          # updates main from upstream, then merges it into tfiles
./scripts/tfiles-sync.ps1 -Push    # the same, and pushes both branches to GitHub
```

The tFiles changes touch few lines (new files, the logo files, a few lines in `installer.rs`, `settings_view.rs`,
`i18n_en.rs`, `brand.rs` and `tools/make_wordmark.py`), so the merge rarely conflicts. A conflict in the logo files: keep
ours (`git checkout --ours <file>`). If it does, the script stops and leaves the merge for you to finish.

## Building

```powershell
cargo run -p rf-app --bin rustyfiles -- C:\some\folder
```

See [AGENTS.md](AGENTS.md) and [CONTRIBUTING.md](CONTRIBUTING.md) for the project's own rules.
