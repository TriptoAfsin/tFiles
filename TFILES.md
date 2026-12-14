# tFiles

tFiles is a personal fork of [rustyfiles](https://github.com/gelenmedya/rustyfiles), the fast file manager for Windows
and macOS written in Rust. The app itself is unchanged: it still calls itself rustyfiles, installs and updates the same
way, and every upstream change lands here too.

## What is different

| Change | Where | Status |
|---|---|---|
| Home can list the drives as rows, like This PC's Details view | Settings › Appearance › Home sections | [upstream PR #2661](https://github.com/gelenmedya/rustyfiles/pull/2661) |
| Selected tab, address bar and command bar can take the accent colour | Settings › Appearance › Theme | [upstream PR #2665](https://github.com/gelenmedya/rustyfiles/pull/2665) |
| The menu's icon buttons can be ordinary rows instead | Settings › Menu | [upstream PR #2668](https://github.com/gelenmedya/rustyfiles/pull/2668) |
| About page links point at this repository | Settings › About | tFiles only |

Features go to upstream as pull requests first; this table lists them until they are merged there.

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

The tFiles changes touch few lines (this file, the top of the README, two links in `settings_view.rs`), so the merge
almost never conflicts. If it does, the script stops and leaves the merge for you to finish.

## Building

```powershell
cargo run -p rf-app --bin rustyfiles -- C:\some\folder
```

See [AGENTS.md](AGENTS.md) and [CONTRIBUTING.md](CONTRIBUTING.md) for the project's own rules.
