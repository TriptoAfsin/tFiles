# Upstream sync, 2026-12-20: what came in from rustyfiles

Upstream `gelenmedya/rustyfiles` `main` merged into `tfiles` (509 upstream commits, not counting merge commits), on the branch
`sync-2026-12-20`. Rule, as on 2026-12-16: take every upstream fix and improvement, keep every tFiles change, and keep out what belongs
to the features tFiles removed (Dock, Start, desktop and shell replacement, HyperDownload, add-on store, speed test, pointer blur).
Linux work is taken.

The big one in this round is upstream's move to the official GPUI (its fork `rf-gpui`) and gpui-kit 1.0: `gpui_windows` is now
`gpui_platform_windows`, and `Path<Pixels>` is `Path`. tFiles' own code was moved over with it.

| Result | Commits |
|---|---|
| ✅ Taken as is | 210 |
| ✅ Taken, conflict resolved or fitted by hand | 194 |
| 🟡 Partly taken (only the parts in files tFiles kept) | 61 |
| ⛔ Left out (only touches a feature tFiles removed) | 44 |

## Conflicts and how they were settled

| File | tFiles side | Upstream side | Result |
|---|---|---|---|
| 57 Dock, shell, desktop, add-on, HyperDownload, speed-test, pointer-blur, tray-host files | deleted | changed | stay deleted |
| `dock/recent_apps.rs`, `rf-win` `dock/ghost.rs`, `dock/recents.rs` (new upstream) | - | added, for the Dock | left out |
| `clip_panel.rs`, `rf-core` and `rf-win` `cliphist/` (new upstream) | - | Win+V clipboard history, shell mode only | left out |
| `rf-win/src/startup` | - | moved into the new crate `rf-startup` | taken |
| `Cargo.toml` | `rf-shellguard` out | `rf-startup`, `rf-linux`, gpui-kit 1.0, the rf-gpui patches | upstream's, without `rf-shellguard` |
| `build.rs` | `tfiles_themes()` | `delay_load()`, `debug_stack()` | both |
| `brand.rs` | wordmark trimmed | the new GPUI's image type | upstream's type, tFiles' wordmark |
| `ctx_menu.rs` | background menu prepared ahead (`prepared_bg`), accent and grouped rows | "Show more options" held back dropped, admin terminal as a side button (`with_admin_terminal`) | tFiles' preparing and grouping with upstream's admin button; inalterm left out |
| `folder_view.rs` | Cards/List drives toggle, empty-space click clears the selection | drive names, the home page keeps its scroll | both |
| `installer.rs` | donate strip removed | restart saves tabs first, rate-limit waits, first start registers nothing | upstream's tests, without the coffee strip |
| `lib.rs` | removals, `tfiles_themes`, `typeahead`, `win_e` | `#[cfg(windows)]` on Windows-only modules, `theme_bundle`, named start-check thread | both |
| `settings.rs` | menu density and accent icons, renderer without the Dock, folder-icons test | Dock fields, minimize flight, text size, renderer read from the file | upstream's text size and renderer reading on tFiles' renderer; Dock fields left out |
| `settings_reset.rs` | tFiles' keys (`menu_density`, `tfiles_folder_icons_done`) | Dock and add-on keys, `tab_focus_cycle` | tFiles' lists plus `tab_focus_cycle` |
| `settings_view.rs` | tFiles About links, shell switch removed | sign-out offer for the shell, Reddit link, pointer-blur search words | tFiles' side plus the Reddit link |
| `snip/mod.rs` | the built-in snip | hand-over to the HyperSnip add-on | built-in snip only |
| `taskbar_autohide.rs` | release only | the note is kept when Explorer does not answer | upstream's fix on tFiles' smaller file |
| `workspace.rs`, `ops.rs`, `seasonal.rs`, `status_center.rs`, `properties_view.rs`, `run_mode.rs`, `settings_merge.rs`, `settings_transfer.rs`, `settings_related.rs` | removals | fixes next to Dock / HyperDownload / add-on code | the fixes kept, the removed features left out |
| `Cargo.lock` | `cfb` dropped | new crates | upstream's, without `rf-shellguard` and `cfb` |

Upstream code that reached a removed feature and was cut back to fit: the admin terminal no longer looks for the inalterm add-on;
the Downloads page is not let go on a tab change (there is none); the uninstall check no longer looks at the add-ons folder; the
renderer mode has no Dock process to ask about; Settings › pages on Linux keep every page (tFiles has no Dock or desktop page);
"reuse the open window" no longer marks the desktop's open; `theme_bundle` keeps its own copy of the theme market's id check; the
settings import no longer knows `dock_start_icon` or `hd_downloads`; the minimize flight's one-time migration is out.

Tests changed with that: the coffee-strip, minimize-flight, Dock power-button, Dock-pages-on-Linux, Dock-pin, theme-market
catalogue and HyperDownload import tests are out. The Settings search test (issue 3448) keeps its Scrolling page check without the
HyperMouse rows, and the fonts test (new upstream) loads only Inal Sans (the Bricolage face left with the speed test).

Left in on purpose: the keyboard layer's Win+V keys (`ClipKey` in `rf-win/src/winkey`) are woven into the layer; without the panel
they are never asked for. Taking them out is a later clean-up.

## ✅ Taken as is (210)

| Commit | Change | Author |
|---|---|---|
| [`cad4c0cc`](https://github.com/gelenmedya/rustyfiles/commit/cad4c0cc) | Online only files reach the bin without a download | Oakawol |
| [`c1cc3273`](https://github.com/gelenmedya/rustyfiles/commit/c1cc3273) | Deleting to the bin asks no second question | oakawol |
| [`ba143ec6`](https://github.com/gelenmedya/rustyfiles/commit/ba143ec6) | A shared shortcut name is settled by its target | Oakawol |
| [`2353366b`](https://github.com/gelenmedya/rustyfiles/commit/2353366b) | The classic app test names no real program | Oakawol |
| [`47f04a64`](https://github.com/gelenmedya/rustyfiles/commit/47f04a64) | fix(winkey): resync believed Alt when watch_chord closes a held chord | Paul C. |
| [`118dcfa7`](https://github.com/gelenmedya/rustyfiles/commit/118dcfa7) | The DirectLook preview comes in front of the main window | Oakawol |
| [`4583f72e`](https://github.com/gelenmedya/rustyfiles/commit/4583f72e) | Phone photos show their thumbnails instead of icons | Konstantinos Litsios |
| [`16215e13`](https://github.com/gelenmedya/rustyfiles/commit/16215e13) | The updater reads packages with zip 9.9, which has no known flaws | gelenmedya |
| [`d4db84a3`](https://github.com/gelenmedya/rustyfiles/commit/d4db84a3) | Support remote Win+E and Win+Space shortcuts | abdukabirov |
| [`475f9f36`](https://github.com/gelenmedya/rustyfiles/commit/475f9f36) | SFTP: files keep their modification time both ways | denfry |
| [`3eee7e64`](https://github.com/gelenmedya/rustyfiles/commit/3eee7e64) | Git works on Linux: status, branches, commit, pull and push | MSedge |
| [`8cf9cb7e`](https://github.com/gelenmedya/rustyfiles/commit/8cf9cb7e) | Media the built-in player handles keeps it in the preview pane | yusufmntm |
| [`29f479a2`](https://github.com/gelenmedya/rustyfiles/commit/29f479a2) | An open Recycle Bin page follows the bin when it is emptied elsewhere | gelenmedya |
| [`30c0753a`](https://github.com/gelenmedya/rustyfiles/commit/30c0753a) | Desktop menus open at the pointer on mixed-DPI secondary displays | Sahar Zolberg |
| [`8cfea702`](https://github.com/gelenmedya/rustyfiles/commit/8cfea702) | Recycle Bin works on Linux: list, restore, delete and empty | MSedge |
| [`1b1df2ca`](https://github.com/gelenmedya/rustyfiles/commit/1b1df2ca) | A new window reads Windows' recent items without opening every link again | gelenmedya |
| [`7026bb38`](https://github.com/gelenmedya/rustyfiles/commit/7026bb38) | Open pasted web addresses from HyperSearch | Nadeem |
| [`f1d9a666`](https://github.com/gelenmedya/rustyfiles/commit/f1d9a666) | A program started from rustyfiles opens on the monitor you clicked on | gelenmedya |
| [`4fe20f38`](https://github.com/gelenmedya/rustyfiles/commit/4fe20f38) | Linux: a typed program runs from the address field | MSedge |
| [`fae4fa8c`](https://github.com/gelenmedya/rustyfiles/commit/fae4fa8c) | The Bluetooth tile no longer follows a radio that is missing for a moment | gelenmedya |
| [`26b38fe5`](https://github.com/gelenmedya/rustyfiles/commit/26b38fe5) | The sidebar goes back to its top when Home opens | Muhammad Abdullah |
| [`66af215f`](https://github.com/gelenmedya/rustyfiles/commit/66af215f) | Quick search starts an app through the shell thread, ahead of its queue | gelenmedya |
| [`8b2c9fc3`](https://github.com/gelenmedya/rustyfiles/commit/8b2c9fc3) | FTP folders with a space in their name list their files | gelenmedya |
| [`a0a30cee`](https://github.com/gelenmedya/rustyfiles/commit/a0a30cee) | Searching inside a cloud folder on an indexed drive uses the folder's own index | gelenmedya |
| [`22e8c427`](https://github.com/gelenmedya/rustyfiles/commit/22e8c427) | The Bluetooth switch works, and its tile stays on a missed listing | Ondy |
| [`029feb6f`](https://github.com/gelenmedya/rustyfiles/commit/029feb6f) | A radio's switch still asks Windows for access where that answers | gelenmedya |
| [`e2eade58`](https://github.com/gelenmedya/rustyfiles/commit/e2eade58) | Find duplicates leaves system-marked and drive-level Windows files unticked | gelenmedya |
| [`c3f89ac1`](https://github.com/gelenmedya/rustyfiles/commit/c3f89ac1) | Extracting an archive that will not fit says how much it needs first | gelenmedya |
| [`da5f1106`](https://github.com/gelenmedya/rustyfiles/commit/da5f1106) | Google Drive is found on any drive letter or folder, not only G: and H: | gelenmedya |
| [`07419f3a`](https://github.com/gelenmedya/rustyfiles/commit/07419f3a) | The sidebar that slides out of the icon rail scrolls to its last row | gelenmedya |
| [`96cf4eff`](https://github.com/gelenmedya/rustyfiles/commit/96cf4eff) | Unpacking over an earlier copy is not refused for lack of room | gelenmedya |
| [`3291ce35`](https://github.com/gelenmedya/rustyfiles/commit/3291ce35) | A fast second tap of the Windows key no longer opens Start twice | gelenmedya |
| [`395c30b6`](https://github.com/gelenmedya/rustyfiles/commit/395c30b6) | The Recycle Bin search test finds the two functions it uses | gelenmedya |
| [`0fb4c22c`](https://github.com/gelenmedya/rustyfiles/commit/0fb4c22c) | A folder copied into itself is refused before anything is made | gelenmedya |
| [`efb5f6cb`](https://github.com/gelenmedya/rustyfiles/commit/efb5f6cb) | Turning off Start with Windows removes the sign-in task even if the Run value fails | gelenmedya |
| [`dc50ebfb`](https://github.com/gelenmedya/rustyfiles/commit/dc50ebfb) | The Bluetooth tile keeps its connected state through a missed reading | Ondy |
| [`d7ce7859`](https://github.com/gelenmedya/rustyfiles/commit/d7ce7859) | A picture type with a third-party thumbnail DLL is decoded by us first | gelenmedya |
| [`d2ccf059`](https://github.com/gelenmedya/rustyfiles/commit/d2ccf059) | Open pasted file and folder paths from HyperSearch | Nadeem |
| [`fb5ae1f6`](https://github.com/gelenmedya/rustyfiles/commit/fb5ae1f6) | The preview pane shows a program's, a shortcut's or a .url's icon | pham-noah |
| [`4ad5ac0f`](https://github.com/gelenmedya/rustyfiles/commit/4ad5ac0f) | The Windows key no longer opens both Start menus | cbhat5 |
| [`f5da7b67`](https://github.com/gelenmedya/rustyfiles/commit/f5da7b67) | test(winkey): wait for opening Chord before asserting Lost order | Paul C. |
| [`69fbec82`](https://github.com/gelenmedya/rustyfiles/commit/69fbec82) | The one bar is drawn plain on a monitor the glass refuses | gelenmedya |
| [`76cd9357`](https://github.com/gelenmedya/rustyfiles/commit/76cd9357) | A folder's or shortcut's icon is never fetched from another computer | gelenmedya |
| [`719640d3`](https://github.com/gelenmedya/rustyfiles/commit/719640d3) | A thumbnail decodes one frame and no file beyond a size limit | gelenmedya |
| [`e69f51a3`](https://github.com/gelenmedya/rustyfiles/commit/e69f51a3) | The dock stays when Zoom's floating thumbnail is in front | cbhat5 |
| [`268e75b3`](https://github.com/gelenmedya/rustyfiles/commit/268e75b3) | Welpeper Live is recognised as a live wallpaper app | mrsayrws |
| [`934af5ff`](https://github.com/gelenmedya/rustyfiles/commit/934af5ff) | inalterm 0.1.4 in the add-on list | gelenmedya |
| [`7d7818da`](https://github.com/gelenmedya/rustyfiles/commit/7d7818da) | Pin to Start confirms the full program path before matching | Konstantin Pertsev |
| [`12e55674`](https://github.com/gelenmedya/rustyfiles/commit/12e55674) | A menu that fits its window no longer shows a scroll bar when scaled | gelenmedya |
| [`54cc2163`](https://github.com/gelenmedya/rustyfiles/commit/54cc2163) | Preview video plays every time in a Remote Desktop session | CHKoo |
| [`203b9c50`](https://github.com/gelenmedya/rustyfiles/commit/203b9c50) | Tell an inf file by its extension | Oakawol |
| [`4a032149`](https://github.com/gelenmedya/rustyfiles/commit/4a032149) | The Performance page's line in Settings is in English too | gelenmedya |
| [`9d551e5b`](https://github.com/gelenmedya/rustyfiles/commit/9d551e5b) | The new texts of 1.3.0 are in all 47 languages | gelenmedya |
| [`7363fd43`](https://github.com/gelenmedya/rustyfiles/commit/7363fd43) | The Setup file shows the rustyfiles icon | gelenmedya |
| [`c9b1d6f6`](https://github.com/gelenmedya/rustyfiles/commit/c9b1d6f6) | The admin helper's dialogs are in Russian on a Russian Windows | dedizyum-oss |
| [`8632f974`](https://github.com/gelenmedya/rustyfiles/commit/8632f974) | README: the add-on store and HyperMouse are in 1.3.0 | gelenmedya |
| [`ef374a24`](https://github.com/gelenmedya/rustyfiles/commit/ef374a24) | PDF pages can be saved as pictures wider than 4096 px, up to 600 dpi | Muhammad Abdullah |
| [`0e7489f1`](https://github.com/gelenmedya/rustyfiles/commit/0e7489f1) | A menu that fits the screen never shows a scroll bar | gelenmedya |
| [`ad00c234`](https://github.com/gelenmedya/rustyfiles/commit/ad00c234) | A pinned folder shows the shell32 or imageres icon its user chose | gelenmedya |
| [`69d7f9d9`](https://github.com/gelenmedya/rustyfiles/commit/69d7f9d9) | CI checks the app itself for Linux, for information | gelenmedya |
| [`581efd91`](https://github.com/gelenmedya/rustyfiles/commit/581efd91) | Take out an example file that slipped into a merge | gelenmedya |
| [`eddc66dc`](https://github.com/gelenmedya/rustyfiles/commit/eddc66dc) | A delete that needs administrator rights asks for them again | gelenmedya |
| [`dcc8d8d7`](https://github.com/gelenmedya/rustyfiles/commit/dcc8d8d7) | Cache sidebar and breadcrumb path lookups | Konstantin Pertsev |
| [`6addf645`](https://github.com/gelenmedya/rustyfiles/commit/6addf645) | HyperSearch opens a path written with %appdata% or another variable | gelenmedya |
| [`25fc7364`](https://github.com/gelenmedya/rustyfiles/commit/25fc7364) | Wallpaper Engine finds its place as the shell on Windows 10 | gelenmedya |
| [`95818014`](https://github.com/gelenmedya/rustyfiles/commit/95818014) | The confirmation dialog follows the popup material | Oakawol |
| [`bd2eabde`](https://github.com/gelenmedya/rustyfiles/commit/bd2eabde) | A folder's row no longer shows a few-pixel icon | gelenmedya |
| [`9f2b072b`](https://github.com/gelenmedya/rustyfiles/commit/9f2b072b) | Keep the last video frame out of the next file preview | GuilhermeGouveia-gg |
| [`21e43d32`](https://github.com/gelenmedya/rustyfiles/commit/21e43d32) | The preview reads UYAP documents (.udf) | gelenmedya |
| [`9b5e1804`](https://github.com/gelenmedya/rustyfiles/commit/9b5e1804) | The dock shows Windows 11's energy saver as battery saver | LucasDelcloo |
| [`3d503ad3`](https://github.com/gelenmedya/rustyfiles/commit/3d503ad3) | The preview still holds the last picture between two videos | gelenmedya |
| [`5082862d`](https://github.com/gelenmedya/rustyfiles/commit/5082862d) | Desktop icons keep their places when their size changes | gelenmedya |
| [`16d62f93`](https://github.com/gelenmedya/rustyfiles/commit/16d62f93) | Preview pane colours code like the Space preview | Oakawol |
| [`9b9bb8d9`](https://github.com/gelenmedya/rustyfiles/commit/9b9bb8d9) | Alt+Tab over a full-screen program stays with Windows for the whole hold | gelenmedya |
| [`10ebb814`](https://github.com/gelenmedya/rustyfiles/commit/10ebb814) | Word, OpenDocument and EPUB files convert to PDF | gelenmedya |
| [`e56e77c3`](https://github.com/gelenmedya/rustyfiles/commit/e56e77c3) | A view picked by hand holds its folder under Adaptive | Oakawol |
| [`4a5f54e9`](https://github.com/gelenmedya/rustyfiles/commit/4a5f54e9) | Add-ons: rustyeq, a tone control for all of Windows with its own audio engine | gelenmedya |
| [`a5934467`](https://github.com/gelenmedya/rustyfiles/commit/a5934467) | inalterm 0.1.7 in the add-on list | gelenmedya |
| [`a7b1d034`](https://github.com/gelenmedya/rustyfiles/commit/a7b1d034) | HyperTask 0.3.0 in the add-on list | gelenmedya |
| [`69979fdc`](https://github.com/gelenmedya/rustyfiles/commit/69979fdc) | A drive that goes away under an open tab no longer ends rustyfiles | gelenmedya |
| [`685047a2`](https://github.com/gelenmedya/rustyfiles/commit/685047a2) | Sorting a big folder by name is 1.7 to 2 times faster | IGModify |
| [`635e8675`](https://github.com/gelenmedya/rustyfiles/commit/635e8675) | Linux packages: a Debian package and an AppImage | Moses Olabhele Esangbedo |
| [`a296cf0c`](https://github.com/gelenmedya/rustyfiles/commit/a296cf0c) | Linux packages: a Fedora RPM | Moses Olabhele Esangbedo |
| [`32f7e552`](https://github.com/gelenmedya/rustyfiles/commit/32f7e552) | The RPM script takes a distribution tag | Moses Olabhele Esangbedo |
| [`f1097f3e`](https://github.com/gelenmedya/rustyfiles/commit/f1097f3e) | The AppImage build runs without FUSE | Moses Olabhele Esangbedo |
| [`67092711`](https://github.com/gelenmedya/rustyfiles/commit/67092711) | Linux packages depend on Vulkan, Wayland, EGL and a font | denfry |
| [`49fd70f7`](https://github.com/gelenmedya/rustyfiles/commit/49fd70f7) | The Linux package scripts build with the lock file, as CI does | denfry |
| [`f0192f25`](https://github.com/gelenmedya/rustyfiles/commit/f0192f25) | Copy, Cut and Paste of files work inside rustyfiles on Linux | denfry |
| [`468dc3dd`](https://github.com/gelenmedya/rustyfiles/commit/468dc3dd) | A release adds Linux packages beside the Windows and Mac files | denfry |
| [`780f693c`](https://github.com/gelenmedya/rustyfiles/commit/780f693c) | A drive root that answers "no more files" at once opens instead of an error | gelenmedya |
| [`377d5ab7`](https://github.com/gelenmedya/rustyfiles/commit/377d5ab7) | Open with lists recommended handlers by program path | Oakawol |
| [`e4852e03`](https://github.com/gelenmedya/rustyfiles/commit/e4852e03) | A mouse wheel moves the Mac List view sideways | gelenmedya |
| [`23817527`](https://github.com/gelenmedya/rustyfiles/commit/23817527) | The Linux stand-in for Open with has the handler's identity too | gelenmedya |
| [`5816316e`](https://github.com/gelenmedya/rustyfiles/commit/5816316e) | Messages of the shared crates are translated on Linux too | denfry |
| [`857fe849`](https://github.com/gelenmedya/rustyfiles/commit/857fe849) | Files open with the desktop's program on Linux, and programs start | denfry |
| [`6492aa3d`](https://github.com/gelenmedya/rustyfiles/commit/6492aa3d) | Ask Windows Search for content: by its canonical name | Markus Tuominen |
| [`5a7f9183`](https://github.com/gelenmedya/rustyfiles/commit/5a7f9183) | Open with on Linux lists the programs the desktop offers for the file type | denfry |
| [`76b6a7b3`](https://github.com/gelenmedya/rustyfiles/commit/76b6a7b3) | Keep a hyphen inside a word from starting the content keyword | Markus Tuominen |
| [`b8adaecc`](https://github.com/gelenmedya/rustyfiles/commit/b8adaecc) | Say what the content keyword fix was measured on, not issue 2888 | Markus Tuominen |
| [`310e3f9a`](https://github.com/gelenmedya/rustyfiles/commit/310e3f9a) | On Linux the root drive is called File system, not Local Disk (C:) | denfry |
| [`e259322a`](https://github.com/gelenmedya/rustyfiles/commit/e259322a) | Quick setup on Linux leaves out the switches that only work on Windows | denfry |
| [`45a172b4`](https://github.com/gelenmedya/rustyfiles/commit/45a172b4) | Home on Linux lists the desktop's recent items | denfry |
| [`14c38384`](https://github.com/gelenmedya/rustyfiles/commit/14c38384) | Home on Linux no longer tells the user to turn on recent items in Windows Settings | denfry |
| [`dbb2311a`](https://github.com/gelenmedya/rustyfiles/commit/dbb2311a) | Expose window identity and incomplete selections in opt-in state snapshots | sokouu87 |
| [`944824e9`](https://github.com/gelenmedya/rustyfiles/commit/944824e9) | Delete the tree folder on the Delete key | Oakawol |
| [`e287be9e`](https://github.com/gelenmedya/rustyfiles/commit/e287be9e) | Pictures can be converted to PDF on Linux | denfry |
| [`7c2cfc5f`](https://github.com/gelenmedya/rustyfiles/commit/7c2cfc5f) | Files and folders can be renamed on Linux, and a rename undone | denfry |
| [`37870585`](https://github.com/gelenmedya/rustyfiles/commit/37870585) | Send to copies onto a removable or network drive on Linux | denfry |
| [`b3b90bc9`](https://github.com/gelenmedya/rustyfiles/commit/b3b90bc9) | Disk usage shows where the space goes on Linux | denfry |
| [`93b5dec3`](https://github.com/gelenmedya/rustyfiles/commit/93b5dec3) | A damaged SQLite file no longer closes the preview or fills the memory | denfry |
| [`7a213882`](https://github.com/gelenmedya/rustyfiles/commit/7a213882) | Notifications show their words, not ms-resource references | gelenmedya |
| [`ee735116`](https://github.com/gelenmedya/rustyfiles/commit/ee735116) | The Mac menu of an alias or a link has Show Original | gelenmedya |
| [`228e3135`](https://github.com/gelenmedya/rustyfiles/commit/228e3135) | A damaged bookmarks file is kept aside, not overwritten | Navneet Kumar Yadav |
| [`0c8e4100`](https://github.com/gelenmedya/rustyfiles/commit/0c8e4100) | Pictures and recordings show their details in the preview on Linux | denfry |
| [`cc997e3f`](https://github.com/gelenmedya/rustyfiles/commit/cc997e3f) | Delete asks before deleting for good what the Recycle Bin won't take | gelenmedya |
| [`5c9a0e92`](https://github.com/gelenmedya/rustyfiles/commit/5c9a0e92) | Update archive_view.rs | Two Step Verification |
| [`49837963`](https://github.com/gelenmedya/rustyfiles/commit/49837963) | The rename box holds the isolate the row shows | Oakawol |
| [`25b72534`](https://github.com/gelenmedya/rustyfiles/commit/25b72534) | Update i18n_en.rs | Two Step Verification |
| [`02af07c2`](https://github.com/gelenmedya/rustyfiles/commit/02af07c2) | The leading rename box keeps the row orientation | Oakawol |
| [`f2dc6974`](https://github.com/gelenmedya/rustyfiles/commit/f2dc6974) | Typing a right to left name keeps the row orientation | Oakawol |
| [`09640c23`](https://github.com/gelenmedya/rustyfiles/commit/09640c23) | The leading box rewraps a typed right to left name | Oakawol |
| [`5d657f0d`](https://github.com/gelenmedya/rustyfiles/commit/5d657f0d) | The Dock calendar leaves out the right day of a series kept in UTC | alex00010 |
| [`7bd5dc05`](https://github.com/gelenmedya/rustyfiles/commit/7bd5dc05) | Drives open in rustyfiles when another file manager left its entry | gelenmedya |
| [`da9e8bec`](https://github.com/gelenmedya/rustyfiles/commit/da9e8bec) | README says how to give folders back when a virus scanner removed rustyfiles | gelenmedya |
| [`fa2b2cfa`](https://github.com/gelenmedya/rustyfiles/commit/fa2b2cfa) | Deleting from the trash for good reports a failure | Navneet Kumar Yadav |
| [`4d4435a6`](https://github.com/gelenmedya/rustyfiles/commit/4d4435a6) | The trash delete test cannot run as root | Navneet Kumar Yadav |
| [`13397a89`](https://github.com/gelenmedya/rustyfiles/commit/13397a89) | README no longer names winget until the package is published there | gelenmedya |
| [`77f28840`](https://github.com/gelenmedya/rustyfiles/commit/77f28840) | A window restored from the Dock shows at once on Windows 10 | gelenmedya |
| [`967cbc10`](https://github.com/gelenmedya/rustyfiles/commit/967cbc10) | Start-up entries switched off as 1 or 7 read as switched off | gelenmedya |
| [`f8f2d31c`](https://github.com/gelenmedya/rustyfiles/commit/f8f2d31c) | Emptying the trash reports a failure and keeps the item listed | Navneet Kumar Yadav |
| [`c685f4d0`](https://github.com/gelenmedya/rustyfiles/commit/c685f4d0) | The Ethernet tile reads the link under a tunnel | Oakawol |
| [`0cfee41b`](https://github.com/gelenmedya/rustyfiles/commit/0cfee41b) | A FLAC whose last block is under 16 frames encodes cleanly | byahmadammar |
| [`5c73c0f8`](https://github.com/gelenmedya/rustyfiles/commit/5c73c0f8) | Folder size test reads the blocks files report | Oakawol |
| [`a8984748`](https://github.com/gelenmedya/rustyfiles/commit/a8984748) | Linux builds again after the picker paste and first-start changes | gelenmedya |
| [`438eafbd`](https://github.com/gelenmedya/rustyfiles/commit/438eafbd) | README points to the SourceForge mirror when the download is removed | gelenmedya |
| [`1dc03a12`](https://github.com/gelenmedya/rustyfiles/commit/1dc03a12) | The AppImage tool and runtime are named releases checked by SHA-256 | gelenmedya |
| [`90b2b527`](https://github.com/gelenmedya/rustyfiles/commit/90b2b527) | The Mac app's lock follows the updater's zip 9 | gelenmedya |
| [`d2112de5`](https://github.com/gelenmedya/rustyfiles/commit/d2112de5) | Identify Store apps whose executable has one manifest entry | GuilhermeGouveia-gg |
| [`d6295d83`](https://github.com/gelenmedya/rustyfiles/commit/d6295d83) | Search folds Arabic names the way the folder filter does | Navneet Kumar Yadav |
| [`5d252073`](https://github.com/gelenmedya/rustyfiles/commit/5d252073) | Trashing a special file across devices fails instead of hanging | Navneet Kumar Yadav |
| [`3b16d337`](https://github.com/gelenmedya/rustyfiles/commit/3b16d337) | Renaming keeps isolate marks that are part of the name | Navneet Kumar Yadav |
| [`5b77144c`](https://github.com/gelenmedya/rustyfiles/commit/5b77144c) | A trashed name that is not UTF-8 restores as it was | Navneet Kumar Yadav |
| [`aa2439a0`](https://github.com/gelenmedya/rustyfiles/commit/aa2439a0) | Deleting a trash item on Linux deletes only that item | Navneet Kumar Yadav |
| [`4a854187`](https://github.com/gelenmedya/rustyfiles/commit/4a854187) | Renaming a folder keeps the tags of what is inside it | Navneet Kumar Yadav |
| [`180991a8`](https://github.com/gelenmedya/rustyfiles/commit/180991a8) | A file just under an hour old reads 1 h ago, not 60 min ago | Navneet Kumar Yadav |
| [`1007c880`](https://github.com/gelenmedya/rustyfiles/commit/1007c880) | Half of a rename box's own marks never reaches the name | gelenmedya |
| [`dd80d0bb`](https://github.com/gelenmedya/rustyfiles/commit/dd80d0bb) | The searches' shared folding costs a plain name one pass | gelenmedya |
| [`151faeb3`](https://github.com/gelenmedya/rustyfiles/commit/151faeb3) | The updater has a test that takes an update from a local feed | gelenmedya |
| [`501c5338`](https://github.com/gelenmedya/rustyfiles/commit/501c5338) | Renaming to CONIN$ or COM¹ says it is a reserved name | Navneet Kumar Yadav |
| [`bd578d57`](https://github.com/gelenmedya/rustyfiles/commit/bd578d57) | A search-ms link keeps the folder name it was given | Navneet Kumar Yadav |
| [`31f452cc`](https://github.com/gelenmedya/rustyfiles/commit/31f452cc) | Sizes keep the decimals of the value they round to | Navneet Kumar Yadav |
| [`d35ee50d`](https://github.com/gelenmedya/rustyfiles/commit/d35ee50d) | A broken calendar feed no longer panics the calendar | Navneet Kumar Yadav |
| [`9baa403f`](https://github.com/gelenmedya/rustyfiles/commit/9baa403f) | The Dock seed keeps every taskbar pin | Oakawol |
| [`a1bbd715`](https://github.com/gelenmedya/rustyfiles/commit/a1bbd715) | The add-on list shows HyperTask's new logo | gelenmedya |
| [`a2451985`](https://github.com/gelenmedya/rustyfiles/commit/a2451985) | The new texts of 1.3.1 in all 47 languages | gelenmedya |
| [`76656544`](https://github.com/gelenmedya/rustyfiles/commit/76656544) | The add-on list has HyperSnip, experimental | gelenmedya |
| [`4e45d786`](https://github.com/gelenmedya/rustyfiles/commit/4e45d786) | An unknown date in a rename pattern stays empty | Navneet Kumar Yadav |
| [`77c966b6`](https://github.com/gelenmedya/rustyfiles/commit/77c966b6) | Converting a file with a very long name still works | Navneet Kumar Yadav |
| [`110fb2b5`](https://github.com/gelenmedya/rustyfiles/commit/110fb2b5) | A USB drive shared by the router no longer takes the router down | C.T. Bell |
| [`e86005bf`](https://github.com/gelenmedya/rustyfiles/commit/e86005bf) | HyperSnip 0.1.1 in the add-on list | gelenmedya |
| [`e3b55650`](https://github.com/gelenmedya/rustyfiles/commit/e3b55650) | Layout popup adjustment | Andrew |
| [`94fa0aa2`](https://github.com/gelenmedya/rustyfiles/commit/94fa0aa2) | Open with offers the C++ programs for a .C file on Linux | Navneet Kumar Yadav |
| [`76e90a07`](https://github.com/gelenmedya/rustyfiles/commit/76e90a07) | Ctrl+Enter on an app in HyperSearch shows its folder | gelenmedya |
| [`6d63b6fb`](https://github.com/gelenmedya/rustyfiles/commit/6d63b6fb) | Start lists one app once under its translated name | Oakawol |
| [`2a814c81`](https://github.com/gelenmedya/rustyfiles/commit/2a814c81) | The Duplicates tab finds identical files on Linux | denfry |
| [`c052c39c`](https://github.com/gelenmedya/rustyfiles/commit/c052c39c) | Set a landscape document on landscape PDF pages | Oakawol |
| [`fca7d5d0`](https://github.com/gelenmedya/rustyfiles/commit/fca7d5d0) | Set a landscape document on landscape PDF pages | Oakawol |
| [`5628505a`](https://github.com/gelenmedya/rustyfiles/commit/5628505a) | Set a landscape document on landscape PDF pages | Oakawol |
| [`1411656b`](https://github.com/gelenmedya/rustyfiles/commit/1411656b) | Set a landscape document on landscape PDF pages | Oakawol |
| [`63fe43af`](https://github.com/gelenmedya/rustyfiles/commit/63fe43af) | A Turkish ANSI CSV keeps its euro sign and curly quotes | alex00010 |
| [`a1f36f8b`](https://github.com/gelenmedya/rustyfiles/commit/a1f36f8b) | HyperSnip 0.1.2 in the add-on list | gelenmedya |
| [`dfa2b8f0`](https://github.com/gelenmedya/rustyfiles/commit/dfa2b8f0) | HyperSnip 0.1.3 in the add-on list | gelenmedya |
| [`fd9e88c1`](https://github.com/gelenmedya/rustyfiles/commit/fd9e88c1) | rustyfiles sends nothing to a pipe another account serves | gelenmedya |
| [`85fff559`](https://github.com/gelenmedya/rustyfiles/commit/85fff559) | Browsing a Git repository on the Mac runs none of its own programs | gelenmedya |
| [`3f479d48`](https://github.com/gelenmedya/rustyfiles/commit/3f479d48) | Cancel stops a 7z while its last chunks are still compressed | gelenmedya |
| [`db17ce2f`](https://github.com/gelenmedya/rustyfiles/commit/db17ce2f) | The add-on and theme lists need the owner's review | gelenmedya |
| [`7a4d0cdd`](https://github.com/gelenmedya/rustyfiles/commit/7a4d0cdd) | Mac Settings are in categories with sub-pages, as on Windows | gelenmedya |
| [`08180b25`](https://github.com/gelenmedya/rustyfiles/commit/08180b25) | A slow start of a shell thread is written to the log | gelenmedya |
| [`10dda138`](https://github.com/gelenmedya/rustyfiles/commit/10dda138) | The Linux build knows Smart App Control is never on | gelenmedya |
| [`630f72ef`](https://github.com/gelenmedya/rustyfiles/commit/630f72ef) | The 7z cancel test times only the early cancel | gelenmedya |
| [`756a19b7`](https://github.com/gelenmedya/rustyfiles/commit/756a19b7) | Linux packages are built for arm64 too (3943) | denfry |
| [`383a4824`](https://github.com/gelenmedya/rustyfiles/commit/383a4824) | An empty green video picture is left to Windows | Oakawol |
| [`2d969d77`](https://github.com/gelenmedya/rustyfiles/commit/2d969d77) | Say the shell also draws an empty green picture | Oakawol |
| [`85eeb01b`](https://github.com/gelenmedya/rustyfiles/commit/85eeb01b) | An unreadable tags file is not overwritten on the next save | byahmadammar |
| [`3ce81253`](https://github.com/gelenmedya/rustyfiles/commit/3ce81253) | Git status stays out of a Sandboxie sandbox folder | Oakawol |
| [`c15ff350`](https://github.com/gelenmedya/rustyfiles/commit/c15ff350) | Install font works on Linux | denfry |
| [`07a00d71`](https://github.com/gelenmedya/rustyfiles/commit/07a00d71) | Add a foreground full screen test for the HyperSearch hotkey | Oakawol |
| [`a2f60000`](https://github.com/gelenmedya/rustyfiles/commit/a2f60000) | Keep HyperSearch closed over a full screen program | Oakawol |
| [`0838a8a1`](https://github.com/gelenmedya/rustyfiles/commit/0838a8a1) | Settings finds Git on Linux, and a chosen Git is used | denfry |
| [`2c55b137`](https://github.com/gelenmedya/rustyfiles/commit/2c55b137) | CI checks the dependency tree's licenses, sources and advisories | gelenmedya |
| [`c6dc56da`](https://github.com/gelenmedya/rustyfiles/commit/c6dc56da) | A hovered Settings or sidebar row has the selection's rounded corners | gelenmedya |
| [`561ca1b8`](https://github.com/gelenmedya/rustyfiles/commit/561ca1b8) | fix(dialog): a cancelled folder pick stays a cancel | Oakawol |
| [`029af65b`](https://github.com/gelenmedya/rustyfiles/commit/029af65b) | The PDF writer reads the page height before borrowing the page, and Linux knows no full-screen check | gelenmedya |
| [`f1976eda`](https://github.com/gelenmedya/rustyfiles/commit/f1976eda) | HyperSnip 0.1.4 in the add-on list | gelenmedya |
| [`d2c850b2`](https://github.com/gelenmedya/rustyfiles/commit/d2c850b2) | The add-on list writes hypersnip in small letters | gelenmedya |
| [`238620b5`](https://github.com/gelenmedya/rustyfiles/commit/238620b5) | Linux has the server calls the transfer questions added | gelenmedya |
| [`8d90ff69`](https://github.com/gelenmedya/rustyfiles/commit/8d90ff69) | Linux knows the update's preparing step and the server cut | gelenmedya |
| [`c3cf9641`](https://github.com/gelenmedya/rustyfiles/commit/c3cf9641) | hypersnip 0.1.5 in the add-on list | gelenmedya |
| [`7662b0ce`](https://github.com/gelenmedya/rustyfiles/commit/7662b0ce) | Snips are saved in Windows' Screenshots folder, wherever it was moved | gelenmedya |
| [`e069a088`](https://github.com/gelenmedya/rustyfiles/commit/e069a088) | Mark items inside a sync root as synced | Oakawol |
| [`3dcaaa60`](https://github.com/gelenmedya/rustyfiles/commit/3dcaaa60) | Say where the synced mark can come from | Oakawol |
| [`ca0cf2c3`](https://github.com/gelenmedya/rustyfiles/commit/ca0cf2c3) | Names with accented Latin letters sort by their letter, not after z | gelenmedya |
| [`2f3b8498`](https://github.com/gelenmedya/rustyfiles/commit/2f3b8498) | On Windows 10, a ClearType menu keeps clear corners instead of white ones | gelenmedya |
| [`42c8195c`](https://github.com/gelenmedya/rustyfiles/commit/42c8195c) | A snip that cannot be saved says which folder it tried | gelenmedya |
| [`0697a6d0`](https://github.com/gelenmedya/rustyfiles/commit/0697a6d0) | Menus drop the separators left behind by rows that are turned off | gelenmedya |
| [`832fa352`](https://github.com/gelenmedya/rustyfiles/commit/832fa352) | hypersnip 0.1.6 in the add-on list | gelenmedya |
| [`030ea224`](https://github.com/gelenmedya/rustyfiles/commit/030ea224) | Choosing an app icon changes the open windows' icon at once again | gelenmedya |
| [`b873d82a`](https://github.com/gelenmedya/rustyfiles/commit/b873d82a) | hypersnip 0.1.7 in the add-on list | gelenmedya |
| [`6cd45d38`](https://github.com/gelenmedya/rustyfiles/commit/6cd45d38) | In shell mode, a start-up program that needs admin rights starts where Windows raises it silently | gelenmedya |
| [`5af2977b`](https://github.com/gelenmedya/rustyfiles/commit/5af2977b) | hypersnip 0.1.8 in the add-on list | gelenmedya |

## ✅ Taken, conflict resolved or fitted by hand (194)

| Commit | Change | Author |
|---|---|---|
| [`3e65efcb`](https://github.com/gelenmedya/rustyfiles/commit/3e65efcb) | HyperSearch shows a small rustyfiles icon in the search box | ummad |
| [`a948c6ce`](https://github.com/gelenmedya/rustyfiles/commit/a948c6ce) | Dependencies are updated, and downloads use ureq 3.6 | gelenmedya |
| [`4215094c`](https://github.com/gelenmedya/rustyfiles/commit/4215094c) | A setting opens the rename box for a new item | Konstantin Pertsev |
| [`0d055411`](https://github.com/gelenmedya/rustyfiles/commit/0d055411) | The View menu leaves out items pinned to the toolbar | Konstantin Pertsev |
| [`b18e2c64`](https://github.com/gelenmedya/rustyfiles/commit/b18e2c64) | Drawing with the CPU stays a choice in Settings, off by default | gelenmedya |
| [`32f25a5a`](https://github.com/gelenmedya/rustyfiles/commit/32f25a5a) | The main window opens from a task | gelenmedya |
| [`18c71515`](https://github.com/gelenmedya/rustyfiles/commit/18c71515) | SFTP: files can be opened, copied both ways, renamed and deleted (1379) | denfry |
| [`effee325`](https://github.com/gelenmedya/rustyfiles/commit/effee325) | SFTP: a cut or New no longer loses files on the server | denfry |
| [`ff2eda8f`](https://github.com/gelenmedya/rustyfiles/commit/ff2eda8f) | SFTP: the items a cut left on the server can be read in full | denfry |
| [`47c2fbe0`](https://github.com/gelenmedya/rustyfiles/commit/47c2fbe0) | Files cut on this PC and pasted on a server are moved, not copied | denfry |
| [`d15be38d`](https://github.com/gelenmedya/rustyfiles/commit/d15be38d) | Files opened from two folders of a server no longer share one temp copy | denfry |
| [`1abe69ad`](https://github.com/gelenmedya/rustyfiles/commit/1abe69ad) | An upload onto a server asks before it replaces a file there | denfry |
| [`3d4de42e`](https://github.com/gelenmedya/rustyfiles/commit/3d4de42e) | An SFTP cut pasted on its server moves at once, not after it came down | denfry |
| [`89f6de5c`](https://github.com/gelenmedya/rustyfiles/commit/89f6de5c) | Open archives in the other pane as a setting | Konstantin Pertsev |
| [`f3bf5db5`](https://github.com/gelenmedya/rustyfiles/commit/f3bf5db5) | rustyfiles builds on rf-gpui, the fork of the official GPUI | gelenmedya |
| [`b0f42c30`](https://github.com/gelenmedya/rustyfiles/commit/b0f42c30) | Default rename_new_item to on to match Explorer | Konstantin Pertsev |
| [`da28140f`](https://github.com/gelenmedya/rustyfiles/commit/da28140f) | The drawing choice and the fast start are back on the new GPUI | gelenmedya |
| [`55a347af`](https://github.com/gelenmedya/rustyfiles/commit/55a347af) | rustyfiles takes rf-gpui from its GitHub repository | gelenmedya |
| [`3f5e75aa`](https://github.com/gelenmedya/rustyfiles/commit/3f5e75aa) | A second start that hands its folder over needs a third less CPU | gelenmedya |
| [`6530b170`](https://github.com/gelenmedya/rustyfiles/commit/6530b170) | A folder opened in the running rustyfiles is handed over before anything else | gelenmedya |
| [`c0f8353c`](https://github.com/gelenmedya/rustyfiles/commit/c0f8353c) | The recent items are read 3 seconds after the start, or when Home opens | gelenmedya |
| [`78ae3af0`](https://github.com/gelenmedya/rustyfiles/commit/78ae3af0) | The libraries are read only when the sidebar shows them | gelenmedya |
| [`5ca7c525`](https://github.com/gelenmedya/rustyfiles/commit/5ca7c525) | Three start-up threads have names in the thread list | gelenmedya |
| [`02277af7`](https://github.com/gelenmedya/rustyfiles/commit/02277af7) | Keep every default sort column in Settings | Oakawol |
| [`48458c36`](https://github.com/gelenmedya/rustyfiles/commit/48458c36) | Make the whole sort the default and use it in new folders | Oakawol |
| [`8891ed85`](https://github.com/gelenmedya/rustyfiles/commit/8891ed85) | Reset the default sort columns with the rest of the layout | Oakawol |
| [`7d44833e`](https://github.com/gelenmedya/rustyfiles/commit/7d44833e) | The Settings line shows the load again, and the log shows the renderer's lines | gelenmedya |
| [`b7dfbc55`](https://github.com/gelenmedya/rustyfiles/commit/b7dfbc55) | The GPUI fork is taken at its window materials and load figures | gelenmedya |
| [`bf44676c`](https://github.com/gelenmedya/rustyfiles/commit/bf44676c) | Shift+F5 in the twin pane copies entries out of an opened archive | gelenmedya |
| [`bef262d5`](https://github.com/gelenmedya/rustyfiles/commit/bef262d5) | Pinned folders on Home show the sidebar's Windows icons when that switch is on | gelenmedya |
| [`d7886f64`](https://github.com/gelenmedya/rustyfiles/commit/d7886f64) | The Settings window shows its scroll bar while a page is longer | Muhammad Abdullah |
| [`86dc4655`](https://github.com/gelenmedya/rustyfiles/commit/86dc4655) | The GPUI fork is taken with the activation fix | gelenmedya |
| [`2d67e813`](https://github.com/gelenmedya/rustyfiles/commit/2d67e813) | New has Folders from a list, one name per line | Muhammad Abdullah |
| [`379850f6`](https://github.com/gelenmedya/rustyfiles/commit/379850f6) | The GPUI fork is taken with upstream's fixes and five of its own | gelenmedya |
| [`b288ab00`](https://github.com/gelenmedya/rustyfiles/commit/b288ab00) | The move to rf-gpui no longer carries the dependency update with it | gelenmedya |
| [`f8732501`](https://github.com/gelenmedya/rustyfiles/commit/f8732501) | Inside an open archive the bar has an Extract button | Loseless02 |
| [`4f22b813`](https://github.com/gelenmedya/rustyfiles/commit/4f22b813) | Narrower Windows Snap window sizes and responsive toolbar and tabs | shteudguy |
| [`7d916370`](https://github.com/gelenmedya/rustyfiles/commit/7d916370) | The Terminal setting takes custom Windows Terminal arguments | Paweł Mrocheń |
| [`d9e7d662`](https://github.com/gelenmedya/rustyfiles/commit/d9e7d662) | A library file opens as the library when it is double-clicked in a folder | gelenmedya |
| [`de660d5f`](https://github.com/gelenmedya/rustyfiles/commit/de660d5f) | Opening Properties puts the file's Last Access time back | gelenmedya |
| [`20c3560c`](https://github.com/gelenmedya/rustyfiles/commit/20c3560c) | A debug build shows its window instead of overflowing its stack | gelenmedya |
| [`e7a519d4`](https://github.com/gelenmedya/rustyfiles/commit/e7a519d4) | A right-to-left name uses every name line of a grid tile | gelenmedya |
| [`b9c42f67`](https://github.com/gelenmedya/rustyfiles/commit/b9c42f67) | The GPUI fork is taken with the window shown at creation | gelenmedya |
| [`5c508e08`](https://github.com/gelenmedya/rustyfiles/commit/5c508e08) | A settings file asks before it sets the background, Start icon or Ferry | gelenmedya |
| [`ac529d9f`](https://github.com/gelenmedya/rustyfiles/commit/ac529d9f) | A path on a tab keeps its end | oakawol |
| [`85520ff2`](https://github.com/gelenmedya/rustyfiles/commit/85520ff2) | This PC comes to the front over the restored tabs | oakawol |
| [`09fb64c8`](https://github.com/gelenmedya/rustyfiles/commit/09fb64c8) | The update card says preparing while the patch runs | oakawol |
| [`8cf5c754`](https://github.com/gelenmedya/rustyfiles/commit/8cf5c754) | rustyfiles 1.3.0-beta.2 | gelenmedya |
| [`20efcfdf`](https://github.com/gelenmedya/rustyfiles/commit/20efcfdf) | Selecting every part of a split archive extracts it once | gelenmedya |
| [`6ca052e1`](https://github.com/gelenmedya/rustyfiles/commit/6ca052e1) | Win+E opens Home when File Explorer is set to open to Home | vizet |
| [`e8185e62`](https://github.com/gelenmedya/rustyfiles/commit/e8185e62) | A floating-point exception switched on by other code no longer crashes | gelenmedya |
| [`82c662f5`](https://github.com/gelenmedya/rustyfiles/commit/82c662f5) | The in-use window comes even when Windows names no program in time | gelenmedya |
| [`1bc24e4d`](https://github.com/gelenmedya/rustyfiles/commit/1bc24e4d) | The hover card reads a file's details again after the file was replaced | gelenmedya |
| [`1364badf`](https://github.com/gelenmedya/rustyfiles/commit/1364badf) | Find settings by the name of their page | Oakawol |
| [`c5d13d24`](https://github.com/gelenmedya/rustyfiles/commit/c5d13d24) | Show Install in the first menu for an inf file | Oakawol |
| [`98629110`](https://github.com/gelenmedya/rustyfiles/commit/98629110) | feat(settings): add official Reddit link under Community | Paul C. |
| [`a70eab8e`](https://github.com/gelenmedya/rustyfiles/commit/a70eab8e) | Running Setup again leaves Open/Save off if it was turned off | gelenmedya |
| [`3c2a7f53`](https://github.com/gelenmedya/rustyfiles/commit/3c2a7f53) | Setup keeps Open/Save off only for those who turned it off | gelenmedya |
| [`e8df0b43`](https://github.com/gelenmedya/rustyfiles/commit/e8df0b43) | rustyfiles 1.3.0 | gelenmedya |
| [`6c7bed92`](https://github.com/gelenmedya/rustyfiles/commit/6c7bed92) | The Store edition undoes its Windows changes after an uninstall | gelenmedya |
| [`433f36f3`](https://github.com/gelenmedya/rustyfiles/commit/433f36f3) | Settings from the tray opens as a tab in an existing window | ummad |
| [`214d2a4c`](https://github.com/gelenmedya/rustyfiles/commit/214d2a4c) | rf-app: wire rf-linux, linux_stubs and Wayland app_id | fillial |
| [`47721623`](https://github.com/gelenmedya/rustyfiles/commit/47721623) | New setting: a .. row at the top of the file list | dedizyum-oss |
| [`5082dc4c`](https://github.com/gelenmedya/rustyfiles/commit/5082dc4c) | New setting: Total Commander keys (F5, F6, F7, Insert, Space, *) | dedizyum-oss |
| [`4dbe0ad3`](https://github.com/gelenmedya/rustyfiles/commit/4dbe0ad3) | New setting: pointing at a two-pane tab shows the other pane | dedizyum-oss |
| [`5071ece8`](https://github.com/gelenmedya/rustyfiles/commit/5071ece8) | New setting: Tab goes round the tab bar, sidebar and panes | dedizyum-oss |
| [`c2167cfa`](https://github.com/gelenmedya/rustyfiles/commit/c2167cfa) | New setting: This PC opens Home | dedizyum-oss |
| [`d9828810`](https://github.com/gelenmedya/rustyfiles/commit/d9828810) | A file path typed in the address bar opens the file | dedizyum-oss |
| [`b1704ea1`](https://github.com/gelenmedya/rustyfiles/commit/b1704ea1) | New setting: Back and Up buttons on each pane | dedizyum-oss |
| [`5ecfc9da`](https://github.com/gelenmedya/rustyfiles/commit/5ecfc9da) | Let the preview picture's height be dragged (issue 1133) | Mauricio Salazar |
| [`913077f8`](https://github.com/gelenmedya/rustyfiles/commit/913077f8) | The hover card keeps a Persian name with its extension | Oakawol |
| [`d531288a`](https://github.com/gelenmedya/rustyfiles/commit/d531288a) | A folder no longer synced is not shown as kept on this device | Muhammad Abdullah |
| [`6d59ed14`](https://github.com/gelenmedya/rustyfiles/commit/6d59ed14) | Home tiles can open on one click, folders stay double | n3vzery |
| [`bae90494`](https://github.com/gelenmedya/rustyfiles/commit/bae90494) | A long setting title wraps instead of running under its control | n3vzery |
| [`00613b04`](https://github.com/gelenmedya/rustyfiles/commit/00613b04) | The preview pane follows a rename at once (3526) | pham-noah |
| [`cf6b2031`](https://github.com/gelenmedya/rustyfiles/commit/cf6b2031) | Reset to defaults works on the HyperMouse page | gelenmedya |
| [`6deaa37c`](https://github.com/gelenmedya/rustyfiles/commit/6deaa37c) | Hear the mouse side buttons on the whole window | Oakawol |
| [`005bc424`](https://github.com/gelenmedya/rustyfiles/commit/005bc424) | Stop the side button press on the file list | Oakawol |
| [`8397c914`](https://github.com/gelenmedya/rustyfiles/commit/8397c914) | Show folder contents in Details and Columns rows | nannodes |
| [`dab915a6`](https://github.com/gelenmedya/rustyfiles/commit/dab915a6) | DirectLook: step the list that shows the picture | Konstantin Pertsev |
| [`e17eeec3`](https://github.com/gelenmedya/rustyfiles/commit/e17eeec3) | Add Settings > Tabs switch to reuse an existing folder tab (issue 1825) | Ruchir317 |
| [`a4aa2032`](https://github.com/gelenmedya/rustyfiles/commit/a4aa2032) | Skip windows on other virtual desktops when routing launches (issue 2033) | Ruchir317 |
| [`2c8fc0ac`](https://github.com/gelenmedya/rustyfiles/commit/2c8fc0ac) | Column view has a horizontal scrollbar | YrFnS |
| [`b63afa05`](https://github.com/gelenmedya/rustyfiles/commit/b63afa05) | The .. row takes the cursor when items are marked | dedizyum-oss |
| [`cae4d269`](https://github.com/gelenmedya/rustyfiles/commit/cae4d269) | A tag follows its file or folder when it is moved | gelenmedya |
| [`5c3af727`](https://github.com/gelenmedya/rustyfiles/commit/5c3af727) | This PC opens Home unless the switch is turned off | gelenmedya |
| [`d47d9a32`](https://github.com/gelenmedya/rustyfiles/commit/d47d9a32) | The switch for reusing a folder's tab has its Turkish text | gelenmedya |
| [`6579a2bb`](https://github.com/gelenmedya/rustyfiles/commit/6579a2bb) | Open destination of a copy to a phone opens the phone's folder | dedizyum-oss |
| [`2a956a15`](https://github.com/gelenmedya/rustyfiles/commit/2a956a15) | F5 and F6 copy and move to and from a phone's folder | dedizyum-oss |
| [`03d50ef8`](https://github.com/gelenmedya/rustyfiles/commit/03d50ef8) | New setting: Total Commander keys ask first (F5, F6, F8) | dedizyum-oss |
| [`6a0dde4e`](https://github.com/gelenmedya/rustyfiles/commit/6a0dde4e) | New setting: starting rustyfiles again brings the open window forward | dedizyum-oss |
| [`ee153a08`](https://github.com/gelenmedya/rustyfiles/commit/ee153a08) | The copy question wants a whole path, and a phone is copied to at once | gelenmedya |
| [`4e0dbb8e`](https://github.com/gelenmedya/rustyfiles/commit/4e0dbb8e) | Compare panes can tell which subfolders differ inside | gelenmedya |
| [`ae807c25`](https://github.com/gelenmedya/rustyfiles/commit/ae807c25) | Delete and F8 act on the item under the cursor in a phone's folder | dedizyum-oss |
| [`8f4a4046`](https://github.com/gelenmedya/rustyfiles/commit/8f4a4046) | Compare panes can compare the subfolders too | gelenmedya |
| [`ffd261a1`](https://github.com/gelenmedya/rustyfiles/commit/ffd261a1) | Grouped rows clear with the old folder listing | Oakawol |
| [`e157064d`](https://github.com/gelenmedya/rustyfiles/commit/e157064d) | The open tabs come back after Restart and update | gelenmedya |
| [`32de30c1`](https://github.com/gelenmedya/rustyfiles/commit/32de30c1) | Inal Sans is built in and can be chosen as the interface font | gelenmedya |
| [`3e9aa3f3`](https://github.com/gelenmedya/rustyfiles/commit/3e9aa3f3) | The snip's windows load Inal Sans when it is the chosen font | gelenmedya |
| [`d71cc5eb`](https://github.com/gelenmedya/rustyfiles/commit/d71cc5eb) | The classic menu of a folder's empty space has Refresh | gelenmedya |
| [`c4db7d5d`](https://github.com/gelenmedya/rustyfiles/commit/c4db7d5d) | Inal Sans heads the font list and stands out in it | gelenmedya |
| [`c9cc4c8a`](https://github.com/gelenmedya/rustyfiles/commit/c9cc4c8a) | The start-up list code is its own crate, rf-startup | gelenmedya |
| [`700f687b`](https://github.com/gelenmedya/rustyfiles/commit/700f687b) | rustyfiles 1.3.1-beta.1 | gelenmedya |
| [`6253f75f`](https://github.com/gelenmedya/rustyfiles/commit/6253f75f) | The update check waits after a GitHub rate limit | Oakawol |
| [`7b0d92da`](https://github.com/gelenmedya/rustyfiles/commit/7b0d92da) | Starting again with Win+E or Home brings the open window forward too (reuse_window_on_launch) | dedizyum-oss |
| [`e8b02bd4`](https://github.com/gelenmedya/rustyfiles/commit/e8b02bd4) | rustyfiles builds on Linux again | denfry |
| [`79cf5b84`](https://github.com/gelenmedya/rustyfiles/commit/79cf5b84) | A window that is slow to close says in the log which step held it | gelenmedya |
| [`bcc80376`](https://github.com/gelenmedya/rustyfiles/commit/bcc80376) | Open with rows open by handler identity | Oakawol |
| [`c819f0a4`](https://github.com/gelenmedya/rustyfiles/commit/c819f0a4) | Empty optical and removable drives show No media in drive | Marcelo Frau |
| [`c9de9332`](https://github.com/gelenmedya/rustyfiles/commit/c9de9332) | Network places on Linux: SMB through GVfs, SFTP with rustyfiles' own client | denfry |
| [`f1f3954d`](https://github.com/gelenmedya/rustyfiles/commit/f1f3954d) | Choose another app on Linux lists every program that opens files | denfry |
| [`707cff2e`](https://github.com/gelenmedya/rustyfiles/commit/707cff2e) | Size all fits the Location column to its paths | Oakawol |
| [`0bf57cdc`](https://github.com/gelenmedya/rustyfiles/commit/0bf57cdc) | The active tab shows its title on Linux | denfry |
| [`5c255eca`](https://github.com/gelenmedya/rustyfiles/commit/5c255eca) | Updates use the Windows system proxy | Bowie He |
| [`f00c39ff`](https://github.com/gelenmedya/rustyfiles/commit/f00c39ff) | Extract to folder names the folder with the system's separator | denfry |
| [`b8d4263d`](https://github.com/gelenmedya/rustyfiles/commit/b8d4263d) | Search in a folder and its subfolders finds files on Linux | denfry |
| [`0e4f1e42`](https://github.com/gelenmedya/rustyfiles/commit/0e4f1e42) | The hover card keeps a right-to-left name's lines in order | n3vzery |
| [`92278c67`](https://github.com/gelenmedya/rustyfiles/commit/92278c67) | Win+E after the window was closed no longer adds one more tab of the same place | dedizyum-oss |
| [`343de80a`](https://github.com/gelenmedya/rustyfiles/commit/343de80a) | Documents show in the preview on Linux | denfry |
| [`8ebcf646`](https://github.com/gelenmedya/rustyfiles/commit/8ebcf646) | Icon packs can have animated PNG icons | InomjonIsmaylov |
| [`47ca96f6`](https://github.com/gelenmedya/rustyfiles/commit/47ca96f6) | The columns scrollbar comes up on hover | YrFnS |
| [`b3425b33`](https://github.com/gelenmedya/rustyfiles/commit/b3425b33) | Starting again for This PC brings the open window forward when This PC opens Home | dedizyum-oss |
| [`4e1c3949`](https://github.com/gelenmedya/rustyfiles/commit/4e1c3949) | Update status_center.rs | Two Step Verification |
| [`98a88a53`](https://github.com/gelenmedya/rustyfiles/commit/98a88a53) | Update settings.rs | Two Step Verification |
| [`44d3885d`](https://github.com/gelenmedya/rustyfiles/commit/44d3885d) | Update settings_reset.rs | Two Step Verification |
| [`bf45eebe`](https://github.com/gelenmedya/rustyfiles/commit/bf45eebe) | Update settings_view.rs | Two Step Verification |
| [`9d3261a8`](https://github.com/gelenmedya/rustyfiles/commit/9d3261a8) | Inline rename keeps the extension on the row side | Oakawol |
| [`3384ff8e`](https://github.com/gelenmedya/rustyfiles/commit/3384ff8e) | The rename box rewraps a typed right to left name | Oakawol |
| [`cfa6a9dd`](https://github.com/gelenmedya/rustyfiles/commit/cfa6a9dd) | Photos keeps grouping off when the user turned it off | Oakawol |
| [`8c4e616c`](https://github.com/gelenmedya/rustyfiles/commit/8c4e616c) | A closing window leaves the screen at once | gelenmedya |
| [`c3d7cbc6`](https://github.com/gelenmedya/rustyfiles/commit/c3d7cbc6) | Properties window is see-through with Acrylic on Linux | keks-maker |
| [`4088f091`](https://github.com/gelenmedya/rustyfiles/commit/4088f091) | The shortcut's Run as administrator box follows the program's setting | pham-noah |
| [`33f81890`](https://github.com/gelenmedya/rustyfiles/commit/33f81890) | The admin box test imports the functions it calls | pham-noah |
| [`faebdff3`](https://github.com/gelenmedya/rustyfiles/commit/faebdff3) | Home: the arrow keys scroll the page to the selected tile | dedizyum-oss |
| [`f05ab5e8`](https://github.com/gelenmedya/rustyfiles/commit/f05ab5e8) | Text pasted in the file selection window goes into the name box | gelenmedya |
| [`496e3653`](https://github.com/gelenmedya/rustyfiles/commit/496e3653) | Home, End, Page Up and Page Down work on the Home page | dedizyum-oss |
| [`6936814a`](https://github.com/gelenmedya/rustyfiles/commit/6936814a) | The two shortcut rows of the HyperSearch page say what each is for | gelenmedya |
| [`a5034e6a`](https://github.com/gelenmedya/rustyfiles/commit/a5034e6a) | Win+E opens the folder chosen for new tabs | OracleP5R |
| [`92039b82`](https://github.com/gelenmedya/rustyfiles/commit/92039b82) | Typing letters on the Home page selects the tile that starts with them | dedizyum-oss |
| [`77888728`](https://github.com/gelenmedya/rustyfiles/commit/77888728) | A new install asks before it becomes the file manager | gelenmedya |
| [`6446f723`](https://github.com/gelenmedya/rustyfiles/commit/6446f723) | The Home page has a scrollbar when it is taller than the window | dedizyum-oss |
| [`c5dd7589`](https://github.com/gelenmedya/rustyfiles/commit/c5dd7589) | rustyfiles 1.3.1-beta.2 | gelenmedya |
| [`cdcaa485`](https://github.com/gelenmedya/rustyfiles/commit/cdcaa485) | A tab lets its Downloads page go when it leaves | n3vzery |
| [`956c9bbb`](https://github.com/gelenmedya/rustyfiles/commit/956c9bbb) | The star and coffee strips count a window opened from the tray as a start | gelenmedya |
| [`d3fe6cc4`](https://github.com/gelenmedya/rustyfiles/commit/d3fe6cc4) | An install whose count of starts stood still gets the coffee strip once | gelenmedya |
| [`7304aca2`](https://github.com/gelenmedya/rustyfiles/commit/7304aca2) | GPU memory can be logged across closing to the tray | n3vzery |
| [`81deaa40`](https://github.com/gelenmedya/rustyfiles/commit/81deaa40) | rustyfiles 1.3.1-beta.3 | gelenmedya |
| [`9924acfe`](https://github.com/gelenmedya/rustyfiles/commit/9924acfe) | Close tabs to the right and to the left can be given a shortcut | gelenmedya |
| [`a8e7f7c8`](https://github.com/gelenmedya/rustyfiles/commit/a8e7f7c8) | The updater's zip reader is zip 9, the one the rest of the app uses | gelenmedya |
| [`5fd34d4d`](https://github.com/gelenmedya/rustyfiles/commit/5fd34d4d) | Keep ChatGPT on its pinned Dock icon when it opens and closes | GuilhermeGouveia-gg |
| [`d4b6f51a`](https://github.com/gelenmedya/rustyfiles/commit/d4b6f51a) | Saving settings through a link keeps the link | Navneet Kumar Yadav |
| [`aefd7437`](https://github.com/gelenmedya/rustyfiles/commit/aefd7437) | Keeping the taskbar auto-hide note until the setting is back | Navneet Kumar Yadav |
| [`8219158f`](https://github.com/gelenmedya/rustyfiles/commit/8219158f) | Home tiles of known folders get Windows properties with the Location tab | dedizyum-oss |
| [`06ef84cc`](https://github.com/gelenmedya/rustyfiles/commit/06ef84cc) | A setting found in Settings pulses softly three times when its result is clicked | dedizyum-oss |
| [`6a832bc5`](https://github.com/gelenmedya/rustyfiles/commit/6a832bc5) | rustyfiles 1.3.1-beta.4 | gelenmedya |
| [`1405c90b`](https://github.com/gelenmedya/rustyfiles/commit/1405c90b) | A date before 1970 counts as a date everywhere | Navneet Kumar Yadav |
| [`9b5a79d8`](https://github.com/gelenmedya/rustyfiles/commit/9b5a79d8) | Details view: right-clicking blank space in Name opens the item menu | Hypixice |
| [`cf1e6f4d`](https://github.com/gelenmedya/rustyfiles/commit/cf1e6f4d) | rustyfiles 1.3.1 | gelenmedya |
| [`964e0fa3`](https://github.com/gelenmedya/rustyfiles/commit/964e0fa3) | F5 keeps the selection and the scroll place in a folder | Oakawol |
| [`0cf4e48b`](https://github.com/gelenmedya/rustyfiles/commit/0cf4e48b) | The convert ring follows only its own switch | Oakawol |
| [`9a461dc4`](https://github.com/gelenmedya/rustyfiles/commit/9a461dc4) | The rename-a-new-item switch has its Turkish text | gelenmedya |
| [`13e70ead`](https://github.com/gelenmedya/rustyfiles/commit/13e70ead) | Status Center popup adjustment | Andrew |
| [`5e0caa11`](https://github.com/gelenmedya/rustyfiles/commit/5e0caa11) | A resized folder follows Settings for its columns | Oakawol |
| [`8a4b444c`](https://github.com/gelenmedya/rustyfiles/commit/8a4b444c) | Dropdown menus close when the page scrolls or moves | ByteForge |
| [`37ddbf08`](https://github.com/gelenmedya/rustyfiles/commit/37ddbf08) | The ICO convert dialog offers only icon sizes | Oakawol |
| [`07f7860a`](https://github.com/gelenmedya/rustyfiles/commit/07f7860a) | Kept ICO rows from the old sizes are left behind | Oakawol |
| [`d74be9e4`](https://github.com/gelenmedya/rustyfiles/commit/d74be9e4) | The admin helper asks before it force-stops or re-enables a USB drive | gelenmedya |
| [`b42aeca7`](https://github.com/gelenmedya/rustyfiles/commit/b42aeca7) | Minimized windows keep their flight by default with the Dock | gelenmedya |
| [`3185fc21`](https://github.com/gelenmedya/rustyfiles/commit/3185fc21) | Always the classic menu also covers sidebar items and Home cards | gelenmedya |
| [`1d6be7d8`](https://github.com/gelenmedya/rustyfiles/commit/1d6be7d8) | The right-click menu opens once, with the shell's items in it | gelenmedya |
| [`45c77406`](https://github.com/gelenmedya/rustyfiles/commit/45c77406) | Open / Save dialogs warn when Smart App Control is on | gelenmedya |
| [`d2609b1f`](https://github.com/gelenmedya/rustyfiles/commit/d2609b1f) | Back and Forward in the toolbar step through Disk usage's folders | gelenmedya |
| [`9dbc3703`](https://github.com/gelenmedya/rustyfiles/commit/9dbc3703) | A disk started from its root can be ejected while rustyfiles runs | gelenmedya |
| [`f6de1bb7`](https://github.com/gelenmedya/rustyfiles/commit/f6de1bb7) | The window opens through Xwayland when Wayland cannot draw it | denfry |
| [`c7113f51`](https://github.com/gelenmedya/rustyfiles/commit/c7113f51) | Dates in the System format follow the locale on Linux | denfry |
| [`9ca9b37e`](https://github.com/gelenmedya/rustyfiles/commit/9ca9b37e) | A vertical tab shows its pill while it is dragged | Pratyush-Bhattacharya |
| [`c2ae09b7`](https://github.com/gelenmedya/rustyfiles/commit/c2ae09b7) | Properties shows a file's dates and size on disk on Linux | denfry |
| [`a7933a83`](https://github.com/gelenmedya/rustyfiles/commit/a7933a83) | Linux leaves out the Windows-only Share and admin terminal entries | denfry |
| [`1657df0c`](https://github.com/gelenmedya/rustyfiles/commit/1657df0c) | Linux Settings leave out the empty Dock and desktop pages | denfry |
| [`6089d493`](https://github.com/gelenmedya/rustyfiles/commit/6089d493) | rustyfiles can open at sign-in on Linux | denfry |
| [`3b3ceb11`](https://github.com/gelenmedya/rustyfiles/commit/3b3ceb11) | F4 opens the desktop's text editor on Linux | denfry |
| [`87e0562c`](https://github.com/gelenmedya/rustyfiles/commit/87e0562c) | Turning on the shell mode says Explorer stays until a sign-out, and offers one | gelenmedya |
| [`90a94126`](https://github.com/gelenmedya/rustyfiles/commit/90a94126) | Nightly fuzzing of the archive, JPEG, video-header, calendar and text readers | gelenmedya |
| [`f1904d36`](https://github.com/gelenmedya/rustyfiles/commit/f1904d36) | Property tests for name tidying, sort order and the duration clock | gelenmedya |
| [`99f26961`](https://github.com/gelenmedya/rustyfiles/commit/99f26961) | Kani checks the size and index arithmetic of rf-core in CI | gelenmedya |
| [`9ac9c971`](https://github.com/gelenmedya/rustyfiles/commit/9ac9c971) | The text editor card keeps its comment, and a mode test knows Linux | gelenmedya |
| [`12582f6a`](https://github.com/gelenmedya/rustyfiles/commit/12582f6a) | A stray blank line goes | gelenmedya |
| [`e5841fd9`](https://github.com/gelenmedya/rustyfiles/commit/e5841fd9) | ZIP themes build on the font themes, with smaller icons and a clean reset | gelenmedya |
| [`c7d755eb`](https://github.com/gelenmedya/rustyfiles/commit/c7d755eb) | GPUI is updated to the latest official version | gelenmedya |
| [`1f399d72`](https://github.com/gelenmedya/rustyfiles/commit/1f399d72) | A drive in the sidebar no longer offers Share, which failed for it | gelenmedya |
| [`2f2952db`](https://github.com/gelenmedya/rustyfiles/commit/2f2952db) | Delete asks first when the Recycle Bin's confirmation is on, as Explorer does | gelenmedya |
| [`802a59f2`](https://github.com/gelenmedya/rustyfiles/commit/802a59f2) | A Settings tab comes back as Settings after a restart, not as Home | gelenmedya |
| [`36fd12f4`](https://github.com/gelenmedya/rustyfiles/commit/36fd12f4) | The snip says why the built-in ran, and --snip waits for HyperSnip | gelenmedya |
| [`af126d2d`](https://github.com/gelenmedya/rustyfiles/commit/af126d2d) | The Properties window's cards show the HyperGlass behind them | gelenmedya |

## 🟡 Partly taken (only the parts in files tFiles kept) (61)

| Commit | Change | Author |
|---|---|---|
| [`4747a699`](https://github.com/gelenmedya/rustyfiles/commit/4747a699) | rf-app: add cfg(windows) guards in media, converter, bench and utility modules | fillial |
| [`15873c76`](https://github.com/gelenmedya/rustyfiles/commit/15873c76) | The Dock can keep pinned apps on the main screen only | sharif-git-dev |
| [`cafe4bd6`](https://github.com/gelenmedya/rustyfiles/commit/cafe4bd6) | rustyfiles moves to gpui-kit 1.0 on rf-gpui (the renderer switch and the fast start are gone) | gelenmedya |
| [`79c1ec8f`](https://github.com/gelenmedya/rustyfiles/commit/79c1ec8f) | The Dock calendar accepts several iCal addresses | Konstantin Pertsev |
| [`86d261a8`](https://github.com/gelenmedya/rustyfiles/commit/86d261a8) | HyperDownload's window and the Ferry question window open the task way; the lock test guards rf-gpui | gelenmedya |
| [`8646d6f8`](https://github.com/gelenmedya/rustyfiles/commit/8646d6f8) | rustyfiles builds on the official GPUI (rf-gpui): page wheel arms gone | gelenmedya |
| [`01dfdf66`](https://github.com/gelenmedya/rustyfiles/commit/01dfdf66) | A cut pasted here no longer waits for Esc, nor moves again (1927) | denfry |
| [`90482245`](https://github.com/gelenmedya/rustyfiles/commit/90482245) | Start search offers the Recycle Bin by its name | oakawol |
| [`84c3b22d`](https://github.com/gelenmedya/rustyfiles/commit/84c3b22d) | Wider Control Centre and calendar panels with locale date formatting | shteudguy |
| [`c26f594f`](https://github.com/gelenmedya/rustyfiles/commit/c26f594f) | A black desktop's log line names the missing wallpaper file | gelenmedya |
| [`7696b11d`](https://github.com/gelenmedya/rustyfiles/commit/7696b11d) | An add-on's Settings button scrolls the page to its settings | gelenmedya |
| [`86f95282`](https://github.com/gelenmedya/rustyfiles/commit/86f95282) | The shell desktop shows the picture that was set last, not a black screen | gelenmedya |
| [`cbc970f8`](https://github.com/gelenmedya/rustyfiles/commit/cbc970f8) | Stand down beside Explorer only for exclusive full-screen Alt+Tab | Konstantin Pertsev |
| [`dfa47f59`](https://github.com/gelenmedya/rustyfiles/commit/dfa47f59) | The add-on store is a list whose rows open for details and settings | gelenmedya |
| [`4963ccce`](https://github.com/gelenmedya/rustyfiles/commit/4963ccce) | Pin to Start on the dock finds per-user installs by their program and name | Konstantin Pertsev |
| [`4da525b9`](https://github.com/gelenmedya/rustyfiles/commit/4da525b9) | Keep the Dock switch honest in shell mode | oakawol |
| [`6e9b6b89`](https://github.com/gelenmedya/rustyfiles/commit/6e9b6b89) | The Dock switch's shell-mode note is in Turkish too | gelenmedya |
| [`def1ac88`](https://github.com/gelenmedya/rustyfiles/commit/def1ac88) | Restart and shut down can skip the confirmation question | Shivang Shukla |
| [`eb876d4d`](https://github.com/gelenmedya/rustyfiles/commit/eb876d4d) | The power menu's no-question switch has its Turkish text | gelenmedya |
| [`b1972eb4`](https://github.com/gelenmedya/rustyfiles/commit/b1972eb4) | The Dock can show the apps used last, after the running ones | gelenmedya |
| [`775928b3`](https://github.com/gelenmedya/rustyfiles/commit/775928b3) | A dock icon's wheel can turn the overall volume (3604) | pham-noah |
| [`115c5f59`](https://github.com/gelenmedya/rustyfiles/commit/115c5f59) | The One bar's window titles can be a size larger | alekszbono |
| [`92e16f73`](https://github.com/gelenmedya/rustyfiles/commit/92e16f73) | The Dock's clock can leave the date out | alekszbono |
| [`b4860370`](https://github.com/gelenmedya/rustyfiles/commit/b4860370) | The Dock's text can take a colour of its own | alekszbono |
| [`0cf26340`](https://github.com/gelenmedya/rustyfiles/commit/0cf26340) | Shortcuts can be shown without their arrow badge | alekszbono |
| [`b0467e8e`](https://github.com/gelenmedya/rustyfiles/commit/b0467e8e) | The log says what a live wallpaper app attached to the desktop | gelenmedya |
| [`27ca0952`](https://github.com/gelenmedya/rustyfiles/commit/27ca0952) | Start can be made smaller or larger in Settings | gelenmedya |
| [`7a6138fc`](https://github.com/gelenmedya/rustyfiles/commit/7a6138fc) | Clipboard history rules: what is kept and what is skipped | gelenmedya |
| [`b0edaf03`](https://github.com/gelenmedya/rustyfiles/commit/b0edaf03) | The keyboard layer can hand a clipboard panel its list keys | gelenmedya |
| [`9121d34d`](https://github.com/gelenmedya/rustyfiles/commit/9121d34d) | Win+V can open rustyfiles' own clipboard history, from Settings | gelenmedya |
| [`e9077e67`](https://github.com/gelenmedya/rustyfiles/commit/e9077e67) | The clipboard panel acts on the chosen entry and listens only while it can open | gelenmedya |
| [`1484c86a`](https://github.com/gelenmedya/rustyfiles/commit/1484c86a) | Apps dropped on the Dock's left island stay there as launchers | gelenmedya |
| [`7a2d0437`](https://github.com/gelenmedya/rustyfiles/commit/7a2d0437) | The Add-ons page has a search box | gelenmedya |
| [`cfd574bd`](https://github.com/gelenmedya/rustyfiles/commit/cfd574bd) | The Add-ons page reads its list again on Refresh and updates all | gelenmedya |
| [`37e15454`](https://github.com/gelenmedya/rustyfiles/commit/37e15454) | A left-island launcher drags to the middle island, with its picture | gelenmedya |
| [`3d63362c`](https://github.com/gelenmedya/rustyfiles/commit/3d63362c) | The desktop import keeps the icon size Explorer reports | Oakawol |
| [`2e6ffd7c`](https://github.com/gelenmedya/rustyfiles/commit/2e6ffd7c) | inalterm can be rustyfiles' terminal, also as administrator | gelenmedya |
| [`3507e4b2`](https://github.com/gelenmedya/rustyfiles/commit/3507e4b2) | App badges reach the Dock when rustyfiles is the Windows shell | gelenmedya |
| [`d4c09a3f`](https://github.com/gelenmedya/rustyfiles/commit/d4c09a3f) | Themes can bundle fonts and set the interface font and text size | OhMyCode |
| [`ebb286d2`](https://github.com/gelenmedya/rustyfiles/commit/ebb286d2) | The Dock shows the active LibreOffice module’s icon | OracleP5R |
| [`da90bbb7`](https://github.com/gelenmedya/rustyfiles/commit/da90bbb7) | Properties and HyperDownload windows have HyperGlass | gelenmedya |
| [`6f1e9bcf`](https://github.com/gelenmedya/rustyfiles/commit/6f1e9bcf) | The Add-ons page shows stars and downloads and sorts by them | gelenmedya |
| [`b70608cb`](https://github.com/gelenmedya/rustyfiles/commit/b70608cb) | A right click on the sound icon can open its menu | n3vzery |
| [`9a39ed52`](https://github.com/gelenmedya/rustyfiles/commit/9a39ed52) | Ctrl+Shift+Esc can open HyperTask | gelenmedya |
| [`59cca708`](https://github.com/gelenmedya/rustyfiles/commit/59cca708) | Win+Shift+S works over a program running as administrator | gelenmedya |
| [`94635d4b`](https://github.com/gelenmedya/rustyfiles/commit/94635d4b) | Keep tray overflow behind app menus when it resizes | Rose-Fantasy |
| [`c4ba46af`](https://github.com/gelenmedya/rustyfiles/commit/c4ba46af) | The store installs ZIP themes with icons and backgrounds | OhMyCode |
| [`7aac478f`](https://github.com/gelenmedya/rustyfiles/commit/7aac478f) | Start menu shows Remove from the dock for pinned apps | ByteForge |
| [`5e7c381b`](https://github.com/gelenmedya/rustyfiles/commit/5e7c381b) | The tab's terminal button opens inalterm when it is chosen | gelenmedya |
| [`44793e3a`](https://github.com/gelenmedya/rustyfiles/commit/44793e3a) | A community add-on says it is its author's before it is installed | gelenmedya |
| [`9c6d2c83`](https://github.com/gelenmedya/rustyfiles/commit/9c6d2c83) | Alt+Tab and the Windows key go to a remote desktop window in front | gelenmedya |
| [`026394a0`](https://github.com/gelenmedya/rustyfiles/commit/026394a0) | Alt+F4 on the desktop opens the shut down choices | gelenmedya |
| [`6380aff0`](https://github.com/gelenmedya/rustyfiles/commit/6380aff0) | The speed test also times Recycle Bin, permanent delete and move | gelenmedya |
| [`5a3c2a96`](https://github.com/gelenmedya/rustyfiles/commit/5a3c2a96) | hypersnip's add-on card has a switch for its drawing tools | gelenmedya |
| [`2cf1cfaa`](https://github.com/gelenmedya/rustyfiles/commit/2cf1cfaa) | Dock badges grow and move with their icon, at half its size | gelenmedya |
| [`238c68ac`](https://github.com/gelenmedya/rustyfiles/commit/238c68ac) | Installs from before the minimize flight was the default get it on once | gelenmedya |
| [`8805d871`](https://github.com/gelenmedya/rustyfiles/commit/8805d871) | Ctrl+V on the desktop makes a file of a copied picture or text | gelenmedya |
| [`fd414894`](https://github.com/gelenmedya/rustyfiles/commit/fd414894) | The shell guard and the admin helper carry rustyfiles' icon | gelenmedya |
| [`c3eabb74`](https://github.com/gelenmedya/rustyfiles/commit/c3eabb74) | The hypersnip card has Settings, and its Open button takes a snip | gelenmedya |
| [`5e4c5dd6`](https://github.com/gelenmedya/rustyfiles/commit/5e4c5dd6) | Win+Shift+S opens HyperSnip when it is installed | gelenmedya |
| [`f5b537e0`](https://github.com/gelenmedya/rustyfiles/commit/f5b537e0) | Settings of how the Dock hides wait until auto-hide is on | gelenmedya |

## ⛔ Left out (only touches a feature tFiles removed) (44)

| Commit | Change | Author |
|---|---|---|
| [`051a84e1`](https://github.com/gelenmedya/rustyfiles/commit/051a84e1) | Write calendar feed cache after dropping STATE lock | Konstantin Pertsev |
| [`076f6d4f`](https://github.com/gelenmedya/rustyfiles/commit/076f6d4f) | Shared desktop shortcuts dropped on the Recycle Bin are deleted, not refused | gelenmedya |
| [`2664952b`](https://github.com/gelenmedya/rustyfiles/commit/2664952b) | HyperMouse no longer takes a whole core when the temp folder is read-only | gelenmedya |
| [`210b5f3b`](https://github.com/gelenmedya/rustyfiles/commit/210b5f3b) | The Bluetooth button keeps its pressed state while the adapter starts | gelenmedya |
| [`287dd870`](https://github.com/gelenmedya/rustyfiles/commit/287dd870) | Running apps can be dragged while the divider shows | gelenmedya |
| [`c5162236`](https://github.com/gelenmedya/rustyfiles/commit/c5162236) | The Control Centre output list opens without resizing on every tick | Sahar Zolberg |
| [`4befd530`](https://github.com/gelenmedya/rustyfiles/commit/4befd530) | A panel over a thin dock leaves no empty strip above its row | cbhat5 |
| [`f5a56063`](https://github.com/gelenmedya/rustyfiles/commit/f5a56063) | As the shell, a live wallpaper no longer shows below maximised windows | vizet |
| [`8b0fdab6`](https://github.com/gelenmedya/rustyfiles/commit/8b0fdab6) | Do not slide the dock onto a stacked monitor | Konstantin Pertsev |
| [`4011a835`](https://github.com/gelenmedya/rustyfiles/commit/4011a835) | Keep the Start logo still when Dock magnification is off | sharif-git-dev |
| [`2ba345ef`](https://github.com/gelenmedya/rustyfiles/commit/2ba345ef) | Keep secondary docks on the monitor edge | Konstantin Pertsev |
| [`ac0c661d`](https://github.com/gelenmedya/rustyfiles/commit/ac0c661d) | The muted word in HyperIsland stands on one line | Oakawol |
| [`bf6c09a5`](https://github.com/gelenmedya/rustyfiles/commit/bf6c09a5) | An upward wheel turn over the volume lifts the mute | Oakawol |
| [`367bb42e`](https://github.com/gelenmedya/rustyfiles/commit/367bb42e) | The Dock asks again when the shell is slow with the pins | Shivang Shukla |
| [`3345d25d`](https://github.com/gelenmedya/rustyfiles/commit/3345d25d) | Right-clicking Start no longer opens the Start panel too | Shivang Shukla |
| [`13860c79`](https://github.com/gelenmedya/rustyfiles/commit/13860c79) | Hide the snow on a Dock island while its panel is open | vicode360 |
| [`df5eb5ff`](https://github.com/gelenmedya/rustyfiles/commit/df5eb5ff) | Keep the Start logo still when Dock magnification is Highlight | sharif-git-dev |
| [`6f7886f9`](https://github.com/gelenmedya/rustyfiles/commit/6f7886f9) | Show desktop toggles once per click on the Dock strip | vicode360 |
| [`61350cf8`](https://github.com/gelenmedya/rustyfiles/commit/61350cf8) | An opened add-on shows its whole one-line summary | gelenmedya |
| [`68e00816`](https://github.com/gelenmedya/rustyfiles/commit/68e00816) | A left-island launcher's menu opens on its own monitor | gelenmedya |
| [`ccaf032c`](https://github.com/gelenmedya/rustyfiles/commit/ccaf032c) | Add-on updates are looked for with any add-on installed | gelenmedya |
| [`810e244b`](https://github.com/gelenmedya/rustyfiles/commit/810e244b) | The desktop's landing box has no outline and glides between cells | gelenmedya |
| [`5122dbea`](https://github.com/gelenmedya/rustyfiles/commit/5122dbea) | A click on a dock icon whose start mark is still on starts the app again | dedizyum-oss |
| [`d7f1b2f5`](https://github.com/gelenmedya/rustyfiles/commit/d7f1b2f5) | Dock islands show where a dragged icon can be dropped | gelenmedya |
| [`d1b17a79`](https://github.com/gelenmedya/rustyfiles/commit/d1b17a79) | Start stays open over a full-screen game with the Dock auto-hidden | vizet |
| [`31ed30b4`](https://github.com/gelenmedya/rustyfiles/commit/31ed30b4) | The shaken pointer comes back to its own size | Oakawol |
| [`79945b53`](https://github.com/gelenmedya/rustyfiles/commit/79945b53) | Pinning a same-named shortcut keeps the earlier pin | Navneet Kumar Yadav |
| [`7124bfa1`](https://github.com/gelenmedya/rustyfiles/commit/7124bfa1) | The live wallpaper look rests after two minutes | n3vzery |
| [`6cfbeeef`](https://github.com/gelenmedya/rustyfiles/commit/6cfbeeef) | Clipboard history pastes files the way they were last taken | Navneet Kumar Yadav |
| [`557ea61d`](https://github.com/gelenmedya/rustyfiles/commit/557ea61d) | The tray clock fits Chinese, Japanese and Korean dates | gelenmedya |
| [`b7266add`](https://github.com/gelenmedya/rustyfiles/commit/b7266add) | A slow second click on a desktop icon's name renames it | gelenmedya |
| [`64b6b123`](https://github.com/gelenmedya/rustyfiles/commit/64b6b123) | The Dock's drop outline is thicker, longer and moves | gelenmedya |
| [`f08319ff`](https://github.com/gelenmedya/rustyfiles/commit/f08319ff) | The add-on search test knows HyperSnip | gelenmedya |
| [`9177399f`](https://github.com/gelenmedya/rustyfiles/commit/9177399f) | On a side Dock the Show desktop strip's line runs across its top | gelenmedya |
| [`981b4c23`](https://github.com/gelenmedya/rustyfiles/commit/981b4c23) | The desktop offers Paste for files copied in a remote session | gelenmedya |
| [`6abb4230`](https://github.com/gelenmedya/rustyfiles/commit/6abb4230) | The lock screen stays out of the recent apps | Oakawol |
| [`26ae79c4`](https://github.com/gelenmedya/rustyfiles/commit/26ae79c4) | Wait for Explorer's taskbar before starting the tray host | zrx |
| [`d3d9c4db`](https://github.com/gelenmedya/rustyfiles/commit/d3d9c4db) | Installed themes come first in the Add-ons theme list | LucasDelcloo |
| [`9aebb74b`](https://github.com/gelenmedya/rustyfiles/commit/9aebb74b) | Add a scrollbar to Start's app list | kushallimbasiya |
| [`30a7d8b1`](https://github.com/gelenmedya/rustyfiles/commit/30a7d8b1) | Anchor a compact thin Dock preview on the compact icon centre | Oakawol |
| [`0689eb8d`](https://github.com/gelenmedya/rustyfiles/commit/0689eb8d) | Auto-hide's slide rises before going and comes back on a spring | gelenmedya |
| [`86d8910a`](https://github.com/gelenmedya/rustyfiles/commit/86d8910a) | The add-on store shows which systems each add-on runs on | gelenmedya |
| [`09c0f87f`](https://github.com/gelenmedya/rustyfiles/commit/09c0f87f) | Win+Tab steps the open switcher selection forward | Oakawol |
| [`5710b42d`](https://github.com/gelenmedya/rustyfiles/commit/5710b42d) | An updated hypersnip takes over from the version that was running | gelenmedya |
