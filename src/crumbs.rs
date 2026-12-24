//! The folders a path runs through: the address row's buttons, and the panes of a cascade.

/// Each folder on the way to `path`, top first: (label, full path). Empty for This PC and other
/// folders that have no path of their own.
pub fn parts(path: &str) -> Vec<(String, String)> {
    // the "\\?\" and "::{…}" forms are not made of plain folder names
    if path.starts_with("::") || path.starts_with("\\\\?\\") {
        return vec![];
    }
    let (mut at, rest) = match path.strip_prefix("\\\\") {
        Some(r) => (String::from("\\\\"), r),
        None => (String::new(), path),
    };
    let mut v: Vec<(String, String)> = Vec::new();
    for name in rest.split('\\').filter(|n| !n.is_empty()) {
        if v.is_empty() {
            at += name;
            // "D:" alone would mean the drive's current folder; a server keeps its backslashes
            let (label, full) = if name.ends_with(':') { (name.into(), format!("{at}\\")) } else { (at.clone(), at.clone()) };
            v.push((label, full));
        } else {
            at = format!("{at}\\{name}");
            v.push((name.into(), at.clone()));
        }
    }
    v
}

/// The last `n` folders on the way to `path`, top first and `path` itself last; fewer when it is not that deep.
pub fn cascade(path: &str, n: usize) -> Vec<String> {
    let v = parts(path);
    if v.is_empty() && !path.is_empty() {
        return vec![path.into()];
    }
    let skip = v.len().saturating_sub(n);
    v.into_iter().skip(skip).map(|x| x.1).collect()
}

/// The first button to show when buttons this wide, `sep` apart, go into `avail`: 0 when all fit, else
/// the leading ones give way to a "…" button of width `dots`. The last one always shows.
pub fn first_shown(widths: &[i32], sep: i32, dots: i32, avail: i32) -> usize {
    let total = |w: &[i32]| w.iter().sum::<i32>() + sep * (w.len() as i32 - 1).max(0);
    if total(widths) <= avail {
        return 0;
    }
    (1..widths.len()).find(|&i| dots + sep + total(&widths[i..]) <= avail).unwrap_or(widths.len().saturating_sub(1))
}

/// Whether two paths name the same folder, as far as their text tells.
pub fn same(a: &str, b: &str) -> bool {
    a.trim_end_matches('\\').to_lowercase() == b.trim_end_matches('\\').to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fulls(p: &str) -> Vec<String> {
        parts(p).into_iter().map(|x| x.1).collect()
    }

    #[test]
    fn a_path_becomes_its_folders() {
        let v = parts("D:\\문서 모음\\1 자료\\a.b");
        assert_eq!(v.iter().map(|x| x.0.as_str()).collect::<Vec<_>>(), ["D:", "문서 모음", "1 자료", "a.b"]);
        assert_eq!(v[0].1, "D:\\");
        assert_eq!(v[1].1, "D:\\문서 모음");
        assert_eq!(v[3].1, "D:\\문서 모음\\1 자료\\a.b");
        assert_eq!(fulls("C:\\"), ["C:\\"]);
    }

    #[test]
    fn servers_and_virtual_folders() {
        assert_eq!(fulls("\\\\srv\\share\\x"), ["\\\\srv", "\\\\srv\\share", "\\\\srv\\share\\x"]);
        assert_eq!(fulls("\\\\wsl.localhost"), ["\\\\wsl.localhost"]);
        assert!(parts("::{20D04FE0-3AEA-1069-A2D8-08002B30309D}").is_empty());
        assert!(parts("").is_empty());
    }

    #[test]
    fn a_cascade_ends_at_the_folder() {
        let p = "D:\\00 work\\localChrome\\localChrome-main";
        assert_eq!(cascade(p, 3), ["D:\\00 work", "D:\\00 work\\localChrome", p]);
        assert_eq!(cascade(p, 1), [p]);
        assert_eq!(cascade("D:\\a", 4), ["D:\\", "D:\\a"], "only as many as there are");
        assert_eq!(cascade("::{x}", 3), ["::{x}"]);
        assert!(cascade("", 3).is_empty());
    }

    #[test]
    fn narrow_rows_fold_from_the_left() {
        let w = [30, 100, 50, 80];
        assert_eq!(first_shown(&w, 10, 20, 290), 0);
        assert_eq!(first_shown(&w, 10, 20, 289), 1);
        assert_eq!(first_shown(&w, 10, 20, 170), 2);
        assert_eq!(first_shown(&w, 10, 20, 5), 3, "the folder itself always shows");
        assert_eq!(first_shown(&[], 10, 20, 5), 0);
    }

    #[test]
    fn same_folder() {
        assert!(same("D:\\", "d:"));
        assert!(!same("D:\\a", "D:\\ab"));
    }
}
