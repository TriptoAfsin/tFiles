<p align="center">
  <img src="../crates/rf-app/assets/rustyfiles.svg" width="112" alt="tFiles logo: a dark folder with a lime t">
</p>

<h1 align="center">tFiles</h1>

<p align="center">
  <b>A fast file manager for Windows, written in Rust.</b><br>
  My own build of <a href="https://github.com/gelenmedya/rustyfiles">rustyfiles</a>, kept in step with it, plus a few extras.
</p>

<p align="center">
  <a href="#whats-different">What's different</a> ·
  <a href="#themes">Themes</a> ·
  <a href="#build-and-run">Build and run</a> ·
  <a href="#staying-in-sync">Staying in sync</a> ·
  <a href="#credits">Credits</a>
</p>

---

tFiles is everything rustyfiles is: tabs, dual panes, archives that open like folders, a preview on <kbd>Space</kbd> and a
folder of 100,000 files open in a blink. Every upstream change lands here too. On top of that it carries the changes below,
the first four of which are now part of rustyfiles too.

## What's different

| Change | Where to find it | Upstream |
|---|---|---|
| Home can list the drives as rows, like This PC's Details view | Settings › Appearance › Home sections | merged ([PR #2661](https://github.com/gelenmedya/rustyfiles/pull/2661)) |
| The selected tab, address bar and command bar can take the accent colour | Settings › Appearance › Theme | merged ([PR #2665](https://github.com/gelenmedya/rustyfiles/pull/2665)) |
| The right-click menu's icon buttons can be ordinary rows, for a longer menu | Settings › Context menu | merged ([PR #2668](https://github.com/gelenmedya/rustyfiles/pull/2668)) |
| Thirteen new themes, seven of them charcoal greys | Settings › Add-ons › Themes | merged ([PR #2679](https://github.com/gelenmedya/rustyfiles/pull/2679)) |
| The tFiles logo, name on the About page, and links to this repository | Settings › About | tFiles only |
| Its own releases: every push builds a Setup.exe, and installed tFiles updates itself from this repo, never from rustyfiles | Releases, Settings › About | tFiles only |

## Themes

Graphite, Onyx, Smoke, Espresso, Obsidian, Carbon, Storm and Charcoal: dark greys a step darker than the default, never pure
black. Plus Ink, Vampire and Fjord for something bolder, and Paper and Sage for light-first setups. Each one has a dark and a
light side.

<p align="center"><img src="tfiles/themes.png" alt="The thirteen new themes side by side" width="100%"></p>

## Build and run

You need [Rust](https://rustup.rs) (stable) on Windows.

```powershell
git clone https://github.com/TriptoAfsin/tFiles.git
cd tFiles
cargo run --release -p rf-app --bin rustyfiles
```

The program is still called `rustyfiles.exe` inside, so the code stays easy to merge with upstream. To install it instead,
get `tFiles-Setup.exe` from the [latest release](https://github.com/TriptoAfsin/tFiles/releases/latest): it takes the place of an
installed rustyfiles (same settings) and then updates itself from this repo's releases.

To try it without touching your real settings, give it an empty settings folder first:

```powershell
$env:RUSTYFILES_CONFIG_DIR = "$env:TEMP\tfiles-test"; $env:RUSTYFILES_MULTI_INSTANCE = "1"
cargo run --release -p rf-app --bin rustyfiles
```

## Staying in sync

`main` is an exact copy of upstream's `main`. `tfiles` (the default branch) is `main` plus the changes above.

```powershell
./scripts/tfiles-sync.ps1          # brings main up to date with upstream, then merges it into tfiles
./scripts/tfiles-sync.ps1 -Push    # the same, and pushes both branches
```

Branches, the full change list and what to do on a merge conflict: [TFILES.md](../TFILES.md).

## Credits

tFiles is built on [rustyfiles](https://github.com/gelenmedya/rustyfiles) by Özer Güzel and its contributors. All the hard work
is theirs; if you like it, [star rustyfiles](https://github.com/gelenmedya/rustyfiles) and consider
[supporting its developer](https://www.buymeacoffee.com/ozerguzel). Licensed as rustyfiles is: see [LICENSE](../LICENSE).
