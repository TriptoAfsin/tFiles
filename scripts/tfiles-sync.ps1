# tFiles: brings upstream rustyfiles into this fork. `main` follows upstream exactly; `tfiles` is main plus the fork's own
# changes (see TFILES.md). Run from the repository folder; -Push also pushes both branches to origin.
param([switch]$Push)
$ErrorActionPreference = 'Stop'
function Invoke-Git { git @args; if ($LASTEXITCODE -ne 0) { throw "git $args failed" } }

if (git status --porcelain --untracked-files=no) { throw 'Commit or stash your changes first.' }
if (-not (git remote | Select-String -SimpleMatch -Quiet 'upstream')) {
    Invoke-Git remote add upstream https://github.com/gelenmedya/rustyfiles.git
    Invoke-Git remote set-url --push upstream DISABLED
}
$start = git rev-parse --abbrev-ref HEAD
Invoke-Git fetch upstream main
Invoke-Git fetch origin

# main: fast-forward only, so it can never drift from upstream
if ($start -eq 'main') { Invoke-Git merge --ff-only upstream/main } else { Invoke-Git branch -f main upstream/main }

Invoke-Git checkout tfiles
if (git branch -r --list origin/tfiles) { Invoke-Git merge --ff-only origin/tfiles }
git merge --no-edit upstream/main
if ($LASTEXITCODE -ne 0) {
    Write-Host 'The merge has conflicts: fix them, then git add and git commit. Nothing was pushed.' -ForegroundColor Yellow
    exit 1
}
if ($Push) {
    Invoke-Git push origin main tfiles
}
if ($start -ne 'tfiles') { Invoke-Git checkout $start }
Write-Host "Synced. main = upstream/main ($(git rev-parse --short upstream/main)); tfiles merged it." -ForegroundColor Green
