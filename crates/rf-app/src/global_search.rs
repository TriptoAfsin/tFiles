//! Global search (Ctrl+K): one box over rustyfiles' settings, the files and folders of the open folder and the indexed drives, the
//! commands, the window's tabs and the folders visited before. Scope chips narrow it (Tab moves to the next one); `>` types
//! commands only, `@` settings only, a path (or `/`) a place to go. A preview pane beside the results says what the picked row
//! is; Ctrl+Enter lists what can be done with it.
//!
//! WHY: each of these had a search of its own (the command palette, Ctrl+P, Ctrl+Shift+A, Ctrl+G, the search in Settings), and
//! people looked for a setting in the palette or a file in Settings. One box, with the old shortcuts left as they were.
//!
//! What it finds comes from the existing searches: `command_palette::commands`, `settings_view::all_settings` (the Settings
//! search's own rules), `quick_jump::search_disk` (the index, Everything when it is off), `folder_history`, `settings_rows`.
//! Disk work runs on the background executor; the folder's own files are listed once when the box opens.

use std::path::{Path, PathBuf};
use std::time::Duration;

use gpui_kit::assets::IconName as L;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::component::{Icon, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::command_palette::{Cmd, TabEntry};
use crate::settings::GsearchPreview;
use crate::settings_view::SettingHit;
use crate::t;
use crate::theme::{self, Palette};

/// What the box narrows to. `All` lists every section, a few rows each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    All,
    Files,
    Settings,
    Commands,
    Tabs,
}

const SCOPES: [Scope; 5] = [Scope::All, Scope::Files, Scope::Settings, Scope::Commands, Scope::Tabs];

impl Scope {
    fn label(self) -> &'static str {
        match self {
            Scope::All => t!("Tümü"),
            Scope::Files => t!("Dosyalar"),
            Scope::Settings => t!("Ayarlar"),
            Scope::Commands => t!("Komutlar"),
            Scope::Tabs => t!("Sekmeler"),
        }
    }
    fn next(self, back: bool) -> Scope {
        let i = SCOPES.iter().position(|s| *s == self).unwrap_or(0);
        let n = SCOPES.len();
        SCOPES[if back { (i + n - 1) % n } else { (i + 1) % n }]
    }
}

/// The groups the results are listed in, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Section {
    Go,
    Here,
    Settings,
    Commands,
    Tabs,
    Recent,
    Drives,
    Windows,
}

impl Section {
    fn title(self) -> &'static str {
        match self {
            Section::Go => t!("Git"),
            Section::Here => t!("Bu klasörde"),
            Section::Settings => t!("Ayarlar"),
            Section::Commands => t!("Komutlar"),
            Section::Tabs => t!("Sekmeler"),
            Section::Recent => t!("Daha önce gezilen klasörler"),
            Section::Drives => t!("Sürücülerde"),
            Section::Windows => t!("Windows ayarları"),
        }
    }
    fn scope(self) -> Scope {
        match self {
            Section::Go | Section::Here | Section::Recent | Section::Drives => Scope::Files,
            Section::Settings | Section::Windows => Scope::Settings,
            Section::Commands => Scope::Commands,
            Section::Tabs => Scope::Tabs,
        }
    }
}

/// One result.
#[derive(Clone, Debug, PartialEq)]
enum Hit {
    /// A file or folder on disk (the open folder's or an indexed drive's).
    Path { path: PathBuf, is_dir: bool },
    /// An index into `settings`.
    Setting(usize),
    /// An index into `cmds`.
    Cmd(usize),
    /// An index into `tabs`.
    Tab(usize),
    /// A folder visited before.
    Folder(PathBuf),
    /// A typed path to go to.
    Go(PathBuf),
    /// A Windows settings page: its title, where it is, and what opens it (`settings_rows::open`).
    Win { title: String, detail: String, launch: String },
}

/// What can be done with a result (the Enter one first; Ctrl+Enter lists them).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Act {
    Open,
    NewTab,
    Reveal,
    CopyPath,
    Terminal,
    Shelf,
    Toggle,
}

impl Act {
    fn label(self, hit: &Hit, on: Option<bool>) -> &'static str {
        match self {
            Act::Open => match hit {
                Hit::Setting(_) => t!("Ayarı aç"),
                Hit::Tab(_) => t!("Sekmeye geç"),
                Hit::Cmd(_) => t!("Çalıştır"),
                _ => t!("Aç"),
            },
            Act::NewTab => t!("Yeni sekmede aç"),
            Act::Reveal => t!("Klasöründe göster"),
            Act::CopyPath => t!("Yolu kopyala"),
            Act::Terminal => t!("Terminalde aç"),
            Act::Shelf => t!("Rafa ekle"),
            Act::Toggle => {
                if on == Some(true) {
                    t!("Devre dışı bırak")
                } else {
                    t!("Etkinleştir")
                }
            }
        }
    }
    fn keys(self) -> &'static str {
        match self {
            Act::Open => "Enter",
            Act::NewTab => "Ctrl+T",
            Act::Reveal => "Ctrl+R",
            Act::CopyPath => "Ctrl+Shift+C",
            Act::Terminal => "",
            Act::Shelf => "Ctrl+Shift+S",
            Act::Toggle => "Alt+Enter",
        }
    }
    fn icon(self) -> L {
        match self {
            Act::Open => L::CornerDownLeft,
            Act::NewTab => L::Plus,
            Act::Reveal => L::FolderSearch,
            Act::CopyPath => L::Link,
            Act::Terminal => L::SquareTerminal,
            Act::Shelf => L::Inbox,
            Act::Toggle => L::ToggleRight,
        }
    }
}

/// What the workspace is asked to do (the box closes first).
pub enum GsEvent {
    Dismiss,
    Run(Box<dyn Action>),
    /// A folder to open in the active tab.
    Navigate(PathBuf),
    /// A folder to open in a new tab.
    NewTab(PathBuf),
    /// A file's folder opened with the file selected.
    Reveal(PathBuf),
    Tab { closed: bool, id: usize },
    Setting(SettingHit),
    Shelf(PathBuf),
    /// The closing animation has played: the box can go.
    Closed,
}

/// How long the box takes to fade out after it is dismissed (a little quicker than the 180 ms it takes to open).
const CLOSE_MS: u64 = 140;

impl EventEmitter<GsEvent> for GlobalSearch {}

/// One row of the list: a section's head or a result.
#[derive(Clone, Debug, PartialEq)]
enum Row {
    Head(Section, usize),
    Hit(Section, Hit),
}

const ROW_H: f32 = 34.;
const HEAD_H: f32 = 26.;
const LIST_MAX_H: f32 = 400.;
/// The card's width without and with the preview pane, and the window width under which "Wide windows only" leaves it out.
const CARD_W: f32 = 600.;
const PREVIEW_W: f32 = 260.;
const WIDE_FROM: f32 = 960.;
/// The chips are the same width, so the pill under the chosen one can slide by a fixed step.
const CHIP_W: f32 = 86.;
const CHIP_GAP: f32 = 4.;
/// The most rows of one section when a single scope is chosen (in "All" the setting says how many).
const SCOPE_MAX: usize = 40;
/// How deep below the open folder its listing goes, and how many entries it keeps at most (a huge tree must not stall the box).
const HERE_DEPTH: usize = 2;
const HERE_MAX: usize = 20_000;
const DISK_DEBOUNCE: Duration = Duration::from_millis(140);

/// An entry of the open folder's listing, its name folded once.
#[derive(Clone)]
struct Listed {
    path: PathBuf,
    folded: String,
    is_dir: bool,
    depth: usize,
}

pub struct GlobalSearch {
    input: Entity<InputState>,
    scope: Scope,
    /// The chip the pill slides from, and a count that names each slide's animation.
    pill_from: Scope,
    pill_moves: usize,
    cmds: Vec<Cmd>,
    settings: Vec<SettingHit>,
    tabs: Vec<TabEntry>,
    folders: Vec<crate::folder_history::Visit>,
    /// The open folder and its listing (filled in the background).
    here_dir: Option<PathBuf>,
    here: Vec<Listed>,
    /// The indexed drives' answer to the last query, and that query.
    drives: Vec<(PathBuf, bool)>,
    drives_for: String,
    drives_gen: usize,
    rows: Vec<Row>,
    /// An index into `rows`; always a `Row::Hit` when there is one.
    selected: usize,
    /// Ctrl+Enter's list of actions for the selected row, and the one picked in it.
    actions: Option<(Vec<Act>, usize)>,
    scroll: ScrollHandle,
    /// The selected file's details for the preview (filled in the background).
    meta: Option<(PathBuf, String)>,
    animate: bool,
    /// Dismissed, fading out: it takes no more keys or clicks, and goes on [`GsEvent::Closed`].
    closing: bool,
    _sub: Subscription,
    /// Takes the action keys (Ctrl+T, Ctrl+R, …) while the box is open; dropped with it.
    _keys: Subscription,
    _tasks: Vec<Task<()>>,
    _disk: Option<Task<()>>,
    _meta: Option<Task<()>>,
}

/// What a typed query asks for: the scope its first letter picks (`>` commands, `@` settings, `/` a path) and the rest.
fn parse_query(raw: &str) -> (Option<Scope>, String) {
    let t = raw.trim_start();
    if let Some(rest) = t.strip_prefix('>') {
        return (Some(Scope::Commands), rest.trim().to_string());
    }
    if let Some(rest) = t.strip_prefix('@') {
        return (Some(Scope::Settings), rest.trim().to_string());
    }
    (None, t.trim_end().to_string())
}

/// The path a query names, to go to: `C:\…`, `\\server\…`, `%APPDATA%…`, or anything after a leading `/`.
fn typed_path(raw: &str) -> Option<PathBuf> {
    let t = raw.trim();
    if let Some(rest) = t.strip_prefix('/') {
        let rest = rest.trim();
        return (!rest.is_empty()).then(|| PathBuf::from(rest));
    }
    crate::command_palette::as_path(t)
}

/// How well an entry of the open folder matches the folded query: every word has to be in its name; the folder's own entries
/// come before the ones below it.
fn here_score(l: &Listed, words: &[String]) -> Option<i32> {
    let mut total = 0;
    for w in words {
        total += crate::quick_search::score_folded(&l.folded, w, false)?;
    }
    Some(total - l.depth as i32 * 120 + if l.is_dir { 5 } else { 0 })
}

/// The open folder's files and folders, [`HERE_DEPTH`] levels down, at most [`HERE_MAX`]; hidden ones only when they are shown.
fn list_here(dir: &Path, include_hidden: bool) -> Vec<Listed> {
    let mut out = Vec::new();
    let mut level = vec![dir.to_path_buf()];
    for depth in 0..=HERE_DEPTH {
        let mut next = Vec::new();
        for d in &level {
            let Ok(rd) = std::fs::read_dir(d) else { continue };
            for e in rd.flatten() {
                if out.len() >= HERE_MAX {
                    return out;
                }
                let name = e.file_name().to_string_lossy().into_owned();
                let Ok(ft) = e.file_type() else { continue };
                if !include_hidden && is_hidden(&e, &name) {
                    continue;
                }
                let is_dir = ft.is_dir();
                let path = e.path();
                if is_dir && depth < HERE_DEPTH {
                    next.push(path.clone());
                }
                out.push(Listed { folded: crate::quick_search::fold(&name), path, is_dir, depth });
            }
        }
        level = next;
    }
    out
}

#[cfg(windows)]
fn is_hidden(e: &std::fs::DirEntry, _name: &str) -> bool {
    use std::os::windows::fs::MetadataExt as _;
    // FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM (the directory read has the attributes already: no extra call to the disk)
    e.metadata().is_ok_and(|m| m.file_attributes() & 0x6 != 0)
}

#[cfg(not(windows))]
fn is_hidden(_e: &std::fs::DirEntry, name: &str) -> bool {
    name.starts_with('.')
}

/// The action a key does on the selected result while the box is open (the keys of `Act::keys`).
fn act_key(k: &Keystroke) -> Option<Act> {
    let m = &k.modifiers;
    let ctrl = m.control || m.platform;
    match k.key.as_str() {
        "t" if ctrl && !m.shift && !m.alt => Some(Act::NewTab),
        "r" if ctrl && !m.shift && !m.alt => Some(Act::Reveal),
        "c" if ctrl && m.shift && !m.alt => Some(Act::CopyPath),
        "s" if ctrl && m.shift && !m.alt => Some(Act::Shelf),
        // (not Ctrl+Space: Windows takes that for switching the input language)
        "enter" if m.alt && !ctrl && !m.shift => Some(Act::Toggle),
        _ => None,
    }
}

/// The sections a scope lists.
fn shows(scope: Scope, section: Section) -> bool {
    scope == Scope::All || section.scope() == scope
}

/// Puts the results into rows: sections in order, each with its head and at most `per` rows.
fn into_rows(mut hits: Vec<(Section, i32, Hit)>, per: usize) -> Vec<Row> {
    // best first inside a section, the sections in their order (a stable sort keeps the order a source gave for equal scores)
    hits.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    let mut rows = Vec::new();
    let mut i = 0;
    while i < hits.len() {
        let sec = hits[i].0;
        let n = hits[i..].iter().take_while(|h| h.0 == sec).count();
        rows.push(Row::Head(sec, n));
        rows.extend(hits[i..i + n].iter().take(per).map(|h| Row::Hit(sec, h.2.clone())));
        i += n;
    }
    rows
}

impl GlobalSearch {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        prefix: &str,
        here_dir: Option<PathBuf>,
        tabs: Vec<TabEntry>,
        terminal: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let s = cx.global::<crate::settings::Settings>().clone();
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(t!("Ayar, dosya, komut veya sekme ara…")));
        if !prefix.is_empty() {
            let text = prefix.to_string();
            input.update(cx, |st, cx| st.set_value(text, window, cx));
        }
        let sub = cx.subscribe_in(&input, window, |this, _, ev: &InputEvent, window, cx| match ev {
            InputEvent::Change => this.refilter(window, cx),
            // Ctrl+Enter (the input's own "secondary" Enter): the selected row's actions, or closes them
            InputEvent::PressEnter { secondary: true, .. } => this.toggle_actions(cx),
            InputEvent::PressEnter { .. } => {
                if let Some((acts, i)) = this.actions.clone() {
                    this.run(acts[i], window, cx);
                } else {
                    this.run(Act::Open, window, cx);
                }
            }
            _ => {}
        });
        input.update(cx, |st, cx| st.focus(window, cx));
        let settings = if s.gsearch_settings { crate::settings_view::all_settings(window, cx) } else { Vec::new() };
        if s.gsearch_windows {
            crate::settings_rows::warm();
        }
        // the action keys are taken before the bindings: the window's Ctrl+T (new tab) and Ctrl+R (refresh) have no context, so
        // GPUI would rank them above a binding in this box's context, and a new tab would open behind the box
        let me = cx.entity().downgrade();
        let window_id = window.window_handle().window_id();
        let keys = cx.intercept_keystrokes(move |ev, window, cx| {
            if window.window_handle().window_id() != window_id {
                return;
            }
            let Some(act) = act_key(&ev.keystroke) else { return };
            let Some(me) = me.upgrade() else { return };
            if me.read(cx).closing {
                return;
            }
            cx.stop_propagation();
            me.update(cx, |this, cx| this.run(act, window, cx));
        });
        let mut this = Self {
            _keys: keys,
            input,
            scope: Scope::All,
            pill_from: Scope::All,
            pill_moves: 0,
            cmds: crate::command_palette::offered(crate::command_palette::commands(), terminal),
            settings,
            tabs: if s.gsearch_tabs { tabs } else { Vec::new() },
            folders: if s.gsearch_history { crate::folder_history::snapshot() } else { Vec::new() },
            here_dir: here_dir.filter(|_| s.gsearch_folder),
            here: Vec::new(),
            drives: Vec::new(),
            drives_for: String::new(),
            drives_gen: 0,
            rows: Vec::new(),
            selected: 0,
            actions: None,
            scroll: ScrollHandle::new(),
            meta: None,
            animate: crate::settings::animations(),
            closing: false,
            _sub: sub,
            _tasks: Vec::new(),
            _disk: None,
            _meta: None,
        };
        // the open folder is listed once, in the background; the rows are made again when it is there
        if let Some(dir) = this.here_dir.clone() {
            let hidden = s.show_hidden;
            let task = cx.spawn_in(window, async move |this, cx| {
                let listed = cx.background_executor().spawn(async move { list_here(&dir, hidden) }).await;
                let _ = this.update_in(cx, |this, window, cx| {
                    this.here = listed;
                    // (the listing arriving right after the box opened: start on its first row, not on what was there before it)
                    if this.query(cx).trim().is_empty() {
                        this.selected = usize::MAX;
                    }
                    this.rebuild(window, cx);
                });
            });
            this._tasks.push(task);
        }
        this.refilter(window, cx);
        this
    }

    fn query(&self, cx: &App) -> String {
        self.input.read(cx).value().to_string()
    }

    /// The scope in force: the one a typed `>` / `@` asks for, else the chosen chip.
    fn scope_now(&self, cx: &App) -> Scope {
        parse_query(&self.query(cx)).0.unwrap_or(self.scope)
    }

    fn refilter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.actions = None;
        self.rebuild(window, cx);
        self.search_drives(window, cx);
    }

    /// The indexed drives' search for the query, after a short pause in the typing (the index answers in milliseconds, but not
    /// for every keystroke of a fast typist).
    fn search_drives(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let s = cx.global::<crate::settings::Settings>();
        let (index_on, hidden, wanted) = (s.name_index, s.show_hidden, s.gsearch_index);
        let raw = self.query(cx);
        let (forced, q) = parse_query(&raw);
        let scope = forced.unwrap_or(self.scope);
        if !wanted || q.chars().count() < 2 || typed_path(&raw).is_some() || !shows(scope, Section::Drives) {
            self._disk = None;
            if !self.drives.is_empty() {
                self.drives.clear();
                self.rebuild(window, cx);
            }
            return;
        }
        if q == self.drives_for {
            return;
        }
        self.drives_gen += 1;
        let generation = self.drives_gen;
        self._disk = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(DISK_DEBOUNCE).await;
            let query = q.clone();
            let (hits, _) = cx
                .background_executor()
                .spawn(async move { crate::quick_jump::search_disk(&query, crate::quick_jump::JumpMode::Workspace, index_on, hidden) })
                .await;
            let _ = this.update_in(cx, |this, window, cx| {
                if this.drives_gen != generation {
                    return;
                }
                this.drives = hits.into_iter().map(|e| (e.path, e.is_dir)).collect();
                this.drives_for = q;
                this.rebuild(window, cx);
            });
        }));
    }

    /// Makes the rows again from what is known now (the query, the scope, the listings).
    fn rebuild(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw = self.query(cx);
        let (forced, q) = parse_query(&raw);
        let scope = forced.unwrap_or(self.scope);
        let folded = crate::quick_search::fold(&q);
        let words: Vec<String> = folded.split_whitespace().map(str::to_string).collect();
        let lower = q.to_lowercase();
        let st = cx.global::<crate::settings::Settings>();
        let per = if scope == Scope::All { usize::from(st.gsearch_per_section.max(1)) } else { SCOPE_MAX };
        let windows_on = st.gsearch_windows;
        let mut hits: Vec<(Section, i32, Hit)> = Vec::new();

        if let Some(p) = typed_path(&raw).filter(|_| forced.is_none()) {
            hits.push((Section::Go, 0, Hit::Go(p)));
        }
        let path_typed = !hits.is_empty();
        let empty = words.is_empty();

        if shows(scope, Section::Here) && !path_typed {
            if empty {
                // (nothing typed: the folder's own first entries, folders first, as it lists them)
                let mut top: Vec<&Listed> = self.here.iter().filter(|l| l.depth == 0).collect();
                top.sort_by_key(|l| !l.is_dir);
                hits.extend(top.into_iter().take(per).map(|l| (Section::Here, 0, Hit::Path { path: l.path.clone(), is_dir: l.is_dir })));
            } else {
                hits.extend(self.here.iter().filter_map(|l| here_score(l, &words).map(|s| (Section::Here, s, Hit::Path { path: l.path.clone(), is_dir: l.is_dir }))));
            }
        }
        if shows(scope, Section::Settings) && !empty && !path_typed {
            for (rank, i) in crate::settings_view::find_settings(&self.settings, &q).into_iter().enumerate() {
                // (a setting whose own title has the words first, then one whose description has them, then one found by its
                // page's name: "hidden" puts "Show hidden items" before every setting of the page "Hidden items, extensions, …")
                let h = &self.settings[i];
                let (title, desc) = (crate::quick_search::fold(&h.title), crate::quick_search::fold(h.desc.as_deref().unwrap_or("")));
                let tier = if words.iter().all(|w| title.contains(w.as_str())) {
                    2
                } else if words.iter().all(|w| title.contains(w.as_str()) || desc.contains(w.as_str())) {
                    1
                } else {
                    0
                };
                // (and of those, one with a switch first: it is the setting itself, the others are lists and buttons about it)
                hits.push((Section::Settings, tier * 10_000 + i32::from(h.switch.is_some()) * 5_000 - rank as i32, Hit::Setting(i)));
            }
        }
        if shows(scope, Section::Commands) && !path_typed && (!empty || scope == Scope::Commands) {
            for (i, c) in self.cmds.iter().enumerate() {
                if let Some(s) = crate::command_palette::score(c.label, &lower) {
                    hits.push((Section::Commands, s, Hit::Cmd(i)));
                }
            }
        }
        if shows(scope, Section::Tabs) && !path_typed {
            for (i, tab) in self.tabs.iter().enumerate() {
                let one = |w: &str| crate::command_palette::score(&tab.label, w).map(|s| s + 10).into_iter().chain(crate::command_palette::score(&tab.detail, w)).max();
                let s = if lower.is_empty() { Some(0) } else { lower.split_whitespace().map(one).sum::<Option<i32>>() };
                if let Some(s) = s {
                    // (open tabs before closed ones of the same match; the order they were given in otherwise)
                    hits.push((Section::Tabs, s * 100 - i32::from(tab.closed) * 50 - i as i32, Hit::Tab(i)));
                }
            }
        }
        if shows(scope, Section::Recent) && !path_typed {
            let ranked = crate::folder_history::rank(&self.folders, &lower);
            let here = self.here_dir.as_deref();
            for (s, v) in ranked.into_iter().filter(|(_, v)| Some(v.path.as_path()) != here) {
                hits.push((Section::Recent, s, Hit::Folder(v.path.clone())));
            }
        }
        if shows(scope, Section::Drives) && !path_typed && !empty && self.drives_for == q {
            // (what the open folder lists already is not listed twice)
            let known: std::collections::HashSet<&Path> = hits.iter().filter_map(|h| if let Hit::Path { path, .. } = &h.2 { Some(path.as_path()) } else { None }).collect();
            let fresh: Vec<(PathBuf, bool)> = self.drives.iter().filter(|(p, _)| !known.contains(p.as_path())).cloned().collect();
            let n = fresh.len() as i32;
            hits.extend(fresh.into_iter().enumerate().map(|(i, (path, is_dir))| (Section::Drives, n - i as i32, Hit::Path { path, is_dir })));
        }
        if windows_on && shows(scope, Section::Windows) && !path_typed && folded.chars().count() >= 2 {
            for (i, item) in crate::settings_rows::find(&folded, &|_| 0).into_iter().enumerate() {
                if let crate::quick_search::Target::Setting { launch, .. } = item.target {
                    hits.push((Section::Windows, -(i as i32), Hit::Win { title: item.title, detail: item.detail, launch }));
                }
            }
        }

        // the row that was picked stays picked when it is still there (the drives' answer arriving must not move it)
        let was = if self.selected == usize::MAX { None } else { self.selected_hit() };
        self.rows = into_rows(hits, per);
        self.selected = was.and_then(|h| self.rows.iter().position(|r| matches!(r, Row::Hit(_, x) if *x == h))).unwrap_or_else(|| self.first_hit());
        if self.selected == self.first_hit() {
            self.scroll.set_offset(point(px(0.), px(0.)));
        }
        self.load_meta(window, cx);
        cx.notify();
    }

    fn first_hit(&self) -> usize {
        self.rows.iter().position(|r| matches!(r, Row::Hit(..))).unwrap_or(0)
    }

    fn selected_hit(&self) -> Option<Hit> {
        match self.rows.get(self.selected) {
            Some(Row::Hit(_, h)) => Some(h.clone()),
            _ => None,
        }
    }

    /// Moves the selection by `by` results (over the heads), round the ends.
    fn step(&mut self, by: isize, window: &mut Window, cx: &mut Context<Self>) {
        let hits: Vec<usize> = self.rows.iter().enumerate().filter(|(_, r)| matches!(r, Row::Hit(..))).map(|(i, _)| i).collect();
        if hits.is_empty() {
            return;
        }
        let at = hits.iter().position(|&i| i == self.selected).unwrap_or(0) as isize;
        let n = hits.len() as isize;
        self.selected = hits[((at + by) % n + n) as usize % hits.len()];
        self.scroll.scroll_to_item(self.selected);
        self.load_meta(window, cx);
        cx.notify();
    }

    fn set_scope(&mut self, scope: Scope, window: &mut Window, cx: &mut Context<Self>) {
        if scope == self.scope {
            return;
        }
        // (a typed `>` or `@` picked the scope: a chip replaces it with its own)
        let raw = self.query(cx);
        if parse_query(&raw).0.is_some() {
            let rest = parse_query(&raw).1;
            self.input.update(cx, |st, cx| st.set_value(rest, window, cx));
        }
        self.pill_from = self.scope;
        self.pill_moves += 1;
        self.scope = scope;
        self.drives_for.clear();
        self.refilter(window, cx);
    }

    /// The file details the preview shows for the selected path, read in the background (a network folder can be slow).
    fn load_meta(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Hit::Path { path, is_dir: false }) = self.selected_hit() else {
            self._meta = None;
            return;
        };
        if self.meta.as_ref().is_some_and(|(p, _)| *p == path) {
            return;
        }
        let p = path.clone();
        self._meta = Some(cx.spawn_in(window, async move |this, cx| {
            let text = cx
                .background_executor()
                .spawn(async move {
                    let m = std::fs::metadata(&p).ok()?;
                    let size = rf_core::format::size(m.len());
                    let when = m
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| rf_core::format::datetime_full(d.as_millis() as i64))
                        .unwrap_or_default();
                    Some(if when.is_empty() { size } else { format!("{size} · {when}") })
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.meta = Some((path, text.unwrap_or_default()));
                cx.notify();
            });
        }));
    }

    /// What can be done with a result, the Enter one first.
    fn acts_for(&self, hit: &Hit) -> Vec<Act> {
        match hit {
            Hit::Path { is_dir: true, .. } | Hit::Folder(_) | Hit::Go(_) => vec![Act::Open, Act::NewTab, Act::CopyPath, Act::Terminal, Act::Shelf],
            Hit::Path { is_dir: false, .. } => vec![Act::Open, Act::Reveal, Act::CopyPath, Act::Terminal, Act::Shelf],
            Hit::Setting(i) if self.settings.get(*i).is_some_and(|s| s.switch.is_some()) => vec![Act::Open, Act::Toggle],
            _ => vec![Act::Open],
        }
    }

    fn switch_of(&self, hit: &Hit) -> Option<bool> {
        match hit {
            Hit::Setting(i) => self.settings.get(*i).and_then(|s| s.switch).map(|w| w.0),
            _ => None,
        }
    }

    /// Flips a setting's switch in place: the box stays open, the row and the preview show the new state.
    fn toggle(&mut self, i: usize, cx: &mut Context<Self>) {
        let Some((on, set)) = self.settings.get(i).and_then(|s| s.switch) else { return };
        crate::settings::update(cx, |s| set(s, !on));
        if let Some(h) = self.settings.get_mut(i) {
            h.switch = Some((!on, set));
        }
        cx.notify();
    }

    /// Whether closing plays an animation (the app's animations setting when the box opened).
    pub(crate) fn animates(&self) -> bool {
        self.animate
    }

    pub(crate) fn is_closing(&self) -> bool {
        self.closing
    }

    /// Starts the fade out; [`GsEvent::Closed`] follows when it has played.
    pub(crate) fn close(&mut self, cx: &mut Context<Self>) {
        if self.closing {
            return;
        }
        self.closing = true;
        self.actions = None;
        self._tasks.push(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_millis(CLOSE_MS)).await;
            this.update(cx, |_, cx| cx.emit(GsEvent::Closed)).ok();
        }));
        cx.notify();
    }

    fn run(&mut self, act: Act, window: &mut Window, cx: &mut Context<Self>) {
        if self.closing {
            return;
        }
        let Some(hit) = self.selected_hit() else { return };
        if !self.acts_for(&hit).contains(&act) && act != Act::Open {
            return;
        }
        let path = match &hit {
            Hit::Path { path, .. } | Hit::Folder(path) | Hit::Go(path) => Some(path.clone()),
            _ => None,
        };
        match act {
            Act::Toggle => {
                if let Hit::Setting(i) = hit {
                    self.toggle(i, cx);
                }
                self.actions = None;
                return;
            }
            Act::CopyPath => {
                if let Some(p) = path {
                    cx.write_to_clipboard(ClipboardItem::new_string(p.to_string_lossy().into_owned()));
                }
                cx.emit(GsEvent::Dismiss);
            }
            Act::Terminal => {
                if let Some(p) = path {
                    let dir = if p.is_dir() { p } else { p.parent().map(Path::to_path_buf).unwrap_or(p) };
                    crate::ctx_menu::open_terminal(dir);
                }
                cx.emit(GsEvent::Dismiss);
            }
            Act::Shelf => cx.emit(path.map_or(GsEvent::Dismiss, GsEvent::Shelf)),
            Act::NewTab => cx.emit(path.map_or(GsEvent::Dismiss, GsEvent::NewTab)),
            Act::Reveal => cx.emit(path.map_or(GsEvent::Dismiss, GsEvent::Reveal)),
            Act::Open => match hit {
                Hit::Path { path, is_dir: true } | Hit::Folder(path) | Hit::Go(path) => cx.emit(GsEvent::Navigate(path)),
                Hit::Path { path, is_dir: false } => {
                    // (opening can wait on the program that opens it: off the interface thread)
                    cx.background_spawn(async move {
                        if let Err(e) = rf_win::openrules::open(&path) {
                            log::warn!("global search: open {}: {e:#}", path.display());
                        }
                    })
                    .detach();
                    cx.emit(GsEvent::Dismiss);
                }
                Hit::Setting(i) => {
                    if let Some(h) = self.settings.get(i).cloned() {
                        cx.emit(GsEvent::Setting(h));
                    }
                }
                Hit::Cmd(i) => cx.emit(GsEvent::Run((self.cmds[i].action)())),
                Hit::Tab(i) => {
                    let tab = &self.tabs[i];
                    cx.emit(GsEvent::Tab { closed: tab.closed, id: tab.id });
                }
                Hit::Win { launch, .. } => {
                    cx.background_spawn(async move {
                        if let Err(e) = crate::settings_rows::open(&launch) {
                            log::warn!("global search: a Windows settings page could not be opened: {e:#}");
                        }
                    })
                    .detach();
                    cx.emit(GsEvent::Dismiss);
                }
            },
        }
        let _ = window;
    }

    fn toggle_actions(&mut self, cx: &mut Context<Self>) {
        if self.actions.take().is_none() {
            if let Some(h) = self.selected_hit() {
                self.actions = Some((self.acts_for(&h), 0));
            }
        }
        cx.notify();
    }

    fn next_scope(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        let next = self.scope_now(cx).next(back);
        self.set_scope(next, window, cx);
    }

    /// The keys the bindings do not take: Up, Down, Page Up / Down and Escape (Tab is bound in `GSEARCH_CTX`, the action keys are
    /// taken by [`act_key`] before the bindings).
    fn on_key(&mut self, ev: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.closing {
            return;
        }
        let k = &ev.keystroke;
        let mut used = true;
        match k.key.as_str() {
            "down" => {
                if let Some((acts, i)) = self.actions.as_mut() {
                    *i = (*i + 1) % acts.len();
                    cx.notify();
                } else {
                    self.step(1, window, cx);
                }
            }
            "up" => {
                if let Some((acts, i)) = self.actions.as_mut() {
                    *i = (*i + acts.len() - 1) % acts.len();
                    cx.notify();
                } else {
                    self.step(-1, window, cx);
                }
            }
            "pagedown" => self.step(8, window, cx),
            "pageup" => self.step(-8, window, cx),
            "escape" => {
                if self.actions.take().is_some() {
                    cx.notify();
                } else {
                    cx.emit(GsEvent::Dismiss);
                }
            }
            _ => used = false,
        }
        if used {
            cx.stop_propagation();
        }
    }

    // ------------------------------------------------------------------ drawing

    fn chips(&self, scope: Scope, counts: &[(Scope, usize)], p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let at = |s: Scope| SCOPES.iter().position(|x| *x == s).unwrap_or(0) as f32 * (CHIP_W + CHIP_GAP);
        let (from, to) = (at(self.pill_from), at(scope));
        let pill = div().absolute().top_0().h_full().w(px(CHIP_W)).rounded(theme::RADIUS_SM).bg(p.selection);
        let pill: AnyElement = if self.animate && from != to {
            pill.with_animation(("gs-pill", self.pill_moves), Animation::new(Duration::from_millis(180)).with_easing(ease_out_quint()), move |d, t| d.left(px(from + (to - from) * t)))
                .into_any_element()
        } else {
            pill.left(px(to)).into_any_element()
        };
        let mut row = h_flex().relative().gap(px(CHIP_GAP)).child(pill);
        for s in SCOPES {
            let n = counts.iter().find(|c| c.0 == s).map_or(0, |c| c.1);
            let on = s == scope;
            row = row.child(
                h_flex()
                    .id(("gs-chip", s as usize))
                    .w(px(CHIP_W))
                    .h(px(26.))
                    .gap_1()
                    .justify_center()
                    .items_center()
                    .rounded(theme::RADIUS_SM)
                    .text_xs()
                    .cursor_pointer()
                    .text_color(if on { p.text } else { p.text_secondary })
                    .when(!on, |d| d.hover(|h| h.text_color(p.text)))
                    .child(s.label())
                    .when(n > 0 && s != Scope::All, |d| d.child(div().text_color(p.text_tertiary).child(n.to_string())))
                    .on_click(cx.listener(move |this, _, window, cx| this.set_scope(s, window, cx))),
            );
        }
        row.into_any_element()
    }

    fn hit_view(&self, hit: &Hit) -> (L, String, String) {
        match hit {
            Hit::Path { path, is_dir } => {
                let name = if *is_dir { rf_core::history::display_name(path) } else { crate::quick_search::file_name(path) };
                // (the open folder's own entries need no place: it is the folder on screen)
                let parent = path.parent().filter(|p| Some(*p) != self.here_dir.as_deref()).map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
                (if *is_dir { L::Folder } else { L::File }, name, parent)
            }
            Hit::Folder(path) => (L::Clock, rf_core::history::display_name(path), path.to_string_lossy().into_owned()),
            Hit::Go(path) => (L::FolderOpen, format!("{} {}", t!("Git:"), path.display()), String::new()),
            Hit::Setting(i) => {
                let s = &self.settings[*i];
                (L::Settings, s.title.clone(), s.place.clone())
            }
            Hit::Cmd(i) => {
                let c = &self.cmds[*i];
                (c.icon, c.label.to_string(), c.keys.to_string())
            }
            Hit::Tab(i) => {
                let tab = &self.tabs[*i];
                let detail = if tab.closed { format!("{} · {}", t!("Kapatıldı"), tab.detail) } else { tab.detail.clone() };
                (if tab.closed { L::RotateCcw } else { L::PanelTop }, tab.label.clone(), detail)
            }
            Hit::Win { title, detail, .. } => (L::SlidersHorizontal, title.clone(), detail.clone()),
        }
    }

    fn row_el(&self, ix: usize, hit: &Hit, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let sel = ix == self.selected;
        let (icon, label, detail) = self.hit_view(hit);
        let switch = match hit {
            Hit::Setting(i) => self.settings[*i].switch.map(|w| (*i, w.0)),
            _ => None,
        };
        h_flex()
            .id(("gs-row", ix))
            .h(px(ROW_H))
            .flex_shrink_0()
            .px_3()
            .gap_3()
            .items_center()
            .rounded(theme::RADIUS_SM)
            .text_sm()
            .when(sel, |d| d.bg(p.selection))
            .when(!sel, |d| d.hover(|s| s.bg(p.hover)))
            .child(Icon::new(icon).size(px(16.)).text_color(if sel { p.accent } else { p.text_secondary }))
            .child(div().max_w(px(300.)).min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().child(label))
            .child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().whitespace_nowrap().text_xs().text_color(p.text_tertiary).child(detail))
            .when_some(switch, |d, (i, on)| {
                // the setting's own switch, flipped where it is listed
                let me = cx.entity().downgrade();
                // (the click flips the switch and stops there: the row's own click would open the setting as well)
                d.child(div().id(("gs-sw-box", ix)).on_click(|_, _, cx| cx.stop_propagation()).child(crate::settings_view::switch(("gs-sw", ix), p, on, move |_, cx| {
                    let _ = me.update(cx, |this, cx| this.toggle(i, cx));
                })))
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.selected = ix;
                this.run(Act::Open, window, cx);
            }))
            .on_hover(cx.listener(move |this, hovered: &bool, window, cx| {
                // (the preview follows the pointer as it follows the keys)
                if *hovered && this.selected != ix && this.actions.is_none() {
                    this.selected = ix;
                    this.load_meta(window, cx);
                    cx.notify();
                }
            }))
            .into_any_element()
    }

    fn preview(&self, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let pane = v_flex().w(px(PREVIEW_W)).flex_shrink_0().p_4().gap_2().border_l_1().border_color(p.divider);
        let Some(hit) = self.selected_hit() else {
            return pane.child(div().text_sm().text_color(p.text_secondary).child(t!("Seçili bir sonuç yok"))).into_any_element();
        };
        let (icon, label, detail) = self.hit_view(&hit);
        let about: Option<String> = match &hit {
            Hit::Setting(i) => self.settings[*i].desc.clone(),
            Hit::Path { path, is_dir: false } => self.meta.as_ref().filter(|(m, _)| m == path).map(|(_, t)| t.clone()),
            Hit::Path { is_dir: true, .. } | Hit::Folder(_) => Some(t!("Klasör").to_string()),
            Hit::Tab(i) => Some(if self.tabs[*i].closed { t!("Yeni kapatılan sekme").to_string() } else { t!("Açık sekme").to_string() }),
            Hit::Cmd(_) => Some(t!("Komut").to_string()),
            Hit::Win { .. } => Some(t!("Windows ayarı").to_string()),
            Hit::Go(_) => None,
        };
        let on = self.switch_of(&hit);
        let enter = self.acts_for(&hit)[0];
        let mut pane = pane
            .child(div().size(px(40.)).rounded(theme::RADIUS).bg(p.hover).flex().items_center().justify_center().child(Icon::new(icon).size(px(20.)).text_color(p.accent)))
            .child(div().text_base().font_weight(FontWeight::SEMIBOLD).whitespace_normal().child(label))
            .when(!detail.is_empty(), |d| d.child(div().text_xs().text_color(p.text_secondary).whitespace_normal().child(detail)))
            .when_some(about, |d, a| d.child(div().text_sm().text_color(p.text_secondary).whitespace_normal().child(a)));
        if let (Some(on), Hit::Setting(i)) = (on, &hit) {
            let i = *i;
            let me = cx.entity().downgrade();
            pane = pane.child(h_flex().pt_2().child(crate::settings_view::switch("gs-preview-sw", p, on, move |_, cx| {
                let _ = me.update(cx, |this, cx| this.toggle(i, cx));
            })));
        }
        let key = |k: &'static str, what: &'static str| {
            h_flex()
                .gap_2()
                .text_xs()
                .text_color(p.text_secondary)
                .child(div().px_1().rounded(px(3.)).border_1().border_color(p.border).child(k))
                .child(what)
        };
        pane.child(div().flex_1())
            .child(key(enter.keys(), enter.label(&hit, on)))
            .when(on.is_some(), |d| d.child(key(Act::Toggle.keys(), Act::Toggle.label(&hit, on))))
            .child(key("Ctrl+Enter", t!("Diğer işlemler")))
            .into_any_element()
    }

    fn actions_view(&self, p: &Palette, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (acts, at) = self.actions.clone()?;
        let hit = self.selected_hit()?;
        let on = self.switch_of(&hit);
        let mut list = v_flex().p_1().gap(px(2.)).rounded(theme::RADIUS).bg(p.card_bg).border_1().border_color(p.border).shadow_lg().w(px(260.));
        for (i, a) in acts.into_iter().enumerate() {
            let sel = i == at;
            list = list.child(
                h_flex()
                    .id(("gs-act", i))
                    .h(px(30.))
                    .px_2()
                    .gap_2()
                    .items_center()
                    .rounded(theme::RADIUS_SM)
                    .text_sm()
                    .when(sel, |d| d.bg(p.selection))
                    .when(!sel, |d| d.hover(|s| s.bg(p.hover)))
                    .child(Icon::new(a.icon()).size(px(14.)).text_color(p.text_secondary))
                    .child(div().flex_1().child(a.label(&hit, on)))
                    .child(div().text_xs().text_color(p.text_tertiary).child(a.keys()))
                    .on_click(cx.listener(move |this, _, window, cx| this.run(a, window, cx))),
            );
        }
        Some(div().absolute().right(px(12.)).bottom(px(44.)).child(list).into_any_element())
    }
}

impl Render for GlobalSearch {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = Palette::for_window(window);
        let scope = self.scope_now(cx);
        let mode = cx.global::<crate::settings::Settings>().gsearch_preview;
        let wide = f32::from(window.viewport_size().width) >= WIDE_FROM;
        let with_preview = match mode {
            GsearchPreview::Show => true,
            GsearchPreview::Wide => wide,
            GsearchPreview::Hide => false,
        };
        let card_w = CARD_W + if with_preview { PREVIEW_W } else { 0. };
        // (a window narrower than the card: the card takes the window less a margin)
        let card_w = card_w.min(f32::from(window.viewport_size().width) - 24.).max(320.);

        // the chips' counts: what each scope would list for the query
        let mut counts: Vec<(Scope, usize)> = Vec::new();
        for r in &self.rows {
            if let Row::Head(sec, n) = r {
                let s = sec.scope();
                match counts.iter_mut().find(|c| c.0 == s) {
                    Some(c) => c.1 += n,
                    None => counts.push((s, *n)),
                }
            }
        }

        let mut list = v_flex().id("gs-list").gap(px(2.)).max_h(px(LIST_MAX_H)).overflow_y_scroll().track_scroll(&self.scroll);
        for (ix, r) in self.rows.clone().into_iter().enumerate() {
            list = list.child(match r {
                Row::Head(sec, n) => h_flex()
                    .h(px(HEAD_H))
                    .flex_shrink_0()
                    .px_3()
                    .pt_1()
                    .gap_2()
                    .items_end()
                    .text_xs()
                    .text_color(p.text_tertiary)
                    .child(sec.title())
                    .when(scope == Scope::All && n > usize::from(cx.global::<crate::settings::Settings>().gsearch_per_section), |d| d.child(div().child(format!("· {n}"))))
                    .into_any_element(),
                Row::Hit(_, hit) => self.row_el(ix, &hit, &p, cx),
            });
        }
        let empty = !self.rows.iter().any(|r| matches!(r, Row::Hit(..)));
        let body = h_flex()
            .items_start()
            .min_h(px(200.))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .p_2()
                    .child(div().relative().child(list))
                    .when(empty, |d| {
                        let none = if self.query(cx).trim().is_empty() { t!("Aramak için yazın") } else { t!("Eşleşen bir şey yok") };
                        d.child(div().p_3().text_sm().text_color(p.text_secondary).child(none))
                    }),
            )
            .when(with_preview, |d| d.child(self.preview(&p, cx)));

        let footer = h_flex()
            .h(px(32.))
            .px_3()
            .gap_4()
            .items_center()
            .border_t_1()
            .border_color(p.divider)
            .text_xs()
            .text_color(p.text_tertiary)
            .child(t!("Komutlar için > , ayarlar için @ , bir yol için / yazın"))
            .child(div().flex_1())
            .child(t!("Tab: sonraki bölüm"));

        let card = v_flex()
            .id("global-search")
            .relative()
            .w(px(card_w))
            .rounded(theme::RADIUS)
            .bg(p.card_bg)
            .border_1()
            .border_color(p.border)
            .shadow_lg()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .key_context(crate::actions::GSEARCH_CTX)
            .capture_key_down(cx.listener(|this, ev: &KeyDownEvent, window, cx| this.on_key(ev, window, cx)))
            .on_action(cx.listener(|this, _: &crate::actions::GsNextScope, window, cx| this.next_scope(false, window, cx)))
            .on_action(cx.listener(|this, _: &crate::actions::GsPrevScope, window, cx| this.next_scope(true, window, cx)))

            .child(
                v_flex()
                    .p_2()
                    .gap_2()
                    .border_b_1()
                    .border_color(p.divider)
                    .child(
                        div()
                            .h(px(40.))
                            .px_2()
                            .flex()
                            .items_center()
                            .rounded(theme::RADIUS_SM)
                            .bg(p.hover)
                            .child(crate::text_menu::input(&self.input).appearance(false).prefix(Icon::new(L::Search).size(px(15.)).text_color(p.text_secondary))),
                    )
                    .child(self.chips(scope, &counts, &p, cx)),
            )
            .child(body)
            .child(footer)
            .children(self.actions_view(&p, cx));

        // open: a quick fade and a small rise, Windows' decelerate curve; close: the same run back, quicker and accelerating,
        // so the box leaves the way it came instead of vanishing at once. None when animations are off
        let scrim_at = |t: f32| hsla(0., 0., 0., 0.25 * t);
        let (card, scrim): (AnyElement, AnyElement) = {
            let scrim = div().id("global-search-scrim").absolute().top_0().left_0().size_full();
            let scrim = if self.closing {
                // fading out, the clicks go through to the window: the box is already gone as far as the user is concerned
                scrim
            } else {
                scrim.occlude().on_mouse_down(MouseButton::Left, cx.listener(|_, _, _, cx| cx.emit(GsEvent::Dismiss)))
            };
            if !self.animate {
                (card.into_any_element(), scrim.bg(scrim_at(1.)).into_any_element())
            } else if self.closing {
                let out = || Animation::new(Duration::from_millis(CLOSE_MS)).with_easing(quadratic);
                (
                    card.with_animation("gs-out", out(), |el, t| el.opacity(1. - t).mt(px(8. * t))).into_any_element(),
                    scrim.with_animation("gs-scrim-out", out(), move |el, t| el.bg(scrim_at(1. - t))).into_any_element(),
                )
            } else {
                let open = || Animation::new(Duration::from_millis(180)).with_easing(ease_out_quint());
                (
                    card.with_animation("gs-in", open(), |el, t| el.opacity(t).mt(px(8. * (1. - t)))).into_any_element(),
                    scrim.with_animation("gs-scrim-in", open(), move |el, t| el.bg(scrim_at(t))).into_any_element(),
                )
            }
        };

        div()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .child(scrim)
            .child(h_flex().absolute().top(px(64.)).left_0().w_full().justify_center().child(card))
    }
}

#[cfg(test)]
mod tests {
    // (not `super::*`: gpui's own `test` attribute would come in with it)
    use super::{Act, Hit, Listed, Row, Scope, Section, act_key, here_score, into_rows, parse_query, shows, typed_path};
    use std::path::PathBuf;

    #[test]
    fn a_first_letter_picks_the_scope() {
        assert_eq!(parse_query("> new tab"), (Some(Scope::Commands), "new tab".into()));
        assert_eq!(parse_query("@theme"), (Some(Scope::Settings), "theme".into()));
        assert_eq!(parse_query("  report.pdf "), (None, "report.pdf".into()));
    }

    #[test]
    fn a_path_is_typed_with_a_drive_a_share_or_a_slash() {
        assert_eq!(typed_path(r"C:\Windows"), Some(PathBuf::from(r"C:\Windows")));
        assert_eq!(typed_path("/ D:\\Work"), Some(PathBuf::from("D:\\Work")));
        assert_eq!(typed_path("/"), None);
        assert_eq!(typed_path("report"), None);
    }

    #[test]
    fn tab_goes_round_the_scopes_both_ways() {
        assert_eq!(Scope::All.next(false), Scope::Files);
        assert_eq!(Scope::Tabs.next(false), Scope::All);
        assert_eq!(Scope::All.next(true), Scope::Tabs);
    }

    #[test]
    fn the_open_folders_own_entries_come_before_deeper_ones() {
        let l = |name: &str, depth: usize| Listed { path: PathBuf::from(name), folded: crate::quick_search::fold(name), is_dir: false, depth };
        let words = vec!["report".to_string()];
        assert!(here_score(&l("report.pdf", 0), &words).unwrap() > here_score(&l("report.pdf", 1), &words).unwrap());
        assert!(here_score(&l("notes.txt", 0), &words).is_none());
        let two = vec!["q3".to_string(), "rep".to_string()];
        assert!(here_score(&l("Q3 report.pdf", 0), &two).is_some(), "every word, in any order");
    }

    #[test]
    fn rows_are_grouped_in_section_order_a_few_each() {
        let p = |s: &str| Hit::Path { path: PathBuf::from(s), is_dir: false };
        let hits = vec![(Section::Commands, 5, Hit::Cmd(0)), (Section::Here, 1, p("b")), (Section::Here, 9, p("a")), (Section::Here, 3, p("c"))];
        let rows = into_rows(hits, 2);
        assert_eq!(rows, vec![Row::Head(Section::Here, 3), Row::Hit(Section::Here, p("a")), Row::Hit(Section::Here, p("c")), Row::Head(Section::Commands, 1), Row::Hit(Section::Commands, Hit::Cmd(0))]);
    }

    #[test]
    fn the_action_keys_are_the_ones_the_box_shows() {
        let k = |s: &'static str| gpui_kit::Keystroke::parse(s).unwrap();
        assert_eq!(act_key(&k("ctrl-t")), Some(Act::NewTab));
        assert_eq!(act_key(&k("ctrl-r")), Some(Act::Reveal));
        assert_eq!(act_key(&k("ctrl-shift-c")), Some(Act::CopyPath));
        assert_eq!(act_key(&k("ctrl-shift-s")), Some(Act::Shelf));
        assert_eq!(act_key(&k("alt-enter")), Some(Act::Toggle));
        assert_eq!(act_key(&k("ctrl-c")), None, "Ctrl+C copies the typed text");
        assert_eq!(act_key(&k("t")), None);
    }

    #[test]
    fn a_hidden_scope_lists_only_its_sections() {
        assert!(shows(Scope::All, Section::Windows));
        assert!(shows(Scope::Files, Section::Recent));
        assert!(!shows(Scope::Files, Section::Settings));
        assert!(shows(Scope::Settings, Section::Windows));
    }
}
