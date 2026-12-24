//! Session file: a tab-separated text file under %APPDATA%\localChrome.
//! Windows paths cannot hold tabs or newlines, and tab names are stripped of them.

use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct TabS {
    pub path: String,
    pub name: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PaneS {
    pub cur: usize,
    pub tabs: Vec<TabS>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    /// Normal (restored) window rect and whether it was maximized.
    pub window: Option<(i32, i32, i32, i32, bool)>,
    pub n: usize,
    pub cols: Vec<f32>,
    pub row: f32,
    /// 2 when panes sit in two rows; 0 means the usual rows for `n`
    pub rows: usize,
    pub tree: (bool, i32),
    pub search: (bool, i32),
    pub active: usize,
    pub theme: String,
    /// screen language code (i18n::LANGS); empty means the Windows language
    pub lang: String,
    /// Index the registered network and cloud folders, listed in `net_dirs`.
    pub net: bool,
    pub net_dirs: Vec<String>,
    /// Search filter: folders, checked filter keys, extensions the user added.
    pub filter: (bool, Vec<String>, Vec<String>),
    /// The first-run tour was finished or skipped.
    pub intro: bool,
    /// play the window's motions (Windows' own animation setting can still turn them off)
    pub motion: bool,
    /// tabs and preset labels with round corners
    pub round: bool,
    /// the address row shows each folder of the path as a button
    pub crumbs: bool,
    /// a pane can hold several tabs
    pub tabs: bool,
    /// closing the window keeps localChrome in the tray
    pub tray: bool,
    /// the note that the closed window stays in the tray was shown
    pub tray_told: bool,
    /// search box toggles: match case, whole word, regex, only under the pane's folder
    pub opts: [bool; 4],
    /// every action's keys: (action code, key, key), see keys::save
    pub keys: Vec<(String, u32, u32)>,
    pub panes: Vec<PaneS>,
}

pub fn clean_name(s: &str) -> String {
    s.replace(['\t', '\r', '\n'], " ").trim().to_string()
}

impl Session {
    pub fn to_text(&self) -> String {
        let mut out = String::from("explite\t1\n");
        out += &format!("theme\t{}\n", clean_name(&self.theme));
        out += &format!("lang\t{}\n", clean_name(&self.lang));
        out += &format!("net\t{}\n", self.net as u8);
        for d in &self.net_dirs {
            out += &format!("netdir\t{}\n", clean_name(d));
        }
        let (folder, on, custom) = &self.filter;
        let list = |v: &Vec<String>| v.iter().map(|x| clean_name(x).replace(',', "")).collect::<Vec<_>>().join(",");
        out += &format!("filter\t{}\t{}\t{}\n", *folder as u8, list(on), list(custom));
        out += &format!("intro\t{}\n", self.intro as u8);
        out += &format!("motion\t{}\n", self.motion as u8);
        out += &format!("round\t{}\n", self.round as u8);
        out += &format!("crumbs\t{}\n", self.crumbs as u8);
        out += &format!("tabs\t{}\n", self.tabs as u8);
        out += &format!("tray\t{}\t{}\n", self.tray as u8, self.tray_told as u8);
        out += &format!("searchopt\t{}\n", self.opts.map(|b| if b { '1' } else { '0' }).iter().collect::<String>());
        for (code, a, b) in &self.keys {
            out += &format!("key\t{}\t{a}\t{b}\n", clean_name(code));
        }
        out + &self.place_text()
    }

    /// The lines for what is open and where: window, splits, panels and tabs, without the settings.
    pub fn place_text(&self) -> String {
        let mut out = String::new();
        if let Some((x, y, w, h, max)) = self.window {
            out += &format!("window\t{x}\t{y}\t{w}\t{h}\t{}\n", max as u8);
        }
        let cols: Vec<String> = self.cols.iter().map(|c| format!("{c:.4}")).collect();
        out += &format!("layout\t{}\t{:.4}\t{}\t{}\n", self.n, self.row, cols.join(","), self.rows);
        out += &format!("tree\t{}\t{}\n", self.tree.0 as u8, self.tree.1);
        out += &format!("search\t{}\t{}\n", self.search.0 as u8, self.search.1);
        out += &format!("active\t{}\n", self.active);
        for p in &self.panes {
            out += &format!("pane\t{}\n", p.cur);
            for t in &p.tabs {
                let name = t.name.as_deref().map(clean_name).unwrap_or_default();
                out += &format!("tab\t{}\t{}\n", t.path, name);
            }
        }
        out
    }

    /// These settings with what `at` has open, where `at` has it.
    pub fn placed(self, at: Session) -> Session {
        let Session { window, n, cols, row, rows, tree, search, active, panes, .. } = at;
        Session { window, n, cols, row, rows, tree, search, active, panes, ..self }
    }

    /// Only the open tab of each pane.
    pub fn single(mut self) -> Session {
        for p in &mut self.panes {
            p.tabs = vec![p.tabs.swap_remove(p.cur)];
            p.cur = 0;
        }
        self
    }

    /// Returns None for a missing header; unknown or malformed lines are skipped.
    pub fn from_text(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if !lines.next()?.starts_with("explite\t1") {
            return None;
        }
        let mut s = Session {
            window: None,
            n: 2,
            cols: vec![],
            row: 0.5,
            rows: 0,
            tree: (true, 240),
            search: (false, 320),
            active: 0,
            theme: String::new(),
            lang: String::new(),
            net: true,
            net_dirs: vec![],
            filter: (false, vec![], vec![]),
            intro: false,
            motion: true,
            round: true,
            crumbs: true,
            tabs: false,
            tray: true,
            tray_told: false,
            opts: [false; 4],
            keys: vec![],
            panes: vec![],
        };
        let flag = |v: Option<&str>| v == Some("1");
        let num = |v: Option<&str>, d: i32| v.and_then(|x| x.parse().ok()).unwrap_or(d);
        for line in lines {
            let mut f = line.split('\t');
            match f.next() {
                Some("window") => {
                    let v: Vec<i32> = f.by_ref().take(4).filter_map(|x| x.parse().ok()).collect();
                    if let [x, y, w, h] = v[..] {
                        s.window = Some((x, y, w, h, flag(f.next())));
                    }
                }
                Some("layout") => {
                    s.n = num(f.next(), 2).clamp(1, 4) as usize;
                    s.row = f.next().and_then(|x| x.parse().ok()).unwrap_or(0.5);
                    s.cols = f
                        .next()
                        .unwrap_or("")
                        .split(',')
                        .filter_map(|x| x.parse().ok())
                        .collect();
                    s.rows = num(f.next(), 0).max(0) as usize;
                }
                Some("tree") => s.tree = (flag(f.next()), num(f.next(), 240)),
                Some("search") => s.search = (flag(f.next()), num(f.next(), 320)),
                Some("active") => s.active = num(f.next(), 0).max(0) as usize,
                Some("theme") => s.theme = f.next().unwrap_or("").to_string(),
                Some("lang") => s.lang = f.next().unwrap_or("").to_string(),
                Some("net") => s.net = flag(f.next()),
                Some("netdir") => s.net_dirs.extend(f.next().filter(|d| !d.is_empty()).map(String::from)),
                Some("filter") => {
                    let folder = flag(f.next());
                    let mut list = || f.next().unwrap_or("").split(',').filter(|x| !x.is_empty()).map(String::from).collect();
                    let (on, custom) = (list(), list());
                    s.filter = (folder, on, custom);
                }
                Some("intro") => s.intro = flag(f.next()),
                Some("motion") => s.motion = flag(f.next()),
                Some("round") => s.round = flag(f.next()),
                Some("crumbs") => s.crumbs = flag(f.next()),
                Some("tabs") => s.tabs = flag(f.next()),
                Some("tray") => (s.tray, s.tray_told) = (flag(f.next()), flag(f.next())),
                Some("searchopt") => {
                    let v: Vec<bool> = f.next().unwrap_or("").chars().map(|c| c == '1').collect();
                    for (o, b) in s.opts.iter_mut().zip(v) {
                        *o = b;
                    }
                }
                Some("key") => {
                    let code = f.next().unwrap_or("").to_string();
                    let mut k = || f.next().and_then(|x| x.parse().ok()).unwrap_or(0u32);
                    let (a, b) = (k(), k());
                    s.keys.push((code, a, b));
                }
                Some("pane") => s.panes.push(PaneS { cur: num(f.next(), 0).max(0) as usize, tabs: vec![] }),
                Some("tab") => {
                    let (Some(path), Some(p)) = (f.next(), s.panes.last_mut()) else { continue };
                    let name = f.next().filter(|n| !n.is_empty()).map(str::to_string);
                    if !path.is_empty() {
                        p.tabs.push(TabS { path: path.into(), name });
                    }
                }
                _ => {}
            }
        }
        s.panes.retain(|p| !p.tabs.is_empty());
        for p in &mut s.panes {
            p.cur = p.cur.min(p.tabs.len() - 1);
        }
        (!s.panes.is_empty()).then_some(s)
    }
}

pub fn file() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("APPDATA")?).join("localChrome").join("session.txt"))
}

/// localChrome began as explite. On the first start its settings are copied over; explite's own stay as they are.
pub fn import() {
    let Some(new) = file().and_then(|f| Some(f.parent()?.to_path_buf())) else { return };
    adopt(&new.with_file_name("explite"), &new);
}

fn adopt(old: &Path, new: &Path) {
    if new.exists() || !old.join("session.txt").exists() || std::fs::create_dir_all(new).is_err() {
        return;
    }
    let _ = std::fs::copy(old.join("session.txt"), new.join("session.txt"));
    if let Ok(p) = std::fs::read_to_string(old.join("presets.txt")) {
        // starting with Windows is registered per program, so no preset is marked for it yet
        let _ = std::fs::write(new.join("presets.txt"), p.replace("\npreset\t1\t", "\npreset\t0\t"));
    }
}

/// Tabs are off unless the user turns them on. A session from before that may have several in a pane, which will
/// not show, so its file is kept once as session-tabs.txt.
pub fn keep_tabs() {
    let (Some(f), Some(s)) = (file(), load()) else { return };
    let kept = f.with_file_name("session-tabs.txt");
    if !s.tabs && s.panes.iter().any(|p| p.tabs.len() > 1) && !kept.exists() {
        let _ = std::fs::copy(f, kept);
    }
}

pub fn load() -> Option<Session> {
    Session::from_text(&std::fs::read_to_string(file()?).ok()?)
}

/// Writes to a temp file first so a crash mid-write cannot leave a half-written session.
pub fn save(s: &Session) -> std::io::Result<()> {
    let path = file().ok_or_else(|| std::io::Error::other("APPDATA not set"))?;
    std::fs::create_dir_all(path.parent().unwrap())?;
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, s.to_text())?;
    std::fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Session {
        Session {
            window: Some((10, 20, 1400, 850, true)),
            n: 3,
            cols: vec![0.3333, 0.6667],
            row: 0.5,
            rows: 2,
            tree: (true, 260),
            search: (false, 320),
            active: 1,
            theme: "Dark Modern".into(),
            lang: "ja".into(),
            net: false,
            net_dirs: vec!["Z:\\과제".into(), "\\\\srv\\share".into()],
            filter: (true, vec!["pdf".into(), "dwg".into()], vec!["dwg".into()]),
            intro: true,
            motion: false,
            round: false,
            crumbs: false,
            tabs: true,
            tray: false,
            tray_told: true,
            opts: [true, false, true, false],
            keys: vec![("closetab".into(), 0x20057, 0)],
            panes: vec![
                PaneS {
                    cur: 1,
                    tabs: vec![
                        TabS { path: "C:\\Users".into(), name: None },
                        TabS { path: "\\\\wsl.localhost\\Ubuntu-24.04\\home".into(), name: Some("리눅스 홈".into()) },
                        TabS { path: "C:\\".into(), name: None },
                    ],
                },
                PaneS {
                    cur: 0,
                    tabs: vec![
                        TabS { path: "::{20D04FE0-3AEA-1069-A2D8-08002B30309D}".into(), name: None },
                        TabS { path: "D:\\".into(), name: None },
                    ],
                },
            ],
        }
    }

    #[test]
    fn explite_settings_are_copied_once() {
        let root = std::env::temp_dir().join(format!("localChrome-adopt-{}", std::process::id()));
        let (old, new) = (root.join("explite"), root.join("localChrome"));
        std::fs::create_dir_all(&old).unwrap();
        adopt(&old, &new);
        assert!(!new.exists(), "nothing to copy");
        std::fs::write(old.join("session.txt"), "a").unwrap();
        std::fs::write(old.join("presets.txt"), "explite-presets\t1\npreset\t1\tx\n").unwrap();
        adopt(&old, &new);
        assert_eq!(std::fs::read_to_string(new.join("presets.txt")).unwrap(), "explite-presets\t1\npreset\t0\tx\n");
        std::fs::write(old.join("session.txt"), "b").unwrap();
        adopt(&old, &new);
        assert_eq!(std::fs::read_to_string(new.join("session.txt")).unwrap(), "a", "kept after the first start");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn round_trip() {
        let s = sample();
        assert_eq!(Session::from_text(&s.to_text()), Some(s));
    }

    #[test]
    fn tab_in_name_cannot_break_the_format() {
        let mut s = sample();
        s.panes[0].tabs[0].name = Some("a\tb\nc".into());
        let back = Session::from_text(&s.to_text()).unwrap();
        assert_eq!(back.panes[0].tabs[0].name.as_deref(), Some("a b c"));
        assert_eq!(back.panes[0].tabs.len(), 3);
    }

    #[test]
    fn garbage_is_rejected_or_tolerated() {
        assert!(Session::from_text("").is_none());
        assert!(Session::from_text("hello\nworld").is_none());
        let s = Session::from_text("explite\t1\npane\t9\ntab\tC:\\\t\nlayout\tx\n").unwrap();
        assert_eq!(s.panes[0].cur, 0);
        assert_eq!(s.n, 2);
        assert!(s.tray, "a session from before the tray keeps the default");
        let s = Session::from_text("explite\t1\ntray\t1\npane\t0\ntab\tC:\\\n").unwrap();
        assert!(s.tray && !s.tray_told, "a session from before the note shows it once");
    }

    #[test]
    fn one_folder_per_pane_without_tabs() {
        let s = sample().single();
        assert_eq!(s.panes.iter().map(|p| (p.cur, p.tabs.len())).collect::<Vec<_>>(), [(0, 1), (0, 1)]);
        assert_eq!(s.panes[0].tabs[0].path, "\\\\wsl.localhost\\Ubuntu-24.04\\home");
        assert!(!Session::from_text("explite\t1\npane\t0\ntab\tC:\\\n").unwrap().tabs, "tabs are off until turned on");
    }
}
