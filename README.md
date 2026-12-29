<div align="center">

<img src=".github/readme/logo.svg" width="88" alt="">

# localChrome

**English** · [한국어](README-ko.md)

**A light file explorer for Windows that shows four folders on one screen**

One `localChrome.exe`, nothing to install. Free, with no ads.

[Quick start](#-quick-start) · [Features](#-features) · [Search words](#-search-words) · [Shortcuts](#-shortcuts) · [License](#-license)

<picture><source media="(prefers-reduced-motion: reduce)" srcset=".github/readme/tour-still.svg"><img src=".github/readme/tour.svg" width="900" alt="A tour of localChrome that lights up split view, tabs in every pane, the folder tree, file search and Spotlight search in turn"></picture>

</div>

## 🚀 Quick start

1. Download the `.zip` from [Releases](https://github.com/dumbbellcollector/localChrome/releases/latest).
2. Unzip it wherever you like and run `localChrome.exe`.

To have it in the Start menu and on the taskbar, install it with `localChrome-setup.exe` instead. It needs no administrator rights. Then right-click the localChrome icon on the taskbar to pin it.

The exe is not code-signed, so Windows may show "Windows protected your PC" the first time. Choose **More info → Run anyway**.

A short tour opens on the first run, and the `?` button at the top right brings it back.

## ✨ Features

<table>
<tr>
<td width="50%" valign="top">
<picture><source media="(prefers-reduced-motion: reduce)" srcset=".github/readme/search-still.svg"><img src=".github/readme/search.svg" width="100%" alt="Four searches typed in turn, each leaving only the files that match"></picture>
<br><b>Find any file by name</b><br>
<a href="https://www.voidtools.com">Everything</a> is built in and searches the whole PC quickly. Narrow results by type, such as pdf or docx, or by date modified: today, the last 7 days, or a range of days on a calendar.
</td>
</tr>
<tr>
<td valign="top">
<picture><source media="(prefers-reduced-motion: reduce)" srcset=".github/readme/tree-still.svg"><img src=".github/readme/tree.svg" width="100%" alt="As the folder tree scrolls, parent folders stack up at the top"></picture>
<br><b>A folder tree that keeps your place</b><br>
Scroll as far as you like: the parent folders stay at the top. Click one to go there.
</td>
<td valign="top">
<picture><source media="(prefers-reduced-motion: reduce)" srcset=".github/readme/anywhere-still.svg"><img src=".github/readme/anywhere.svg" width="100%" alt="A search box opens over another program and finds a file"></picture>
<br><b>Spotlight search, from any program</b><br>
As with Spotlight on a Mac, press <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Space</kbd> in any program and a search box opens over it.
</td>
</tr>
<tr>
<td valign="top">
<picture><source media="(prefers-reduced-motion: reduce)" srcset=".github/readme/themes-still.svg"><img src=".github/readme/themes.svg" width="100%" alt="The window changes through its color themes"></picture>
<br><b>Color themes</b><br>
Pick from light and dark themes in Settings. Tab corners can be round or square too.
</td>
</tr>
</table>

- **The menus and icons you know**: folder views come from Windows itself, so the right-click menu is the one you already use.
- **WSL and network folders**: type the address to open one. Register network and cloud folders in Settings to search them too; the first index takes longer the more folders there are.
- **9 languages**: English, Korean, Japanese, Chinese (Simplified and Traditional), French, German, Spanish and Italian
- **Presets**: `+` in the title bar saves the open folders, splits and window place under a colored label, the way Chrome shows tab groups. Click the label to open it all in a new window, or to bring that window to the front when it is already open. Right-click it for its name and color, and to put it in this window instead, add it to this window, or open it when Windows starts.
- **One folder per pane**: name, path and × share one line. The deeper a folder, the stronger its color in the path, the same in every pane. The × closes the pane, and the others share its room. Settings can turn on several tabs in each pane.
- **Path buttons**: click a folder's name in the address to go there, right-click it to open it in a new window, or click the empty part to type. Settings can turn them off.
- **Parent folders side by side**: right-click a layout button to open the parent folders and the current one, one per pane.
- **Mouse back and forward buttons** move the pane under the cursor.

<details>
<summary><b>See the real window</b></summary>
<br>

The moving pictures above are drawings made for this page. This is the program itself, in Korean:

![The localChrome window split into four panes, with file search on the right](.github/readme/screenshot.png)

</details>

## 🔎 Search words

| Type | To find |
|---|---|
| `pipe stress` | names with both words |
| `pipe \| stress` | names with either word |
| `pipe !draft` | names with "pipe" but not "draft" |
| `"pipe stress"` | that exact phrase, space included |
| `path:project pipe` | "project" in the path, "pipe" in the name |
| `*.dwg` | files ending in .dwg |

`|` and `path:` do not work in network folders you have not registered.

## ⚡ Shortcuts

| Keys | Action |
|---|---|
| `Alt+1` to `Alt+4` | Split into 1 to 4 panes |
| `Alt+Arrow` | Move to the next pane |
| `Ctrl+T` / `Ctrl+W` | Open the folder in one more pane / close the pane (a tab, with tabs on) |
| `Ctrl+Shift+T` | Reopen a closed pane or tab |
| `F5` / `Ctrl+R` | Refresh the folder |
| `Ctrl+Shift+N` | New folder |
| `Ctrl+B` | Show or hide the folder tree |
| `Ctrl+Shift+F` | File search |
| `Ctrl+L` | Address bar |
| `Ctrl+Alt+Space` | Search from any program |

You can change all of them in Settings.

<details>
<summary><b>Where settings live, and how to remove localChrome</b></summary>
<br>

- Settings: `%APPDATA%\localChrome`
- Search index and Everything: `%LOCALAPPDATA%\localChrome`

If you turned on "Start with Windows", turn it off in Settings first. Then exit localChrome from the tray and delete `localChrome.exe` and the two folders above.

</details>

## 🛠 Build it yourself

On Windows, install [Rust](https://rustup.rs) (MSVC) and run this in the repository folder:

```
cargo build --release
```

You get `target\release\localChrome.exe`.

## 📄 License

localChrome is released under the [MIT License](LICENSE). The licenses of Everything and the libraries inside the exe are in [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt). Please include both files when you pass the exe on.

localChrome is based on [explite](https://github.com/Logoib/explite) by Logoib. It is a personal project and is not affiliated with voidtools, Google or Google Chrome.
