//! Presets: named arrangements of folders, splits and window place, as coloured labels in the title bar, the
//! way Chrome shows tab groups.
//! They live in %APPDATA%\localChrome\presets.txt, apart from the session, so another localChrome window
//! that saves its session cannot lose them.

use crate::*;
use std::hash::{DefaultHasher, Hash, Hasher};

#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub name: String,
    /// 0xRRGGBB, one of COLORS
    pub color: u32,
    /// opens when localChrome starts with Windows; at most one has it
    pub boot: bool,
    /// only its window, layout, panels and panes count, see Session::placed
    pub state: Session,
}

/// Command-line word before the name of the preset a new window opens.
pub const ARG: &str = "--preset";
/// Chrome's group colours: blue, red, yellow, green, pink, purple, cyan, orange, grey (0xRRGGBB).
pub const COLORS: [u32; 9] = [0x1A73E8, 0xD93025, 0xF9AB00, 0x1E8E3E, 0xD01884, 0xA142F4, 0x007B83, 0xFA903E, 0x5F6368];

/// The first colour no preset in `list` has, or the next one in turn.
fn next_color(list: &[Preset]) -> u32 {
    COLORS.into_iter().find(|c| !list.iter().any(|p| p.color == *c)).unwrap_or(COLORS[list.len() % COLORS.len()])
}

/// Letters on a label of this colour: dark on the light ones.
pub fn ink(c: u32) -> u32 {
    if (c >> 16) * 299 + ((c >> 8) & 0xFF) * 587 + (c & 0xFF) * 114 > 150_000 { 0x202124 } else { 0xFFFFFF }
}

const HEAD: &str = "explite-presets\t1";

fn to_text(list: &[Preset]) -> String {
    let mut out = format!("{HEAD}\n");
    for p in list {
        out += &format!("preset\t{}\t{}\t#{:06X}\n{}", p.boot as u8, session::clean_name(&p.name), p.color, p.state.place_text());
    }
    out
}

/// None when it is not a presets file. A preset without any tab is dropped.
fn from_text(text: &str) -> Option<Vec<Preset>> {
    let body = text.trim_start_matches('\u{feff}').strip_prefix(HEAD)?;
    let mut list: Vec<Preset> = vec![];
    for chunk in body.split("\npreset\t").skip(1) {
        let (head, rest) = chunk.split_once('\n').unwrap_or((chunk, ""));
        let (boot, name) = head.trim_end_matches('\r').split_once('\t').unwrap_or(("0", head));
        // files from before the colours have none
        let (name, color) = name.split_once("\t#").unwrap_or((name, ""));
        let color = u32::from_str_radix(color, 16).ok().filter(|c| COLORS.contains(c)).unwrap_or_else(|| next_color(&list));
        let Some(state) = Session::from_text(&format!("explite\t1\n{rest}")) else { continue };
        let boot = boot == "1" && !list.iter().any(|p| p.boot);
        list.push(Preset { name: unique(name, list.iter().map(|p| p.name.as_str())), color, boot, state });
    }
    Some(list)
}

/// `name` cleaned, never empty, and with a number when `taken` has it already.
fn unique<'a>(name: &str, taken: impl Iterator<Item = &'a str>) -> String {
    let taken: Vec<&str> = taken.collect();
    let base = Some(session::clean_name(name)).filter(|n| !n.is_empty()).unwrap_or_else(|| "1".into());
    let free = |n: &String| !taken.contains(&n.as_str());
    std::iter::once(base.clone()).chain((2..).map(|k| format!("{base} ({k})"))).find(free).unwrap()
}

/// How many of the buttons this wide fit in `avail`, `gap` apart; when not all do, the "more" button does too.
fn fit(widths: &[i32], gap: i32, more: i32, avail: i32) -> usize {
    let used = |n: usize| widths[..n].iter().map(|w| w + gap).sum::<i32>();
    if used(widths.len()) <= avail {
        return widths.len();
    }
    (0..widths.len()).rev().find(|&n| used(n) + more + gap <= avail).unwrap_or(0)
}

thread_local! {
    static LIST: RefCell<Vec<Preset>> = const { RefCell::new(Vec::new()) };
    /// what the last opened preset replaced
    static BEFORE: RefCell<Option<Session>> = const { RefCell::new(None) };
    /// this window was opened for a preset beside another one
    pub static EXTRA: Cell<bool> = const { Cell::new(false) };
    /// name of the preset last opened or saved here; its label is marked
    static OPEN: RefCell<String> = const { RefCell::new(String::new()) };
    /// the preset last opened in a window of its own, and when
    static LAUNCHED: RefCell<Option<(String, std::time::Instant)>> = const { RefCell::new(None) };
    /// a preset is being put on screen; the shell handles clicks meanwhile
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

fn file() -> Option<PathBuf> {
    Some(session::file()?.with_file_name("presets.txt"))
}

/// Reads the presets again; true when another window changed them.
pub fn load() -> bool {
    // the card points into the list by place
    if !CARD.get().is_invalid() {
        return false;
    }
    let Some(text) = file().and_then(|p| std::fs::read_to_string(p).ok()) else { return false };
    let Some(new) = from_text(&text) else { return false };
    // the open preset got another name in another window
    let old = LIST.with_borrow(|l| (l.len(), l.iter().position(|p| OPEN.with_borrow(|o| *o == p.name))));
    if let (n, Some(i)) = old
        && n == new.len()
        && !new.iter().any(|p| OPEN.with_borrow(|o| *o == p.name))
    {
        OPEN.set(new[i].name.clone());
    }
    let changed = LIST.replace(new);
    let changed = LIST.with_borrow(|l| *l != changed);
    if let Some(main) = app(|a| a.main) {
        mark(main);
    }
    changed
}

/// Name of the preset this window shows, unless it was deleted.
pub fn shown() -> Option<String> {
    let name = OPEN.with_borrow(String::clone);
    LIST.with_borrow(|l| l.iter().any(|p| p.name == name)).then_some(name)
}

/// Window property with key() of the preset a window shows.
const SHOWS: PCWSTR = w!("localChrome.preset");

/// Stands for the preset `name` of this session file; the same in every localChrome process.
fn key(name: &str) -> HANDLE {
    let mut h = DefaultHasher::new();
    (session::file(), name).hash(&mut h);
    HANDLE(((h.finish() as u32 >> 1) | 1) as usize as _)
}

/// Lets other windows see which preset this one shows.
pub fn mark(main: HWND) {
    let name = OPEN.with_borrow(String::clone);
    unsafe {
        if name.is_empty() {
            let _ = RemovePropW(main, SHOWS);
        } else {
            let _ = SetPropW(main, SHOWS, Some(key(&name)));
        }
    }
    retitle();
}

/// The window on the screen, minimized or not, that shows the preset `name`.
fn window_of(name: &str) -> Option<HWND> {
    let mut h = None;
    unsafe {
        loop {
            h = Some(FindWindowExW(None, h, w!("LocalChromeMain"), None).ok().filter(|w| !w.is_invalid())?);
            // one that only waits in the tray counts as closed
            if IsWindowVisible(h?).as_bool() && GetPropW(h?, SHOWS) == key(name) {
                return h;
            }
        }
    }
}

fn save() {
    let write = || -> std::io::Result<()> {
        let path = file().ok_or_else(|| std::io::Error::other("APPDATA not set"))?;
        std::fs::create_dir_all(path.parent().unwrap())?;
        // a file this version cannot read is kept aside, not overwritten
        if std::fs::read_to_string(&path).is_ok_and(|t| from_text(&t).is_none()) {
            std::fs::rename(&path, path.with_extension("bak"))?;
        }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, LIST.with_borrow(|l| to_text(l)))?;
        std::fs::rename(tmp, path)
    };
    if write().is_err() {
        beep();
    }
    changed();
}

fn changed() {
    relayout();
    if let Some(main) = app(|a| a.main) {
        mark(main);
        invalidate(main);
    }
}

/// The preset `name`, now the open one.
pub fn take(name: &str) -> Option<Session> {
    let st = LIST.with_borrow(|l| l.iter().find(|p| p.name == name).map(|p| p.state.clone()))?;
    OPEN.set(name.into());
    Some(st)
}

/// The preset to open when localChrome starts with Windows.
pub fn at_boot() -> Option<Session> {
    take(&LIST.with_borrow(|l| l.iter().find(|p| p.boot).map(|p| p.name.clone()))?)
}

/// How preset `i`'s label looks: its name, its colour, and whether it is the open one.
pub fn look(i: usize) -> Option<(String, u32, bool)> {
    LIST.with_borrow(|l| l.get(i).map(|p| (p.name.clone(), p.color, OPEN.with_borrow(|o| *o == p.name))))
}

pub fn boots(i: usize) -> bool {
    LIST.with_borrow(|l| l.get(i).is_some_and(|p| p.boot))
}

/// The title bar's preset buttons between `left` and `right`.
pub fn bar(main: HWND, left: i32, right: i32) -> Vec<(Cmd, RECT)> {
    let (h, gap, small) = (s(28), s(4), s(28));
    let top = (title_h() - h) / 2;
    let widths: Vec<i32> = unsafe {
        let dc = GetDC(Some(main));
        let w = LIST.with_borrow(|l| l.iter().map(|p| text_width(dc, &p.name).min(s(140)) + s(28)).collect());
        ReleaseDC(Some(main), dc);
        w
    };
    let avail = right - left - small;
    if avail < 0 {
        return vec![];
    }
    let n = fit(&widths, gap, small, avail);
    let mut x = left;
    let mut out = vec![];
    let mut push = |c: Cmd, w: i32| {
        out.push((c, RECT { left: x, top, right: x + w, bottom: top + h }));
        x += w + gap;
    };
    for (i, w) in widths.iter().take(n).enumerate() {
        push(Cmd::Preset(i), *w);
    }
    if n < widths.len() && avail >= small + gap {
        push(Cmd::PresetMore, small);
    }
    push(Cmd::PresetAdd, small);
    out
}

/// Saves the window as it is now under the open folder's name, and opens its card to name and colour it.
pub fn add() {
    close_card();
    load();
    let Some(state) = snapshot() else { return };
    let label = app(|a| a.panes[a.active].tabs[a.panes[a.active].cur].label()).unwrap_or_default();
    let i = LIST.with_borrow_mut(|l| {
        let name = unique(&label, l.iter().map(|p| p.name.as_str()));
        OPEN.set(name.clone());
        l.push(Preset { name, color: next_color(l), boot: false, state });
        l.len() - 1
    });
    save();
    open_card(i);
}

fn rename(i: usize, new: String) {
    LIST.with_borrow_mut(|l| {
        let Some(p) = l.get_mut(i) else { return };
        OPEN.with_borrow_mut(|o| {
            if *o == p.name {
                o.clone_from(&new);
            }
        });
        p.name = new;
    });
}

/// The name in preset `i`'s card changed; an empty one keeps the last letters typed.
pub fn typed(i: usize, name: &str) {
    let name = session::clean_name(name);
    if !name.is_empty() {
        rename(i, name);
        changed();
    }
}

/// Preset `i`'s card closed: its name gets a number if another has the same, and what changed is saved.
pub fn settle(i: usize) {
    let new = LIST.with_borrow(|l| {
        let name = &l.get(i)?.name;
        Some(unique(name, l.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, p)| p.name.as_str())))
    });
    let Some(new) = new else { return };
    rename(i, new);
    let text = LIST.with_borrow(|l| to_text(l));
    if file().and_then(|p| std::fs::read_to_string(p).ok()).is_none_or(|t| t != text) {
        save();
    }
}

/// Gives preset `i` the colour `c`; its card saves it on closing.
pub fn paint_in(i: usize, c: u32) {
    LIST.with_borrow_mut(|l| l.get_mut(i).map(|p| p.color = c));
    changed();
}

/// Puts preset `i` in this window in place of everything open.
fn open(i: usize) {
    let Some((name, st)) = LIST.with_borrow(|l| l.get(i).map(|p| (p.name.clone(), p.state.clone()))) else { return };
    if replace(st) {
        OPEN.set(name);
        changed();
    }
}

/// Opens `st` and remembers what it replaced, so going back once more returns to it.
fn replace(st: Session) -> bool {
    let Some(before) = snapshot() else { return false };
    let ok = apply(st, false);
    if ok {
        BEFORE.set(Some(before));
    }
    ok
}

/// Opens the folders of `st` in this window: beside the open tabs with `keep`, else in their place,
/// together with its splits, panels and window place.
fn apply(st: Session, keep: bool) -> bool {
    if BUSY.replace(true) {
        return false;
    }
    close_card();
    commit_rename(true);
    close_pop();
    let ok = put(if TABS.get() { st } else { st.single() }, keep);
    BUSY.set(false);
    if ok {
        relayout();
        TREE_AT.with_borrow_mut(String::clear);
        refresh_labels();
        rerun_scoped();
        if let Some(main) = app(|a| a.main) {
            unsafe {
                let _ = RedrawWindow(Some(main), None, None, RDW_INVALIDATE | RDW_ERASE | RDW_FRAME | RDW_ALLCHILDREN);
            }
        }
        if let Some((_, eb)) = active_eb() {
            focus_view(&eb);
        }
    } else {
        beep();
    }
    ok
}

fn put(st: Session, keep: bool) -> bool {
    let Some((main, hosts)) = app(|a| (a.main, a.panes.iter().map(|p| p.host).collect::<Vec<_>>())) else { return false };
    // added tabs only go in panes the preset shows
    let panes: Vec<PaneS> = if keep { st.panes.iter().take(st.n).cloned().collect() } else { fill_panes(st.panes.clone()) };
    // the tabs are made first, out of sight, so what is open stays until they are ready
    let mut made: Vec<Vec<Tab>> = vec![];
    for (host, p) in hosts.iter().zip(&panes) {
        let tabs = p.tabs.iter().filter_map(|t| {
            let mut tab = create_tab(*host, &t.path, main).ok()?;
            tab.name = t.name.clone();
            Some(tab)
        });
        made.push(tabs.collect());
    }
    if made.iter().any(Vec::is_empty) {
        made.into_iter().flatten().for_each(destroy_tab);
        return false;
    }
    let old = app(|a| {
        a.tab_drag = None;
        a.tab_drop = None;
        a.pending_select = None;
        let mut old = vec![];
        for ((pane, p), tabs) in a.panes.iter_mut().zip(&panes).zip(made) {
            let from = if keep { pane.tabs.len() } else { 0 };
            pane.cur = from + p.cur.min(tabs.len() - 1);
            if !keep {
                old.append(&mut pane.tabs);
            }
            pane.tabs.extend(tabs);
            pane.strip.clear();
            pane.crumbs.clear();
            pane.hover = None;
        }
        if !keep || a.layout.n < st.n {
            a.layout = Layout::from_parts(st.n, st.rows, &st.cols, st.row);
        }
        a.active = st.active.min(st.n - 1);
        if !keep {
            (a.show_tree, a.tree_w) = (st.tree.0, st.tree.1.max(s(120)));
            (a.show_search, a.search_w) = (st.search.0, st.search.1.max(s(120)));
        }
        old
    });
    old.into_iter().flatten().for_each(destroy_tab);
    if !keep {
        place_window(main, &st);
    }
    true
}

/// Moves the window to where `st` had it. Windows itself pulls one that lies off every screen back in.
fn place_window(main: HWND, st: &Session) {
    let Some((x, y, w, h, max)) = st.window else { return };
    unsafe {
        let mut wp = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
        let _ = GetWindowPlacement(main, &mut wp);
        wp.showCmd = if max { SW_SHOWMAXIMIZED } else { SW_SHOWNORMAL }.0 as u32;
        wp.rcNormalPosition = RECT { left: x, top: y, right: x + w, bottom: y + h };
        let _ = SetWindowPlacement(main, &wp);
    }
}

/// The presets that have no room in the title bar. `edit` opens the chosen one's card.
pub fn more(edit: bool, pt: POINT) {
    let shown = app(|a| a.bar.iter().filter(|b| matches!(b.0, Cmd::Preset(_))).count()).unwrap_or(0);
    let items: Vec<_> =
        LIST.with_borrow(|l| l.iter().enumerate().skip(shown).map(|(i, p)| (i + 1, menu_text(&p.name), false)).collect());
    match popup(&items, pt) {
        0 => {}
        i if edit => open_card(i - 1),
        i => show(i - 1),
    }
}

fn menu_text(name: &str) -> String {
    name.replace('&', "&&")
}

/// Whether action `id` of a card can do something now.
pub fn can(id: usize) -> bool {
    match id {
        2 => TABS.get() || app(|a| a.layout.n < MAX_PANES) == Some(true),
        5 => BEFORE.with_borrow(Option::is_some),
        _ => true,
    }
}

/// Does action `id` of preset `i`'s card, see CARD_ACTS.
pub fn act(i: usize, id: usize) {
    let Some(p) = LIST.with_borrow(|l| l.get(i).cloned()) else { return };
    match id {
        1 => open(i),
        2 => join(p.state),
        3 => {
            if let Some(state) = snapshot() {
                OPEN.set(p.name);
                change(i, |p| p.state = state);
            }
        }
        4 => {
            let on = !p.boot;
            LIST.with_borrow_mut(|l| l.iter_mut().for_each(|p| p.boot = false));
            change(i, |p| p.boot = on);
            if on && !tray::autostart() {
                tray::set_autostart(true);
            }
        }
        5 => undo_open(),
        _ => {
            let ask = tr(T::PresetAsk).replace("{name}", &p.name);
            let Some(main) = app(|a| a.main) else { return };
            let yes = unsafe { MessageBoxW(Some(main), &HSTRING::from(ask), w!("localChrome"), MB_YESNO | MB_ICONQUESTION) };
            if yes == IDYES {
                LIST.with_borrow_mut(|l| drop(l.remove(i)));
                save();
            }
        }
    }
}

/// Opens the folders of `st` beside the open ones: as tabs, or without tabs in more panes as far as they go.
fn join(st: Session) {
    if TABS.get() {
        apply(st, true);
        return;
    }
    let Some((before, n)) = snapshot().map(|s| (s.clone(), s.n)) else { return };
    let (mut to, shown) = (n, st.n);
    for (t, p) in st.single().panes.iter().take(shown).map(|p| &p.tabs[0]).zip(n..MAX_PANES) {
        show_in(p, &t.path, t.name.clone());
        to = p + 1;
    }
    BEFORE.set(Some(before));
    set_layout(to);
    set_active(n);
    refresh_labels();
    if let Some((_, eb)) = active_eb() {
        focus_view(&eb);
    }
}

/// The menu of the "+" button.
pub fn add_menu(pt: POINT) {
    let undo = BEFORE.with_borrow(Option::is_some);
    match popup(&[item(1, tr(T::TipPresetAdd)), item(if undo { 2 } else { 0 }, tr(T::PresetUndo))], pt) {
        1 => add(),
        2 => undo_open(),
        _ => {}
    }
}

fn undo_open() {
    if let Some(st) = BEFORE.take() {
        OPEN.set(String::new());
        replace(st);
        changed();
    }
}

fn change(i: usize, f: impl FnOnce(&mut Preset)) {
    LIST.with_borrow_mut(|l| l.get_mut(i).map(f));
    save();
}

/// Where a new window goes that would open at `at`: a step down and right of each window in the way.
pub fn step_aside(mut at: (i32, i32), taken: &[(i32, i32)]) -> (i32, i32) {
    while taken.iter().any(|t| (t.0 - at.0).abs() < 16 && (t.1 - at.1).abs() < 16) {
        at = (at.0 + 32, at.1 + 32);
    }
    at
}

/// Brings the window that shows preset `i` to the front, or opens one: a second localChrome, like for folders
/// given on the command line.
pub fn show(i: usize) {
    let Some(name) = LIST.with_borrow(|l| l.get(i).map(|p| p.name.clone())) else { return };
    if let Some(w) = window_of(&name) {
        unsafe {
            if IsIconic(w).as_bool() {
                let _ = ShowWindowAsync(w, SW_RESTORE);
            }
            let _ = SetForegroundWindow(w);
        }
        return;
    }
    // a second click before the new window is up
    let now = std::time::Instant::now();
    if LAUNCHED.with_borrow(|l| l.as_ref().is_some_and(|(n, t)| *n == name && now.duration_since(*t).as_secs() < 3)) {
        return;
    }
    LAUNCHED.set(Some((name.clone(), now)));
    let started = std::env::current_exe().and_then(|exe| std::process::Command::new(exe).args([ARG, &name]).spawn());
    if started.is_err() {
        beep();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preset(name: &str, boot: bool, dirs: &[&str]) -> Preset {
        let tab = |p: &&str| TabS { path: (*p).into(), name: None };
        let state = Session {
            window: Some((5, 6, 1200, 800, true)),
            n: 3,
            cols: vec![0.25, 0.75],
            search: (true, 333),
            active: 2,
            panes: vec![PaneS { cur: 0, tabs: dirs.iter().map(tab).collect() }],
            ..default_session()
        };
        Preset { name: name.into(), color: COLORS[1], boot, state }
    }

    #[test]
    fn new_windows_do_not_cover_open_ones() {
        assert_eq!(step_aside((60, 60), &[]), (60, 60));
        assert_eq!(step_aside((60, 60), &[(92, 92), (60, 60), (500, 60)]), (124, 124));
    }

    #[test]
    fn presets_round_trip() {
        let list = vec![preset("여행", false, &["D:\\1 자료", "\\\\srv\\x"]), preset("사진", true, &["C:\\"])];
        assert_eq!(from_text(&to_text(&list)), Some(list));
        assert_eq!(from_text(&to_text(&[])), Some(vec![]));
    }

    #[test]
    fn presets_from_before_the_colours_get_one_each() {
        let old = "explite-presets\t1\npreset\t0\ta\npane\t0\ngroup\t1\t#1A73E8\t0\tG\ntab\tC:\\\t\t1\npreset\t1\tb\npane\t0\ntab\tD:\\\t\t\n";
        let list = from_text(old).unwrap();
        assert_eq!(list.iter().map(|p| (p.name.as_str(), p.color)).collect::<Vec<_>>(), [("a", COLORS[0]), ("b", COLORS[1])]);
        assert_eq!(list[0].state.panes[0].tabs, [TabS { path: "C:\\".into(), name: None }]);
    }

    #[test]
    fn a_damaged_file_keeps_what_is_whole() {
        assert_eq!(from_text(""), None);
        assert_eq!(from_text("explite\t1\n"), None, "a session is not a presets file");
        let good = to_text(&[preset("a", true, &["C:\\"])]);
        // no tabs, then a second boot preset with a name already used
        let text = format!("{good}preset\t0\tempty\nlayout\t2\npreset\t1\ta\npane\t0\ntab\tD:\\\t\t\n");
        let list = from_text(&text).unwrap();
        assert_eq!(list.iter().map(|p| (p.name.as_str(), p.boot)).collect::<Vec<_>>(), [("a", true), ("a (2)", false)]);
    }

    #[test]
    fn names_are_unique_and_never_empty() {
        assert_eq!(unique(" a\tb ", ["x"].into_iter()), "a b");
        assert_eq!(unique("x", ["x", "x (2)"].into_iter()), "x (3)");
        assert_eq!(unique("  ", ["1"].into_iter()), "1 (2)");
    }

    #[test]
    fn buttons_give_way_to_the_more_button() {
        assert_eq!(fit(&[50, 50, 50], 4, 28, 162), 3);
        assert_eq!(fit(&[50, 50, 50], 4, 28, 161), 2);
        assert_eq!(fit(&[50, 50, 50], 4, 28, 139), 1);
        assert_eq!(fit(&[50, 50, 50], 4, 28, 10), 0);
        assert_eq!(fit(&[], 4, 28, 0), 0);
    }

    #[test]
    fn a_preset_changes_the_place_and_not_the_settings() {
        let mine = Session { theme: "Monokai".into(), lang: "ja".into(), crumbs: false, ..default_session() };
        let p = preset("a", false, &["C:\\x"]).state;
        let s = mine.clone().placed(p.clone());
        assert_eq!((s.theme.as_str(), s.lang.as_str(), s.crumbs), ("Monokai", "ja", false));
        assert_eq!((s.n, s.active, s.window, &s.panes), (3, 2, p.window, &p.panes));
    }
}
