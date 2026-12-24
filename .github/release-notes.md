localChrome is a fork of [explite](https://github.com/Logoib/explite) by Logoib. On the first start it copies your explite settings, and it runs alongside explite.

## What's new in 0.4.0

- **Presets look like Chrome's tab groups**: a colored label each. Clicking one opens it in a new window. Right-click one to put it in this window instead, to change its name and color, and for the rest of its actions.
- **One folder per pane**, with a × beside its name that closes the pane. `Ctrl+Shift+T` brings it back.
- **Right-clicking a layout button** no longer adds tabs: each pane goes to its folder.
- **Several tabs per pane** are now off. Settings > Address and tabs turns them on. If you had some open, the old list is kept in `%APPDATA%\localChrome\session-tabs.txt`.
- Tab groups inside a pane are gone.

## 0.4.0에서 달라진 점

- **프리셋이 크롬의 탭 그룹처럼** 색 라벨로 보입니다. 클릭하면 새 창에서 열립니다. 오른쪽 클릭하면 지금 창을 프리셋으로 바꾸거나, 이름과 색을 바꾸고 나머지 기능을 쓸 수 있습니다.
- **칸마다 폴더 하나**이고, 이름 옆 ×를 누르면 그 칸이 닫힙니다. `Ctrl+Shift+T`로 다시 엽니다.
- **분할 버튼 오른쪽 클릭**이 탭을 늘리지 않고 칸마다 폴더를 바로 엽니다.
- **칸마다 탭 여러 개** 쓰기는 기본으로 꺼져 있습니다. 설정 > 주소와 탭에서 켭니다. 열어 둔 탭이 여러 개였다면 예전 목록이 `%APPDATA%\localChrome\session-tabs.txt`에 남아 있습니다.
- 칸 안의 탭 그룹은 없앴습니다.

## Download · 내려받기

`localChrome-setup.exe` installs localChrome. Or download the `.zip`, unzip it and run `localChrome.exe` without installing.

The files are not code-signed, so Windows may show "Windows protected your PC" the first time. Choose **More info → Run anyway**.

`localChrome-setup.exe`로 설치하거나, `.zip`을 풀어 설치 없이 `localChrome.exe`를 실행하세요.

코드 서명이 없는 파일이라 처음 실행할 때 "Windows의 PC 보호" 창이 뜰 수 있습니다. **추가 정보 → 실행**을 누르세요.
