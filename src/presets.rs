//! Presets: named arrangements of tabs, groups, splits and window place, as buttons in the title bar.
//! They live in %APPDATA%\localChrome\presets.txt, apart from the session, so another localChrome window
//! that saves its session cannot lose them.

use crate::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Preset {
    pub name: String,
    /// opens when localChrome starts with Windows; at most one has it
    pub boot: bool,
    /// only its window, layout, panels and panes count, see Session::placed
    pub state: Session,
}

/// Command-line word before the name of the preset a new window opens.
pub const ARG: &str = "--preset";
const HEAD: &str = "explite-presets\t1";

fn to_text(list: &[Preset]) -> String {
    let mut out = format!("{HEAD}\n");
    for p in list {
        out += &format!("preset\t{}\t{}\n{}", p.boot as u8, session::clean_name(&p.name), p.state.place_text());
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
        let Some(state) = Session::from_text(&format!("explite\t1\n{rest}")) else { continue };
        let boot = boot == "1" && !list.iter().any(|p| p.boot);
        list.push(Preset { name: unique(name, list.iter().map(|p| p.name.as_str())), boot, state });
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
    /// the name being typed: (preset, edit box)
    static NAMING: Cell<Option<(usize, HWND)>> = const { Cell::new(None) };
    /// a preset is being put on screen; the shell handles clicks meanwhile
    static BUSY: Cell<bool> = const { Cell::new(false) };
}

fn file() -> Option<PathBuf> {
    Some(session::file()?.with_file_name("presets.txt"))
}

/// Reads the presets again; true when another window changed them.
pub fn load() -> bool {
    // a name box points into the list by place
    if NAMING.get().is_some() {
        return false;
    }
    let Some(text) = file().and_then(|p| std::fs::read_to_string(p).ok()) else { return false };
    let Some(new) = from_text(&text) else { return false };
    LIST.with_borrow_mut(|l| {
        let changed = *l != new;
        *l = new;
        changed
    })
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

fn beep() {
    unsafe {
        MessageBeep(MB_ICONWARNING).ok();
    }
}

fn changed() {
    relayout();
    if let Some(main) = app(|a| a.main) {
        invalidate(main);
    }
}

pub fn by_name(name: &str) -> Option<Session> {
    LIST.with_borrow(|l| l.iter().find(|p| p.name == name).map(|p| p.state.clone()))
}

/// The preset to open when localChrome starts with Windows.
pub fn at_boot() -> Option<Session> {
    LIST.with_borrow(|l| l.iter().find(|p| p.boot).map(|p| p.state.clone()))
}

/// Window text of preset `i`'s button.
pub fn name(i: usize) -> String {
    LIST.with_borrow(|l| l.get(i).map(|p| p.name.clone()).unwrap_or_default())
}

/// The title bar's preset buttons between `left` and `right`.
pub fn bar(main: HWND, left: i32, right: i32) -> Vec<(Cmd, RECT)> {
    let (h, gap, small) = (s(28), s(4), s(28));
    let top = (title_h() - h) / 2;
    let widths: Vec<i32> = unsafe {
        let dc = GetDC(Some(main));
        let w = LIST.with_borrow(|l| l.iter().map(|p| text_width(dc, &p.name).min(s(140)) + s(20)).collect());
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

/// Saves the window as it is now under the open folder's name, and lets the user type another.
pub fn add() {
    end_naming(true);
    load();
    let Some(state) = snapshot() else { return };
    let label = app(|a| a.panes[a.active].tabs[a.panes[a.active].cur].label()).unwrap_or_default();
    let i = LIST.with_borrow_mut(|l| {
        let name = unique(&label, l.iter().map(|p| p.name.as_str()));
        l.push(Preset { name, boot: false, state });
        l.len() - 1
    });
    save();
    start_naming(i);
}

fn start_naming(i: usize) {
    end_naming(true);
    let Some((main, bar)) = app(|a| (a.main, a.bar.clone())) else { return };
    let at = |c: Cmd| bar.iter().find(|b| b.0 == c).map(|b| b.1);
    let Some(r) = at(Cmd::Preset(i)).or_else(|| at(Cmd::PresetMore)).or_else(|| at(Cmd::PresetAdd)) else { return };
    let edit = child(w!("EDIT"), &name(i), WS_BORDER | WINDOW_STYLE(ES_AUTOHSCROLL as u32), main, 0);
    unsafe {
        let h = s(24);
        let y = (r.top + r.bottom - h) / 2;
        let _ = SetWindowPos(edit, Some(HWND_TOP), r.left, y, (r.right - r.left).max(s(140)), h, SWP_SHOWWINDOW);
        let _ = SetFocus(Some(edit));
    }
    send(edit, EM_SETSEL, 0, -1);
    NAMING.set(Some((i, edit)));
}

/// The box a preset's name is being typed in.
pub fn naming() -> Option<HWND> {
    NAMING.get().map(|n| n.1)
}

/// Ends typing a preset's name; an empty name keeps the old one.
pub fn end_naming(keep: bool) {
    let Some((i, edit)) = NAMING.take() else { return };
    let typed = session::clean_name(&get_text(edit));
    unsafe {
        let _ = DestroyWindow(edit);
    }
    if keep && !typed.is_empty() && typed != name(i) {
        LIST.with_borrow_mut(|l| {
            let new = unique(&typed, l.iter().enumerate().filter(|(k, _)| *k != i).map(|(_, p)| p.name.as_str()));
            if let Some(p) = l.get_mut(i) {
                p.name = new;
            }
        });
        save();
    }
    changed();
    if let Some((_, eb)) = active_eb() {
        focus_view(&eb);
    }
}

/// Puts preset `i` in this window in place of everything open.
pub fn open(i: usize) {
    if let Some(st) = LIST.with_borrow(|l| l.get(i).map(|p| p.state.clone())) {
        replace(st);
    }
}

/// Opens `st` and remembers what it replaced, so going back once more returns to it.
fn replace(st: Session) {
    let Some(before) = snapshot() else { return };
    if apply(st, false) {
        BEFORE.set(Some(before));
    }
}

/// Opens the folders of `st` in this window: beside the open tabs with `keep`, else in their place,
/// together with its splits, panels and window place.
fn apply(st: Session, keep: bool) -> bool {
    if BUSY.replace(true) {
        return false;
    }
    end_naming(true);
    commit_rename(true);
    close_card();
    close_pop();
    let ok = put(st, keep);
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
    let Some((main, hosts, base)) = app(|a| {
        let base = a.panes.iter().flat_map(|p| &p.groups).map(|g| g.id).max().unwrap_or(0);
        (a.main, a.panes.iter().map(|p| p.host).collect::<Vec<_>>(), if keep { base } else { 0 })
    }) else {
        return false;
    };
    // added tabs only go in panes the preset shows
    let panes: Vec<PaneS> = if keep { st.panes.iter().take(st.n).cloned().collect() } else { fill_panes(st.panes.clone()) };
    // the tabs are made first, out of sight, so what is open stays until they are ready
    let mut made: Vec<Vec<Tab>> = vec![];
    for (host, p) in hosts.iter().zip(&panes) {
        let tabs = p.tabs.iter().filter_map(|t| {
            let mut tab = create_tab(*host, &t.path, main).ok()?;
            tab.name = t.name.clone();
            tab.group = t.group.map(|g| g + base);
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
        a.fold_anim = None;
        a.pending_select = None;
        let mut old = vec![];
        for ((pane, p), tabs) in a.panes.iter_mut().zip(&panes).zip(made) {
            let from = if keep { pane.tabs.len() } else { 0 };
            pane.cur = from + p.cur.min(tabs.len() - 1);
            if !keep {
                old.append(&mut pane.tabs);
                pane.groups.clear();
            }
            pane.tabs.extend(tabs);
            pane.groups.extend(p.groups.iter().map(|g| Group { id: g.id + base, ..g.clone() }));
            pane.tidy();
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

/// The presets that have no room in the title bar. `edit` opens the chosen one's own menu.
pub fn more(edit: bool, pt: POINT) {
    let shown = app(|a| a.bar.iter().filter(|b| matches!(b.0, Cmd::Preset(_))).count()).unwrap_or(0);
    let items: Vec<_> =
        LIST.with_borrow(|l| l.iter().enumerate().skip(shown).map(|(i, p)| (i + 1, menu_text(&p.name), false)).collect());
    match popup(&items, pt) {
        0 => {}
        i if edit => menu(i - 1, pt),
        i => open(i - 1),
    }
}

fn menu_text(name: &str) -> String {
    name.replace('&', "&&")
}

/// The menu of preset `i`.
pub fn menu(i: usize, pt: POINT) {
    let Some(p) = LIST.with_borrow(|l| l.get(i).cloned()) else { return };
    let undo = BEFORE.with_borrow(Option::is_some);
    let items = [
        item(1, tr(T::PresetOpen)),
        item(2, tr(T::PresetWindow)),
        item(3, tr(T::PresetJoin)),
        item(0, ""),
        item(4, tr(T::PresetSave)),
        item(5, tr(T::PresetRename)),
        (6, tr(T::PresetBoot).into(), p.boot),
        item(7, tr(T::PresetDelete)),
        item(0, ""),
        item(if undo { 8 } else { 0 }, tr(T::PresetUndo)),
    ];
    match popup(&items, pt) {
        1 => replace(p.state),
        2 => new_window(&p.name),
        3 => {
            apply(p.state, true);
        }
        4 => {
            if let Some(state) = snapshot() {
                change(i, |p| p.state = state);
            }
        }
        5 => start_naming(i),
        6 => {
            let on = !p.boot;
            LIST.with_borrow_mut(|l| l.iter_mut().for_each(|p| p.boot = false));
            change(i, |p| p.boot = on);
            if on && !tray::autostart() {
                tray::set_autostart(true);
            }
        }
        7 => {
            let ask = tr(T::PresetAsk).replace("{name}", &p.name);
            let Some(main) = app(|a| a.main) else { return };
            let yes = unsafe { MessageBoxW(Some(main), &HSTRING::from(ask), w!("localChrome"), MB_YESNO | MB_ICONQUESTION) };
            if yes == IDYES {
                LIST.with_borrow_mut(|l| drop(l.remove(i)));
                save();
            }
        }
        8 => undo_open(),
        _ => {}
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
        replace(st);
    }
}

fn change(i: usize, f: impl FnOnce(&mut Preset)) {
    LIST.with_borrow_mut(|l| l.get_mut(i).map(f));
    save();
}

/// A window of its own for the preset, in a second localChrome, like folders given on the command line.
fn new_window(name: &str) {
    let started = std::env::current_exe().and_then(|exe| std::process::Command::new(exe).args([ARG, name]).spawn());
    if started.is_err() {
        beep();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preset(name: &str, boot: bool, dirs: &[&str]) -> Preset {
        let tab = |p: &&str| TabS { path: (*p).into(), name: None, group: Some(2) };
        let groups = vec![Group { id: 2, name: "과제".into(), color: 0x1A73E8, folded: false }];
        let state = Session {
            window: Some((5, 6, 1200, 800, true)),
            n: 3,
            cols: vec![0.25, 0.75],
            search: (true, 333),
            active: 2,
            panes: vec![PaneS { cur: 0, tabs: dirs.iter().map(tab).collect(), groups }],
            ..default_session()
        };
        Preset { name: name.into(), boot, state }
    }

    #[test]
    fn presets_round_trip() {
        let list = vec![preset("여행", false, &["D:\\1 자료", "\\\\srv\\x"]), preset("사진", true, &["C:\\"])];
        assert_eq!(from_text(&to_text(&list)), Some(list));
        assert_eq!(from_text(&to_text(&[])), Some(vec![]));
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
