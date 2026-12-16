# Upstream sync, 2026-12-16: what came in from rustyfiles

Upstream `gelenmedya/rustyfiles` `main` merged into `tfiles` (266 upstream commits, not counting merge commits). 
Rule: take every upstream fix and improvement, keep every tFiles change, and keep out what belongs to the features tFiles removed 
(Dock, Start, desktop and shell replacement, HyperDownload, add-on store, speed test, pointer blur).

| Result | Commits |
|---|---|
| ✅ Taken as is | 139 |
| ✅ Taken, conflict resolved by hand | 81 |
| 🟡 Partly taken (only the parts in files tFiles kept) | 27 |
| ⛔ Left out (only touches a feature tFiles removed) | 19 |

## Conflicts and how they were settled

| File | tFiles side | Upstream side | Result |
|---|---|---|---|
| 51 Dock, shell, desktop, add-on, HyperDownload, speed-test files | deleted | changed | stay deleted |
| `rf-win/src/desktop/explorer_icons.rs` (new upstream) | - | added, for the see-through desktop | left out |
| `ctx_menu.rs` | background menu prepared ahead, faster menu | "Open with" on its own thread, `start_menu_job` takes fewer arguments | both: tFiles' preparing, upstream's signature and thread |
| `lib.rs` | removals | one-shot window beside an elevated copy (2591), extra folders on a thread, stopped USB drives, archive dialog, Dock/HyperDownload/add-on start-up | upstream's features kept, Dock/HyperDownload/add-on start-up left out |
| `settings.rs` | snip autosave, removed-key test | Dock settings, recent folders in the sidebar, USB hotkey, snip sound, flat glass when maximised, new tests | all non-Dock settings and tests kept |
| `settings_view.rs` | tFiles About links | rustyfiles links | tFiles links; Discord takes upstream's new invite |
| `folder_view.rs` | - | Details: select by name only; HyperDownload's progress bar on half-downloaded files | name-only selection kept, progress bar left out |
| `last_window.rs` | - | one-shot window quits; tray process gives its memory back | both kept, without the removed desktop |
| `background.rs` | - | one-shot process flag; Dock process flag | one-shot kept |
| `admin_helper.rs` | - | Public Desktop delete, USB force-stop and resume | kept |
| `installer.rs`, `workspace.rs`, `seasonal.rs` | - | Dock / HyperDownload / add-on code | left out |
| `rf-win/src/desktop/mod.rs` | modules unlinked | two new modules for the see-through desktop | tFiles' list |
| `Cargo.lock` | `cfb` dropped | new crates | upstream's, without what tFiles no longer uses |

Upstream code that reached a removed feature and was cut back to fit: the conflict dialog no longer looks for the desktop's cover windows; the
terminal no longer looks for the inalterm add-on; the Settings reset (new upstream) lists no Dock/desktop/add-on fields and knows
tFiles' `menu_density` and `tfiles_folder_icons_done`; quick search gets back `disable_hotkey` and `apps_if_read`, which upstream's new
features use; the new "File age" column has its name on the drag chip of tFiles' column moving.


## ✅ Taken as is (139)

| Commit | Change | Author |
|---|---|---|
| [`c934de94`](https://github.com/gelenmedya/rustyfiles/commit/c934de94) | Add files via upload | Leo Louis |
| [`8c475ae7`](https://github.com/gelenmedya/rustyfiles/commit/8c475ae7) | Rename readme_in_hindi.md to README.hi.md | Leo Louis |
| [`749d6943`](https://github.com/gelenmedya/rustyfiles/commit/749d6943) | Add files via upload | Leo Louis |
| [`42615191`](https://github.com/gelenmedya/rustyfiles/commit/42615191) | Add Hindi and Malayalam language links to README | Leo Louis |
| [`b4a4a3d3`](https://github.com/gelenmedya/rustyfiles/commit/b4a4a3d3) | Fix formatting of language links in README.md | Leo Louis |
| [`0291e2d3`](https://github.com/gelenmedya/rustyfiles/commit/0291e2d3) | Tags: guard update generation and avoid backing up locked tags.json (issue 1633) | Ruchir317 |
| [`06230b50`](https://github.com/gelenmedya/rustyfiles/commit/06230b50) | Rename gen to seq for Rust 2024 edition | Ruchir317 |
| [`b1e3b76d`](https://github.com/gelenmedya/rustyfiles/commit/b1e3b76d) | Indexer: serialize slot saves and join worker threads on stop (issue 1630) | Ruchir317 |
| [`b4e1098a`](https://github.com/gelenmedya/rustyfiles/commit/b4e1098a) | DirectLook: the preview keeps its size when the next picture is shown | Abdullah Elgaly |
| [`0e079c20`](https://github.com/gelenmedya/rustyfiles/commit/0e079c20) | The links in Settings and About open the browser again (2203) | MSedge |
| [`fe6a2f12`](https://github.com/gelenmedya/rustyfiles/commit/fe6a2f12) | Place upstream's new ctrl_wheel_scrolls on FilesLayout in the reset map | pham-noah |
| [`43d244fc`](https://github.com/gelenmedya/rustyfiles/commit/43d244fc) | HyperSearch keeps its result rows in view and in the list | MSedge |
| [`853826dc`](https://github.com/gelenmedya/rustyfiles/commit/853826dc) | A refused pick is not the user%s cancel | MSedge |
| [`38dfb8a3`](https://github.com/gelenmedya/rustyfiles/commit/38dfb8a3) | A folder that is gone no longer stops the Open/Save window | MSedge |
| [`e122f09c`](https://github.com/gelenmedya/rustyfiles/commit/e122f09c) | Deleting on Linux moves files to the trash and can undo it | MSedge |
| [`045294f5`](https://github.com/gelenmedya/rustyfiles/commit/045294f5) | Context menu leaves separator space below the icon row's divider | ummad |
| [`c4ab5cf0`](https://github.com/gelenmedya/rustyfiles/commit/c4ab5cf0) | Start menu and HyperSearch refresh apps when Start Menu changes | ummad |
| [`77d7d455`](https://github.com/gelenmedya/rustyfiles/commit/77d7d455) | A dragged split in the wide preview pane keeps both boxes usable | MSedge |
| [`a194a673`](https://github.com/gelenmedya/rustyfiles/commit/a194a673) | A failed move keeps the file it would have replaced | MSedge |
| [`d4025f99`](https://github.com/gelenmedya/rustyfiles/commit/d4025f99) | A Firefox site window keeps its own place in the Dock | Oakawol |
| [`80d2927c`](https://github.com/gelenmedya/rustyfiles/commit/80d2927c) | The file organizer takes paths past Explorer's 260 limit | MSedge |
| [`fd603e2a`](https://github.com/gelenmedya/rustyfiles/commit/fd603e2a) | OneNote keeps its own Dock icon beside a Sticky Notes pin | t |
| [`e3b770cd`](https://github.com/gelenmedya/rustyfiles/commit/e3b770cd) | Win+0 opens the Dock's tenth app | t |
| [`3d3ebbdd`](https://github.com/gelenmedya/rustyfiles/commit/3d3ebbdd) | A file type whose files carry their own icon shows each one's own | t |
| [`8244eb6e`](https://github.com/gelenmedya/rustyfiles/commit/8244eb6e) | The organizer's long-path test uses a path past the new limit | t |
| [`279cb21f`](https://github.com/gelenmedya/rustyfiles/commit/279cb21f) | Linux: the app list shows the desktop's applications | MSedge |
| [`1e9cd4da`](https://github.com/gelenmedya/rustyfiles/commit/1e9cd4da) | A menu handler that never answers no longer holds every later menu | t |
| [`56bd1883`](https://github.com/gelenmedya/rustyfiles/commit/56bd1883) | The preview pane leaves ComfyUI graph metadata out | oakawol |
| [`705067ed`](https://github.com/gelenmedya/rustyfiles/commit/705067ed) | The in-use window lists each program once and scrolls a long list | t |
| [`2352fd50`](https://github.com/gelenmedya/rustyfiles/commit/2352fd50) | A formatted drive shows its new name and file system | Oakawol |
| [`c9557810`](https://github.com/gelenmedya/rustyfiles/commit/c9557810) | The Control Centre names a microphone user only while it runs | t |
| [`17dd05fe`](https://github.com/gelenmedya/rustyfiles/commit/17dd05fe) | The Bluetooth tile stays while the machine has an adapter | oakawol |
| [`4ce40735`](https://github.com/gelenmedya/rustyfiles/commit/4ce40735) | The file filter can mix a regex with a pattern | MSedge |
| [`0d314789`](https://github.com/gelenmedya/rustyfiles/commit/0d314789) | Keep the Black theme pure black on the Solid material | oakawol |
| [`e49be33a`](https://github.com/gelenmedya/rustyfiles/commit/e49be33a) | Saving with an app's dotted default extension gives one dot, not two | t |
| [`e70c05cb`](https://github.com/gelenmedya/rustyfiles/commit/e70c05cb) | DirectLook overlay window controls stay white | oakawol |
| [`a124bbd0`](https://github.com/gelenmedya/rustyfiles/commit/a124bbd0) | A hung program's window no longer keeps the screen snip from opening | t |
| [`0b5b3576`](https://github.com/gelenmedya/rustyfiles/commit/0b5b3576) | Duplicate finder no longer ticks copies in Windows or program folders | t |
| [`eb4b5af8`](https://github.com/gelenmedya/rustyfiles/commit/eb4b5af8) | DirectLook's bar builds again: double click read from the click count | t |
| [`1e1a1f22`](https://github.com/gelenmedya/rustyfiles/commit/1e1a1f22) | A zip whose names begin with ./ opens with its items, not a . folder | gio735 |
| [`3088d9d6`](https://github.com/gelenmedya/rustyfiles/commit/3088d9d6) | The snip toolbar shows its modes as icon pills with tooltips and Esc | t |
| [`3e17eebe`](https://github.com/gelenmedya/rustyfiles/commit/3e17eebe) | The snip selection has a crisp two-line edge and a pill size label | t |
| [`9d0b385e`](https://github.com/gelenmedya/rustyfiles/commit/9d0b385e) | The snip notice shows a picture of the snip and a clear Save button | t |
| [`1c80edad`](https://github.com/gelenmedya/rustyfiles/commit/1c80edad) | A file named like a device (nul) can be deleted | Yuto Harada |
| [`2e6f8525`](https://github.com/gelenmedya/rustyfiles/commit/2e6f8525) | Tiles drawn by Windows' thumbnail handlers no longer stay icons | ericplane |
| [`bb1831f4`](https://github.com/gelenmedya/rustyfiles/commit/bb1831f4) | Refresh the dock backdrop when its hidden islands return | Konstantin Pertsev |
| [`e7126b90`](https://github.com/gelenmedya/rustyfiles/commit/e7126b90) | Editing a 7z compresses again only the blocks it changes | ericplane |
| [`1982eb75`](https://github.com/gelenmedya/rustyfiles/commit/1982eb75) | Sidebar pins keep rustyfiles' icons unless Windows' icons are on | t |
| [`d29e62f5`](https://github.com/gelenmedya/rustyfiles/commit/d29e62f5) | Zipping with a password uses all cores | ericplane |
| [`7b7650bc`](https://github.com/gelenmedya/rustyfiles/commit/7b7650bc) | Filtering a big folder no longer freezes after a few expressions | ericplane |
| [`7ed698d1`](https://github.com/gelenmedya/rustyfiles/commit/7ed698d1) | Copying thousands of files no longer waits at 100 % | ericplane |
| [`165958ea`](https://github.com/gelenmedya/rustyfiles/commit/165958ea) | Smart extract reads a tar.gz or tar.zst once, not twice | ericplane |
| [`adcee7cd`](https://github.com/gelenmedya/rustyfiles/commit/adcee7cd) | Moving around inside a big archive no longer opens it on every click | ericplane |
| [`f88e3d79`](https://github.com/gelenmedya/rustyfiles/commit/f88e3d79) | rustyfiles can be the default app for .gz, .bz2, .xz and .zst files | ericplane |
| [`2bfb4156`](https://github.com/gelenmedya/rustyfiles/commit/2bfb4156) | Tiles fill in without waiting for their thumbnail files to be written | ericplane |
| [`4097668f`](https://github.com/gelenmedya/rustyfiles/commit/4097668f) | Copying a folder onto an existing copy asks about clashes sooner | ericplane |
| [`536e531a`](https://github.com/gelenmedya/rustyfiles/commit/536e531a) | Properties of many selected files adds them up much faster | ericplane |
| [`f1ee136b`](https://github.com/gelenmedya/rustyfiles/commit/f1ee136b) | Big ZIP and 7z archives open faster: their directory is read once | ericplane |
| [`6ea06bde`](https://github.com/gelenmedya/rustyfiles/commit/6ea06bde) | HyperSearch answers the first letter sooner | ericplane |
| [`0a6f81c3`](https://github.com/gelenmedya/rustyfiles/commit/0a6f81c3) | The snip writes in the chosen font and uses the app's corner sizes | t |
| [`31c4ddb3`](https://github.com/gelenmedya/rustyfiles/commit/31c4ddb3) | Converting an archive no longer unpacks it into a folder first | ericplane |
| [`112a392b`](https://github.com/gelenmedya/rustyfiles/commit/112a392b) | The folder label test works without a customized Users folder | kushallimbasiya |
| [`8709937d`](https://github.com/gelenmedya/rustyfiles/commit/8709937d) | The README names the people who contributed the most | gelenmedya |
| [`dfafeac2`](https://github.com/gelenmedya/rustyfiles/commit/dfafeac2) | PixPin's screenshot overlay is a capture tool | Dylan-ISE |
| [`d64f53a9`](https://github.com/gelenmedya/rustyfiles/commit/d64f53a9) | Clicking No on the too-large-for-the-bin dialog keeps the file | Dylan-ISE |
| [`6cb8eaad`](https://github.com/gelenmedya/rustyfiles/commit/6cb8eaad) | Starting an app expands field codes inside its arguments | MSedge |
| [`939db013`](https://github.com/gelenmedya/rustyfiles/commit/939db013) | A walk that will not finish is given up, and its root left alone (2839) | pham-noah |
| [`d966f519`](https://github.com/gelenmedya/rustyfiles/commit/d966f519) | Solid 7z and RAR archives of many small files extract much faster | ericplane |
| [`039aafc0`](https://github.com/gelenmedya/rustyfiles/commit/039aafc0) | The dock clock opens Action Center on Windows 10 | Oakawol |
| [`c284a550`](https://github.com/gelenmedya/rustyfiles/commit/c284a550) | HyperTask 0.2.0 in the add-on list | denfry |
| [`9df0804e`](https://github.com/gelenmedya/rustyfiles/commit/9df0804e) | fix(start): drop Microsoft.AutoGenerated duplicates when real app exists | jokwa135 |
| [`213e788d`](https://github.com/gelenmedya/rustyfiles/commit/213e788d) | fix(desktop): target main or cover window and activate cover for conflict dialogs | jokwa135 |
| [`d0a45cdd`](https://github.com/gelenmedya/rustyfiles/commit/d0a45cdd) | Open in terminal works on Linux | MSedge |
| [`2ef92cb8`](https://github.com/gelenmedya/rustyfiles/commit/2ef92cb8) | Typing a dot completes hidden folders in the path bar | MSedge |
| [`cab0b152`](https://github.com/gelenmedya/rustyfiles/commit/cab0b152) | The wide preview pane\x27s hash column can be resized | MSedge |
| [`c0a66e26`](https://github.com/gelenmedya/rustyfiles/commit/c0a66e26) | Dia keeps the Windows dialog | Oakawol |
| [`7f35d494`](https://github.com/gelenmedya/rustyfiles/commit/7f35d494) | A size at a unit boundary reads as 1.00 MB, not 1024 KB | MSedge |
| [`cbbca301`](https://github.com/gelenmedya/rustyfiles/commit/cbbca301) | The Linux copy progress never reads past the end | MSedge |
| [`ca78e042`](https://github.com/gelenmedya/rustyfiles/commit/ca78e042) | Live wallpapers show through beside Explorer on Windows 11 24H2 | Venom120 |
| [`0de70147`](https://github.com/gelenmedya/rustyfiles/commit/0de70147) | Write the zip end marker with byte escapes | Oakawol |
| [`04405f56`](https://github.com/gelenmedya/rustyfiles/commit/04405f56) | Write the zip end marker with byte escapes | Oakawol |
| [`99fe9a85`](https://github.com/gelenmedya/rustyfiles/commit/99fe9a85) | Linux: moving a folder and a file in it no longer fails | MSedge |
| [`7bf5ac6f`](https://github.com/gelenmedya/rustyfiles/commit/7bf5ac6f) | The Linux app converts pictures | MSedge |
| [`585f3c80`](https://github.com/gelenmedya/rustyfiles/commit/585f3c80) | Add BatTray 2.4.2 to the add-on list | MertBak |
| [`abadc3a7`](https://github.com/gelenmedya/rustyfiles/commit/abadc3a7) | Recent items no longer wake a WSL distribution | oakawol |
| [`916ee6aa`](https://github.com/gelenmedya/rustyfiles/commit/916ee6aa) | The PC stays awake while files are copied, moved or packed | ericplane |
| [`0bd1ed96`](https://github.com/gelenmedya/rustyfiles/commit/0bd1ed96) | Tab and Shift+Tab walk HyperSearch's results | ericplane |
| [`c55970ee`](https://github.com/gelenmedya/rustyfiles/commit/c55970ee) | Update BatTray to 2.4.3 in the add-on list | MertBak |
| [`51bb3ef8`](https://github.com/gelenmedya/rustyfiles/commit/51bb3ef8) | Update BatTray to 2.4.4 in the add-on list | MertBak |
| [`0d33fe17`](https://github.com/gelenmedya/rustyfiles/commit/0d33fe17) | A copy that does not fit on the drive asks before it starts | ericplane |
| [`be141394`](https://github.com/gelenmedya/rustyfiles/commit/be141394) | Shares and cloud drives are walked again every 30 minutes | Flickzman |
| [`6f4f9e6f`](https://github.com/gelenmedya/rustyfiles/commit/6f4f9e6f) | Update BatTray to 2.4.5 in the add-on list | MertBak |
| [`13bcba15`](https://github.com/gelenmedya/rustyfiles/commit/13bcba15) | Save As opens a folder typed as the name and keeps the file name | ericplane |
| [`6273644d`](https://github.com/gelenmedya/rustyfiles/commit/6273644d) | chore(battray): update to v2.5.0 | MertBak |
| [`8b65c837`](https://github.com/gelenmedya/rustyfiles/commit/8b65c837) | chore(battray): update to v2.6.0 | MertBak |
| [`7ff068ce`](https://github.com/gelenmedya/rustyfiles/commit/7ff068ce) | chore(battray): update to v2.7.0 | MertBak |
| [`92c39e2a`](https://github.com/gelenmedya/rustyfiles/commit/92c39e2a) | Setting the wallpaper works on Linux | MSedge |
| [`5ceb4a58`](https://github.com/gelenmedya/rustyfiles/commit/5ceb4a58) | A broken udev escape no longer panics on a non-ASCII label | MSedge |
| [`d92da5c7`](https://github.com/gelenmedya/rustyfiles/commit/d92da5c7) | Let the Size slider reach the smallest stop | Konstantin Pertsev |
| [`e55f110b`](https://github.com/gelenmedya/rustyfiles/commit/e55f110b) | Show selection checkboxes in the Recycle Bin | oakawol |
| [`74421960`](https://github.com/gelenmedya/rustyfiles/commit/74421960) | A new folder from the classic menu's New opens its name box | gelenmedya |
| [`25dc8964`](https://github.com/gelenmedya/rustyfiles/commit/25dc8964) | Contributors can take their Discord role through Linked Roles | gelenmedya |
| [`9b8a7bc2`](https://github.com/gelenmedya/rustyfiles/commit/9b8a7bc2) | Keep the doc comment on the indexer's rescanning flag | gelenmedya |
| [`c116e78e`](https://github.com/gelenmedya/rustyfiles/commit/c116e78e) | A damaged tags file is still kept aside instead of overwritten | gelenmedya |
| [`8a8bcd50`](https://github.com/gelenmedya/rustyfiles/commit/8a8bcd50) | The index save no longer forgets a change made while it was writing | gelenmedya |
| [`4a804c70`](https://github.com/gelenmedya/rustyfiles/commit/4a804c70) | A pasted picture saved as JPEG is laid on black where it is clear | gelenmedya |
| [`11f893ac`](https://github.com/gelenmedya/rustyfiles/commit/11f893ac) | A walk that is given up is really stopped, and a finished one is not waited for | gelenmedya |
| [`acdcd79e`](https://github.com/gelenmedya/rustyfiles/commit/acdcd79e) | F2 renames the folder under the keyboard in the folder tree | gelenmedya |
| [`9989c14e`](https://github.com/gelenmedya/rustyfiles/commit/9989c14e) | Archives with names Windows does not allow extract with underscores | gelenmedya |
| [`858a8526`](https://github.com/gelenmedya/rustyfiles/commit/858a8526) | The BatTray add-on icon is pinned to its 2.7.0 release | gelenmedya |
| [`4499ef14`](https://github.com/gelenmedya/rustyfiles/commit/4499ef14) | The Gujarati README is README.gu.md, as the language code says | gelenmedya |
| [`4f2bfa22`](https://github.com/gelenmedya/rustyfiles/commit/4f2bfa22) | The settings reset names the fields added since it was written | gelenmedya |
| [`c93c02db`](https://github.com/gelenmedya/rustyfiles/commit/c93c02db) | The dialog folder test uses a folder that exists | gelenmedya |
| [`90ce6fb4`](https://github.com/gelenmedya/rustyfiles/commit/90ce6fb4) | REAPER keeps Windows' own Open and Save dialog | gelenmedya |
| [`b33e6d42`](https://github.com/gelenmedya/rustyfiles/commit/b33e6d42) | Title Case keeps short endings after an apostrophe lowercase | MSedge |
| [`6d3765e1`](https://github.com/gelenmedya/rustyfiles/commit/6d3765e1) | A pasted picture saved as JPEG is laid on white where it is clear | gelenmedya |
| [`3788e8e5`](https://github.com/gelenmedya/rustyfiles/commit/3788e8e5) | The settings reset knows the extract question's setting | gelenmedya |
| [`fa9ec7eb`](https://github.com/gelenmedya/rustyfiles/commit/fa9ec7eb) | Start finds programs installed while Explorer is not running | gelenmedya |
| [`9930adc2`](https://github.com/gelenmedya/rustyfiles/commit/9930adc2) | Start shows the icon of a program it found by its shortcut | gelenmedya |
| [`0490d746`](https://github.com/gelenmedya/rustyfiles/commit/0490d746) | Linux: folder sizes are measured for the Size column | MSedge |
| [`bc414b21`](https://github.com/gelenmedya/rustyfiles/commit/bc414b21) | Cleanup: remove unused imports and mut qualifiers | Ruchir317 |
| [`90ac2f62`](https://github.com/gelenmedya/rustyfiles/commit/90ac2f62) | Properties: use icon_sized for folder header icons to match folder view (issue 639) | Ruchir317 |
| [`a91dbc62`](https://github.com/gelenmedya/rustyfiles/commit/a91dbc62) | Start's All apps shows every icon, not letters for the late ones | gelenmedya |
| [`1fb3b765`](https://github.com/gelenmedya/rustyfiles/commit/1fb3b765) | A renamed move no longer shows a huge transfer speed | MSedge |
| [`bae833c3`](https://github.com/gelenmedya/rustyfiles/commit/bae833c3) | Starting an app from Start no longer waits behind its icons | gelenmedya |
| [`a43e7375`](https://github.com/gelenmedya/rustyfiles/commit/a43e7375) | Win shortcuts keep working when another program's keyboard hook is slow | gelenmedya |
| [`b3b85aa1`](https://github.com/gelenmedya/rustyfiles/commit/b3b85aa1) | Settings reset knows the pinch zoom switch | gelenmedya |
| [`3c44d5b9`](https://github.com/gelenmedya/rustyfiles/commit/3c44d5b9) | Heavy video clips get a volume and mute control | gelenmedya |
| [`198930a2`](https://github.com/gelenmedya/rustyfiles/commit/198930a2) | Tests: archives nested three deep and a tar.gz in a zip open | gelenmedya |
| [`6378053d`](https://github.com/gelenmedya/rustyfiles/commit/6378053d) | Thumbnails from the shell no longer compete with your own work | gelenmedya |
| [`12ee97a6`](https://github.com/gelenmedya/rustyfiles/commit/12ee97a6) | A photo folder filling in uses less memory at its peak | gelenmedya |
| [`e054d48e`](https://github.com/gelenmedya/rustyfiles/commit/e054d48e) | A big photo on a stuck share no longer holds up other thumbnails | gelenmedya |
| [`8f5723e4`](https://github.com/gelenmedya/rustyfiles/commit/8f5723e4) | Typing a filter with Turkish letters in a huge folder is 2 to 3 times faster | gelenmedya |
| [`8b28f9ef`](https://github.com/gelenmedya/rustyfiles/commit/8b28f9ef) | The name index's big file is no longer touched every minute | gelenmedya |
| [`a8f400a4`](https://github.com/gelenmedya/rustyfiles/commit/a8f400a4) | A changed name index is written whole every half hour, not ten minutes | gelenmedya |
| [`a64eda72`](https://github.com/gelenmedya/rustyfiles/commit/a64eda72) | A quiet drive's index position is saved every five minutes, not every one | gelenmedya |
| [`45f932d7`](https://github.com/gelenmedya/rustyfiles/commit/45f932d7) | Cancel stops taking an archive out of an archive | gelenmedya |
| [`5e0463ea`](https://github.com/gelenmedya/rustyfiles/commit/5e0463ea) | Test: a nested archive copy from an earlier run is not counted | gelenmedya |
| [`93c051f1`](https://github.com/gelenmedya/rustyfiles/commit/93c051f1) | Scrolling a folder is cheaper: dates are written once a second | gelenmedya |

## ✅ Taken, conflict resolved by hand (81)

| Commit | Change | Author | Note |
|---|---|---|---|
| [`be460118`](https://github.com/gelenmedya/rustyfiles/commit/be460118) | Open/Save window placement: a setting for where on the monitor it opens (issue 1022) The Open/Save window already opens on the monitor of th | Dylan-ISE | conflicted in settings.rs settings_view.rs |
| [`9517d216`](https://github.com/gelenmedya/rustyfiles/commit/9517d216) | Refresh stale folder listings in the tree and columns | Nguyễn Trung Dũng | conflicted in folder_view.rs workspace.rs |
| [`3e6f477d`](https://github.com/gelenmedya/rustyfiles/commit/3e6f477d) | Files dropped on the sidebar Recycle Bin go into it | oakawol | conflicted in workspace.rs |
| [`90452e49`](https://github.com/gelenmedya/rustyfiles/commit/90452e49) | Add per-page and reset-all settings reset (issue 2143) | pham-noah | conflicted in lib.rs settings_view.rs |
| [`d0ced556`](https://github.com/gelenmedya/rustyfiles/commit/d0ced556) | Log drops on the sidebar Recycle Bin | oakawol | conflicted in workspace.rs |
| [`0835c139`](https://github.com/gelenmedya/rustyfiles/commit/0835c139) | home: filter Recent by creation date and size, sort it by size, and tick items out | Konstantin Pertsev | conflicted in folder_view.rs settings.rs |
| [`feb6807e`](https://github.com/gelenmedya/rustyfiles/commit/feb6807e) | The archive dialog asks for everything on one page | ericplane | conflicted in ctx_menu.rs lib.rs settings.rs |
| [`2c643300`](https://github.com/gelenmedya/rustyfiles/commit/2c643300) | Open file location for shortcuts and Recent, Copy name, narrow tabs without icon | Konstantin Pertsev | conflicted in ctx_menu.rs folder_view.rs workspace.rs |
| [`2c33c8c6`](https://github.com/gelenmedya/rustyfiles/commit/2c33c8c6) | Indexing progress: the settings' status line counts the entries a running build has listed | Dylan-ISE | conflicted in settings_view.rs |
| [`3bbbb80d`](https://github.com/gelenmedya/rustyfiles/commit/3bbbb80d) | The sidebar can hold groups of folders under names of your own | Juancinho | conflicted in ctx_menu.rs lib.rs settings.rs settings_view.rs workspace.rs |
| [`fea9a446`](https://github.com/gelenmedya/rustyfiles/commit/fea9a446) | Search result limit comes from settings.toml | oakawol | conflicted in folder_view.rs settings.rs |
| [`30b9de56`](https://github.com/gelenmedya/rustyfiles/commit/30b9de56) | Open a one-shot window for folder launches when an elevated instance runs | Konstantin Pertsev | conflicted in background.rs last_window.rs lib.rs |
| [`719968f5`](https://github.com/gelenmedya/rustyfiles/commit/719968f5) | A recent item on Home can open its file's location | t | conflicted in ctx_menu.rs folder_view.rs |
| [`bfd13a53`](https://github.com/gelenmedya/rustyfiles/commit/bfd13a53) | A drop on another column goes into that column's folder | Muhammad Abdullah | conflicted in folder_view.rs |
| [`b70f6247`](https://github.com/gelenmedya/rustyfiles/commit/b70f6247) | Remove drop staging after the transfer finishes | oakawol | conflicted in workspace.rs |
| [`666b4a76`](https://github.com/gelenmedya/rustyfiles/commit/666b4a76) | The tray icon shows the App icon you chose | JosueMeserom | conflicted in settings.rs |
| [`af82e1d7`](https://github.com/gelenmedya/rustyfiles/commit/af82e1d7) | The right button drop menu waits for the drag to end | oakawol | conflicted in workspace.rs |
| [`06148355`](https://github.com/gelenmedya/rustyfiles/commit/06148355) | The preview pane can show the diff of two selected files (1915) | SpaIderSheep | conflicted in settings.rs settings_view.rs workspace.rs |
| [`b6284ce8`](https://github.com/gelenmedya/rustyfiles/commit/b6284ce8) | A screen snip can play a shutter sound | t | conflicted in settings.rs |
| [`f11d33eb`](https://github.com/gelenmedya/rustyfiles/commit/f11d33eb) | The snip sound is two soft notes instead of a shutter click | t | conflicted in settings.rs |
| [`5bd9abda`](https://github.com/gelenmedya/rustyfiles/commit/5bd9abda) | Down in the address box puts the highlighted folder in the box | Ahmad Raza | conflicted in workspace.rs |
| [`ff758a6d`](https://github.com/gelenmedya/rustyfiles/commit/ff758a6d) | Items dropped back where they came from in an archive are not added again | gio735 | conflicted in workspace.rs |
| [`498d82df`](https://github.com/gelenmedya/rustyfiles/commit/498d82df) | The Discord links point to discord.gg/rustyfiles | t | conflicted in settings_view.rs |
| [`5fe14995`](https://github.com/gelenmedya/rustyfiles/commit/5fe14995) | Open with and Send to no longer wait behind the shell's menu work | pham-noah | conflicted in ctx_menu.rs |
| [`6701fcdd`](https://github.com/gelenmedya/rustyfiles/commit/6701fcdd) | Details view can limit selection to file names and icons | Konstantin Pertsev | conflicted in folder_view.rs settings.rs settings_view.rs |
| [`fa8d5fce`](https://github.com/gelenmedya/rustyfiles/commit/fa8d5fce) | Allow turning off edge refraction in maximized windows | Konstantin Pertsev | conflicted in settings.rs settings_view.rs |
| [`9d79e70e`](https://github.com/gelenmedya/rustyfiles/commit/9d79e70e) | Command line: unreachable extra folders no longer delay the window | ericplane | conflicted in lib.rs |
| [`48b36410`](https://github.com/gelenmedya/rustyfiles/commit/48b36410) | The snip has its earlier look back, in the chosen font, and its sound on | t | conflicted in settings.rs |
| [`6dcca704`](https://github.com/gelenmedya/rustyfiles/commit/6dcca704) | Choose the format of a picture pasted from the clipboard (#2795) A paste of a picture the clipboard holds (a bitmap or a PNG) always wrote a | Dylan-ISE | conflicted in settings.rs settings_view.rs |
| [`230035e8`](https://github.com/gelenmedya/rustyfiles/commit/230035e8) | rustyfiles 1.3.0-beta.1 | gelenmedya | conflicted in Cargo.lock |
| [`c540a528`](https://github.com/gelenmedya/rustyfiles/commit/c540a528) | The address bar measures folder names as drawn | oakawol | conflicted in workspace.rs |
| [`c76b94a0`](https://github.com/gelenmedya/rustyfiles/commit/c76b94a0) | Linux: file hashes work in the properties dialog | MSedge | conflicted in Cargo.lock |
| [`aef9986e`](https://github.com/gelenmedya/rustyfiles/commit/aef9986e) | Remove leftover conflict marker | Konstantin Pertsev | conflicted in folder_view.rs |
| [`8d7a4b5f`](https://github.com/gelenmedya/rustyfiles/commit/8d7a4b5f) | A touchpad pinch changes the item size (issue 2858) | pham-noah | conflicted in folder_view.rs settings.rs settings_view.rs |
| [`5d81bc21`](https://github.com/gelenmedya/rustyfiles/commit/5d81bc21) | A pinned folder keeps its own name in the sidebar | Oakawol | conflicted in folder_view.rs workspace.rs |
| [`c0558b0f`](https://github.com/gelenmedya/rustyfiles/commit/c0558b0f) | A new tab from a search opens its folder | oakawol | conflicted in workspace.rs |
| [`b6904049`](https://github.com/gelenmedya/rustyfiles/commit/b6904049) | The Folders first switch reaches folders shown before | oakawol | conflicted in folder_view.rs |
| [`38fafeca`](https://github.com/gelenmedya/rustyfiles/commit/38fafeca) | feat(settings): offer installed inalterm add-on in Terminal selector | Paul C. | conflicted in ctx_menu.rs settings_view.rs |
| [`32261403`](https://github.com/gelenmedya/rustyfiles/commit/32261403) | Fix merge delimiter and path arg in folder_view.rs | Konstantin Pertsev | conflicted in folder_view.rs |
| [`31296002`](https://github.com/gelenmedya/rustyfiles/commit/31296002) | An archive inside an archive opens like one on disk | oakawol | conflicted in ctx_menu.rs folder_view.rs |
| [`415553f8`](https://github.com/gelenmedya/rustyfiles/commit/415553f8) | Archive folders show their files in the Columns layout | Oakawol | conflicted in folder_view.rs |
| [`28720559`](https://github.com/gelenmedya/rustyfiles/commit/28720559) | Open with extracts a file inside an archive first | oakawol | conflicted in ctx_menu.rs folder_view.rs |
| [`ae3fd00b`](https://github.com/gelenmedya/rustyfiles/commit/ae3fd00b) | QuickLook previews an item inside an archive | Oakawol | conflicted in workspace.rs |
| [`a9b43868`](https://github.com/gelenmedya/rustyfiles/commit/a9b43868) | Space on Home opens DirectLook for the selected item (3024) | Oakawol | conflicted in folder_view.rs |
| [`17460535`](https://github.com/gelenmedya/rustyfiles/commit/17460535) | The tab menu has Open in File Explorer | Muhammad Abdullah | conflicted in workspace.rs |
| [`65012b32`](https://github.com/gelenmedya/rustyfiles/commit/65012b32) | Home Recent shows the Windows icons folders show | Oakawol | conflicted in folder_view.rs |
| [`ccbec8b1`](https://github.com/gelenmedya/rustyfiles/commit/ccbec8b1) | New folder with selection shows in the normal menu | Oakawol | conflicted in ctx_menu.rs |
| [`5c5d5bc1`](https://github.com/gelenmedya/rustyfiles/commit/5c5d5bc1) | A double click can close a tab, with a switch in Settings | Muhammad Abdullah | conflicted in settings.rs settings_view.rs workspace.rs |
| [`14242ee4`](https://github.com/gelenmedya/rustyfiles/commit/14242ee4) | A drag resting on a folder of the address bar opens it | ericplane | conflicted in settings_view.rs workspace.rs |
| [`a7d8cd33`](https://github.com/gelenmedya/rustyfiles/commit/a7d8cd33) | New tabs can open beside the current one | ericplane | conflicted in settings.rs settings_view.rs workspace.rs |
| [`ebcf63ea`](https://github.com/gelenmedya/rustyfiles/commit/ebcf63ea) | Bulk rename no longer shows item cards from the folder behind it | Muhammad Abdullah | conflicted in workspace.rs |
| [`6813a937`](https://github.com/gelenmedya/rustyfiles/commit/6813a937) | Move to a folder can move to any folder you choose | ericplane | conflicted in ctx_menu.rs settings.rs |
| [`1deacd7e`](https://github.com/gelenmedya/rustyfiles/commit/1deacd7e) | Force-stop in-use USB drives and allow reconnect | Konstantin Pertsev | conflicted in admin_helper.rs lib.rs workspace.rs |
| [`cf38d93e`](https://github.com/gelenmedya/rustyfiles/commit/cf38d93e) | Files and folders can be deleted from Disk usage | ericplane | conflicted in folder_view.rs workspace.rs |
| [`fdf0fc70`](https://github.com/gelenmedya/rustyfiles/commit/fdf0fc70) | Open and Save suggest names as you type in the File name box | ericplane | conflicted in workspace.rs |
| [`dea8b7af`](https://github.com/gelenmedya/rustyfiles/commit/dea8b7af) | Add a USB stop and resume hotkey | Konstantin Pertsev | conflicted in admin_helper.rs lib.rs settings.rs settings_view.rs |
| [`ec25958e`](https://github.com/gelenmedya/rustyfiles/commit/ec25958e) | The sidebar can list the folders visited last | ericplane | conflicted in settings.rs settings_view.rs workspace.rs |
| [`a7e6bedf`](https://github.com/gelenmedya/rustyfiles/commit/a7e6bedf) | The command bar can have Send with Ferry and AirDrop buttons | Skryx Dev | conflicted in ctx_menu.rs settings_view.rs workspace.rs |
| [`cb262d3c`](https://github.com/gelenmedya/rustyfiles/commit/cb262d3c) | Archives use rarchive 0.1.2: faster small files, split 7z and ZIP sets | gelenmedya | conflicted in Cargo.lock |
| [`0f76149b`](https://github.com/gelenmedya/rustyfiles/commit/0f76149b) | Extracting over files that exist asks, as copying does | ericplane | conflicted in settings.rs settings_view.rs |
| [`2ad90d81`](https://github.com/gelenmedya/rustyfiles/commit/2ad90d81) | Spring-loaded folders can return to the origin folder during a drag | NKrN2 | conflicted in folder_view.rs workspace.rs |
| [`37ccec6a`](https://github.com/gelenmedya/rustyfiles/commit/37ccec6a) | The heatmap's colours tell days, weeks and months apart | Juancinho | conflicted in folder_view.rs |
| [`2e6eba2d`](https://github.com/gelenmedya/rustyfiles/commit/2e6eba2d) | The heatmap can show the age as a column of badges in Details | Juancinho | conflicted in folder_view.rs settings.rs settings_view.rs |
| [`e4ccea91`](https://github.com/gelenmedya/rustyfiles/commit/e4ccea91) | A triple click on a tab no longer closes the next tab | gelenmedya | conflicted in workspace.rs |
| [`0d40c995`](https://github.com/gelenmedya/rustyfiles/commit/0d40c995) | The heatmap's colours tell days, weeks and months apart | Juancinho | conflicted in folder_view.rs |
| [`247b5f54`](https://github.com/gelenmedya/rustyfiles/commit/247b5f54) | The heatmap can show the age as a column of badges in Details | Juancinho | conflicted in folder_view.rs settings.rs settings_view.rs |
| [`b0fc2588`](https://github.com/gelenmedya/rustyfiles/commit/b0fc2588) | A hover card's long name wraps inside the card instead of being cut | gelenmedya | conflicted in folder_view.rs |
| [`89fca9e4`](https://github.com/gelenmedya/rustyfiles/commit/89fca9e4) | A file's menu lists Send to once again | gelenmedya | conflicted in ctx_menu.rs |
| [`18d0cdba`](https://github.com/gelenmedya/rustyfiles/commit/18d0cdba) | An sftp folder keeps its address in the crumbs | Oakawol | conflicted in workspace.rs |
| [`1f682b7a`](https://github.com/gelenmedya/rustyfiles/commit/1f682b7a) | The program starts faster: the settings file is read once, not per key | gelenmedya | conflicted in installer.rs settings.rs |
| [`22cfea3d`](https://github.com/gelenmedya/rustyfiles/commit/22cfea3d) | The tray process gives its memory back after the last window closes | gelenmedya | conflicted in last_window.rs |
| [`c118ca4d`](https://github.com/gelenmedya/rustyfiles/commit/c118ca4d) | Frames with a huge selection draw faster: the command bar only counts | gelenmedya | conflicted in workspace.rs |
| [`94234419`](https://github.com/gelenmedya/rustyfiles/commit/94234419) | Changing the sort of a huge folder no longer freezes the window | gelenmedya | conflicted in folder_view.rs |
| [`39a086d2`](https://github.com/gelenmedya/rustyfiles/commit/39a086d2) | Grouping a big folder by date, type or size is up to 6 times faster | gelenmedya | conflicted in folder_view.rs |
| [`f42a8bde`](https://github.com/gelenmedya/rustyfiles/commit/f42a8bde) | A file changing in a huge watched folder updates the list faster | gelenmedya | conflicted in folder_view.rs |
| [`2c71b29c`](https://github.com/gelenmedya/rustyfiles/commit/2c71b29c) | A new sort of a huge folder still lands while folder sizes are measured | gelenmedya | conflicted in folder_view.rs |
| [`b5a9a485`](https://github.com/gelenmedya/rustyfiles/commit/b5a9a485) | The list no longer prepares screen reader texts nobody is reading | gelenmedya | conflicted in folder_view.rs |
| [`24c4beab`](https://github.com/gelenmedya/rustyfiles/commit/24c4beab) | Sorting a folder that is still loading no longer sorts it twice | gelenmedya | conflicted in folder_view.rs |
| [`72939eb8`](https://github.com/gelenmedya/rustyfiles/commit/72939eb8) | Enter or a click in the Settings search shows the results again | gelenmedya | conflicted in settings_view.rs |
| [`ce4907ca`](https://github.com/gelenmedya/rustyfiles/commit/ce4907ca) | Scrolling a folder no longer builds its first row twice every frame | gelenmedya | conflicted in folder_view.rs |
| [`6a7b1f02`](https://github.com/gelenmedya/rustyfiles/commit/6a7b1f02) | The sidebar can be dragged wider than 420 px | gelenmedya | conflicted in workspace.rs |

## 🟡 Partly taken (only the parts in files tFiles kept) (27)

| Commit | Change | Author | Note |
|---|---|---|---|
| [`3ab72efe`](https://github.com/gelenmedya/rustyfiles/commit/3ab72efe) | Start can show pinned apps and all apps together | YoungJune | 4/8 of its files were removed in tFiles; the rest came in |
| [`e5fe0357`](https://github.com/gelenmedya/rustyfiles/commit/e5fe0357) | Fix desktop marquee, Ctrl+A and activation | Konstantin Pertsev | 2/3 of its files were removed in tFiles; the rest came in |
| [`12aabe53`](https://github.com/gelenmedya/rustyfiles/commit/12aabe53) | Dock tray: a message that arrives during a wait does not wait again | MSedge | 4/5 of its files were removed in tFiles; the rest came in |
| [`2c29629b`](https://github.com/gelenmedya/rustyfiles/commit/2c29629b) | Keep Win+E and Ctrl+N new-window behavior consistent with Explorer This PC vs Home | shteudguy | 1/7 of its files were removed in tFiles; the rest came in |
| [`36dc58ea`](https://github.com/gelenmedya/rustyfiles/commit/36dc58ea) | The control centre's Wi-Fi list can scan for networks again | t | 1/2 of its files were removed in tFiles; the rest came in |
| [`b74c509b`](https://github.com/gelenmedya/rustyfiles/commit/b74c509b) | A program removed or added while Start is open shows up within seconds | cbhat5 | 1/2 of its files were removed in tFiles; the rest came in |
| [`fdd87543`](https://github.com/gelenmedya/rustyfiles/commit/fdd87543) | Settings shows at once what the Dock's menu changes | cbhat5 | 2/3 of its files were removed in tFiles; the rest came in |
| [`6d1d9d98`](https://github.com/gelenmedya/rustyfiles/commit/6d1d9d98) | Copy, cut and paste keep working when another shell call hangs | t | 2/6 of its files were removed in tFiles; the rest came in |
| [`e2d7845d`](https://github.com/gelenmedya/rustyfiles/commit/e2d7845d) | Win+Tab opens the window switcher when Explorer is not the shell | t | 1/4 of its files were removed in tFiles; the rest came in |
| [`77d739bc`](https://github.com/gelenmedya/rustyfiles/commit/77d739bc) | The Dock's safe-removal button shows for an external SSD or hard disk | cbhat5 | 1/2 of its files were removed in tFiles; the rest came in |
| [`95477ea9`](https://github.com/gelenmedya/rustyfiles/commit/95477ea9) | Keep hooked Alt+Tab switcher non-activating and clean up stale chord state | NKrN2 | 2/5 of its files were removed in tFiles; the rest came in |
| [`faff1caf`](https://github.com/gelenmedya/rustyfiles/commit/faff1caf) | The shell takes the volume keys as one of the dock parts (2761) | pham-noah | 3/4 of its files were removed in tFiles; the rest came in |
| [`d600b6a4`](https://github.com/gelenmedya/rustyfiles/commit/d600b6a4) | The volume keys part has its failure line and probe name (2761) | pham-noah | 3/4 of its files were removed in tFiles; the rest came in |
| [`174f762d`](https://github.com/gelenmedya/rustyfiles/commit/174f762d) | Add-on cards show their logos and have their own Check and Settings | gelenmedya | 3/7 of its files were removed in tFiles; the rest came in |
| [`b68ba4c2`](https://github.com/gelenmedya/rustyfiles/commit/b68ba4c2) | The New Year's decorations can be kept off the Dock | Joaquin Gonzalez | 6/10 of its files were removed in tFiles; the rest came in |
| [`7285485b`](https://github.com/gelenmedya/rustyfiles/commit/7285485b) | The Dock's icons can be highlighted instead of magnified | Joaquin Gonzalez | 3/5 of its files were removed in tFiles; the rest came in |
| [`2c5e1894`](https://github.com/gelenmedya/rustyfiles/commit/2c5e1894) | Edit panel opens the right island page | Oakawol | 1/2 of its files were removed in tFiles; the rest came in |
| [`0d534d71`](https://github.com/gelenmedya/rustyfiles/commit/0d534d71) | Tray icons hear the pointer hover | oakawol | 3/4 of its files were removed in tFiles; the rest came in |
| [`d4757f7d`](https://github.com/gelenmedya/rustyfiles/commit/d4757f7d) | Explorer's icons no longer show under a see-through desktop (2782) | denfry | 2/7 of its files were removed in tFiles; the rest came in |
| [`c7f950a7`](https://github.com/gelenmedya/rustyfiles/commit/c7f950a7) | The Dock's badge count stays smooth while an icon grows | gelenmedya | 1/2 of its files were removed in tFiles; the rest came in |
| [`cc915756`](https://github.com/gelenmedya/rustyfiles/commit/cc915756) | The Start panel opens in the middle with Start and search in the middle | gelenmedya | 2/3 of its files were removed in tFiles; the rest came in |
| [`29c90df2`](https://github.com/gelenmedya/rustyfiles/commit/29c90df2) | Win+A and Win+N open the Dock's control centre and notifications | gelenmedya | 3/8 of its files were removed in tFiles; the rest came in |
| [`4d47ad92`](https://github.com/gelenmedya/rustyfiles/commit/4d47ad92) | Add-ons live beside rustyfiles' folder, so an update no longer ends them | gelenmedya | 1/3 of its files were removed in tFiles; the rest came in |
| [`b498e90c`](https://github.com/gelenmedya/rustyfiles/commit/b498e90c) | inalterm and HyperTask are in the Start menu, so a search finds them | gelenmedya | 1/2 of its files were removed in tFiles; the rest came in |
| [`530eb8f6`](https://github.com/gelenmedya/rustyfiles/commit/530eb8f6) | Windowed add-ons can put a shortcut on the desktop from their card | gelenmedya | 2/3 of its files were removed in tFiles; the rest came in |
| [`663a7371`](https://github.com/gelenmedya/rustyfiles/commit/663a7371) | The speed test counts an app's helper processes, not only its window's | gelenmedya | 1/2 of its files were removed in tFiles; the rest came in |
| [`21a60ecd`](https://github.com/gelenmedya/rustyfiles/commit/21a60ecd) | HyperIsland no longer reads Bluetooth every 3 seconds all day | gelenmedya | 1/2 of its files were removed in tFiles; the rest came in |

## ⛔ Left out (only touches a feature tFiles removed) (19)

| Commit | Change | Author | Note |
|---|---|---|---|
| [`0e164589`](https://github.com/gelenmedya/rustyfiles/commit/0e164589) | The Alt+Tab switcher brings the chosen window forward off the interface thread | Oakawol | all 1 files were removed in tFiles |
| [`0bac7e26`](https://github.com/gelenmedya/rustyfiles/commit/0bac7e26) | The Start app menu can pin an app to the dock | Oakawol | all 1 files were removed in tFiles |
| [`56e5e324`](https://github.com/gelenmedya/rustyfiles/commit/56e5e324) | Volume keys beside Explorer show only the Windows bar | oakawol | all 1 files were removed in tFiles |
| [`7f5d7344`](https://github.com/gelenmedya/rustyfiles/commit/7f5d7344) | A hidden status button gives Windows own icon back to the strip | oakawol | all 2 files were removed in tFiles |
| [`752e0276`](https://github.com/gelenmedya/rustyfiles/commit/752e0276) | Minimized windows no longer fly to the hidden dock | pham-noah | all 2 files were removed in tFiles |
| [`127fd0db`](https://github.com/gelenmedya/rustyfiles/commit/127fd0db) | dock: use 200ms transition between maximized bar and floating islands | Konstantin Pertsev | all 1 files were removed in tFiles |
| [`42160746`](https://github.com/gelenmedya/rustyfiles/commit/42160746) | The store's theme list is read whole instead of cut at 1 MB | t | all 2 files were removed in tFiles |
| [`e4e4bc34`](https://github.com/gelenmedya/rustyfiles/commit/e4e4bc34) | Dock icons sit in the middle of the island, not two px low | t | all 1 files were removed in tFiles |
| [`6f0cb9cc`](https://github.com/gelenmedya/rustyfiles/commit/6f0cb9cc) | The control centre's Wi-Fi and Bluetooth tiles leave out their versions | gelenmedya | all 1 files were removed in tFiles |
| [`05fddabf`](https://github.com/gelenmedya/rustyfiles/commit/05fddabf) | The taskbar hidden by the dock is not re-hidden against a fight for ever Issue 2842: on a Windows 10 22H2 machine Explorer showed its taskba | Dylan-ISE | all 2 files were removed in tFiles |
| [`fe529cd7`](https://github.com/gelenmedya/rustyfiles/commit/fe529cd7) | fix(dock): guard grown-panel release reopen race and avoid narrow-island pin overlap | jokwa135 | all 2 files were removed in tFiles |
| [`5690e594`](https://github.com/gelenmedya/rustyfiles/commit/5690e594) | The one bar stands whole again after a fullscreen program | Oakawol | all 1 files were removed in tFiles |
| [`a703a7df`](https://github.com/gelenmedya/rustyfiles/commit/a703a7df) | feat(dock): support animated GIF/WebP/APNG custom Start button icons | jokwa135 | all 3 files were removed in tFiles |
| [`c658c4e4`](https://github.com/gelenmedya/rustyfiles/commit/c658c4e4) | fix(dock): keep auto-hidden dock open while hover preview is shown | Paul C. | all 1 files were removed in tFiles |
| [`c4762e26`](https://github.com/gelenmedya/rustyfiles/commit/c4762e26) | The tray strip's hover builds again on main | gelenmedya | all 1 files were removed in tFiles |
| [`2cfb579c`](https://github.com/gelenmedya/rustyfiles/commit/2cfb579c) | A long animated Start icon holds at most 120 frames | gelenmedya | all 1 files were removed in tFiles |
| [`76e219fc`](https://github.com/gelenmedya/rustyfiles/commit/76e219fc) | Idle pinned apps stand on the left on every monitor | oakawol | all 3 files were removed in tFiles |
| [`b854b6ce`](https://github.com/gelenmedya/rustyfiles/commit/b854b6ce) | The add-on list test accepts a community add-on that names its author | gelenmedya | all 1 files were removed in tFiles |
| [`fa1f5dc3`](https://github.com/gelenmedya/rustyfiles/commit/fa1f5dc3) | Another monitor's taskbar is hidden again while a video plays full screen | gelenmedya | all 5 files were removed in tFiles |
