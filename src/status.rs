//! The cloud status column (OneDrive and others). The list draws its icons as tall as a row, so those of
//! neighbouring rows touch; here they are drawn at three quarters of that.

use crate::*;
use windows::Win32::UI::Shell::PropertiesSystem::{IPropertyDescription, PSGetPropertyDescription};

/// System.StorageProviderUIStatus
const STATUS: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xE77E90DF_6271_4F5B_834F_2DD1F245DDA4), pid: 2 };
const SCALE: f32 = 0.75;

thread_local! {
    /// the column's title in the Windows display language; empty where Windows has no such column
    static TITLE: std::cell::OnceCell<String> = const { std::cell::OnceCell::new() };
    /// the status columns of the list being painted
    static COLS: RefCell<Vec<i32>> = const { RefCell::new(vec![]) };
}

fn title() -> String {
    let find = || unsafe {
        let mut d: Option<IPropertyDescription> = None;
        PSGetPropertyDescription(&STATUS, &IPropertyDescription::IID, &mut d as *mut _ as _)?;
        let d = d.ok_or(Error::from(E_FAIL))?;
        let p = d.GetDisplayName()?;
        let s = p.to_string().unwrap_or_default();
        CoTaskMemFree(Some(p.0 as _));
        Ok::<_, Error>(s)
    };
    TITLE.with(|t| t.get_or_init(|| find().unwrap_or_default()).clone())
}

/// Subitems of list `lv` whose header is the status column's.
fn columns(lv: HWND) -> Vec<i32> {
    let title = title();
    if title.is_empty() {
        return vec![];
    }
    let hdr = HWND(send(lv, LVM_GETHEADER, 0, 0) as _);
    let n = send(hdr, HDM_GETITEMCOUNT, 0, 0) as i32;
    // 0 is the name
    (1..n)
        .filter(|&i| {
            let mut buf = [0u16; 128];
            let mut it = HDITEMW { mask: HDI_TEXT, pszText: PWSTR(buf.as_mut_ptr()), cchTextMax: 128, ..Default::default() };
            send(hdr, HDM_GETITEMW, i as usize, &mut it as *mut _ as isize) != 0 && wstr(&buf) == title
        })
        .collect()
}

/// Subclass of a shell view, the parent of its list.
pub unsafe extern "system" fn view_proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM, _: usize, _: usize) -> LRESULT {
    unsafe {
        let r = DefSubclassProc(h, msg, wp, lp);
        if msg != WM_NOTIFY || (*(lp.0 as *const NMHDR)).code != NM_CUSTOMDRAW {
            return r;
        }
        let cd = &*(lp.0 as *const NMLVCUSTOMDRAW);
        let lv = cd.nmcd.hdr.hwndFrom;
        let ask = |flag: u32| LRESULT(r.0 | flag as isize);
        let stage = cd.nmcd.dwDrawStage;
        if stage == CDDS_PREPAINT {
            let cols = columns(lv);
            let any = !cols.is_empty();
            COLS.set(cols);
            return if any { ask(CDRF_NOTIFYITEMDRAW) } else { r };
        }
        let mine = COLS.with_borrow(|c| c.contains(&cd.iSubItem));
        if stage == CDDS_ITEMPREPAINT && COLS.with_borrow(|c| !c.is_empty()) {
            return ask(CDRF_NOTIFYSUBITEMDRAW);
        }
        if mine && stage.0 == CDDS_ITEMPREPAINT.0 | CDDS_SUBITEM.0 {
            let mut rc = RECT { left: LVIR_BOUNDS as i32, top: cd.iSubItem, ..Default::default() };
            send(lv, LVM_GETSUBITEMRECT, cd.nmcd.dwItemSpec, &mut rc as *mut _ as isize);
            let (x, y) = ((rc.left + s(14)) as f32, (rc.top + rc.bottom) as f32 / 2.0);
            SaveDC(cd.nmcd.hdc);
            SetGraphicsMode(cd.nmcd.hdc, GM_ADVANCED);
            let m = XFORM { eM11: SCALE, eM22: SCALE, eDx: x * (1.0 - SCALE), eDy: y * (1.0 - SCALE), ..Default::default() };
            let _ = ModifyWorldTransform(cd.nmcd.hdc, Some(&m), MWT_RIGHTMULTIPLY);
            return ask(CDRF_NOTIFYPOSTPAINT);
        }
        if mine && stage.0 == CDDS_ITEMPOSTPAINT.0 | CDDS_SUBITEM.0 {
            let _ = RestoreDC(cd.nmcd.hdc, -1);
        }
        r
    }
}
