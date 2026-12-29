//! Screen text in each supported language. The shell's own parts (folder views, context menus,
//! the tree) follow the Windows display language by themselves.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lang {
    Ko,
    En,
    Ja,
    ZhHans,
    ZhHant,
    Fr,
    De,
    Es,
    It,
}

/// (language, session code, name in that language), in settings order.
pub const LANGS: [(Lang, &str, &str); 9] = [
    (Lang::Ko, "ko", "한국어"),
    (Lang::En, "en", "English"),
    (Lang::Ja, "ja", "日本語"),
    (Lang::ZhHans, "zh-Hans", "简体中文"),
    (Lang::ZhHant, "zh-Hant", "繁體中文"),
    (Lang::Fr, "fr", "Français"),
    (Lang::De, "de", "Deutsch"),
    (Lang::Es, "es", "Español"),
    (Lang::It, "it", "Italiano"),
];

pub fn from_code(code: &str) -> Option<Lang> {
    LANGS.iter().find(|l| l.1 == code).map(|l| l.0)
}

pub fn code(l: Lang) -> &'static str {
    LANGS.iter().find(|x| x.0 == l).map_or("en", |x| x.1)
}

/// The language for a Windows LANGID (primary id in the low 10 bits, sublanguage above); English otherwise.
pub fn from_langid(id: u16) -> Lang {
    match (id & 0x3ff, id >> 10) {
        (0x12, _) => Lang::Ko,
        (0x11, _) => Lang::Ja,
        // Taiwan, Hong Kong, Macao write traditional characters
        (0x04, 1 | 3 | 5) => Lang::ZhHant,
        (0x04, _) => Lang::ZhHans,
        (0x0c, _) => Lang::Fr,
        (0x07, _) => Lang::De,
        (0x0a, _) => Lang::Es,
        (0x10, _) => Lang::It,
        _ => Lang::En,
    }
}

pub fn get(l: Lang, t: T) -> &'static str {
    TABLE[t as usize][l as usize]
}

macro_rules! table {
    ($($key:ident => [$($s:expr),* $(,)?]),* $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Debug)]
        pub enum T { $($key),* }
        const TABLE: &[[&str; 9]] = &[$([$($s),*]),*];
    };
}

// Columns: ko, en, ja, zh-Hans, zh-Hant, fr, de, es, it. `{n}` and `{name}` are filled in by the caller.
table! {
    TipBack => ["뒤로", "Back", "戻る", "后退", "上一頁", "Précédent", "Zurück", "Atrás", "Indietro"],
    TipForward => ["앞으로", "Forward", "進む", "前进", "下一頁", "Suivant", "Vorwärts", "Adelante", "Avanti"],
    TipUp => ["상위 폴더", "Up one folder", "上のフォルダー", "上一级文件夹", "上一層資料夾", "Dossier parent", "Übergeordneter Ordner", "Carpeta superior", "Cartella superiore"],
    TipNewFolder => ["새 폴더", "New folder", "新しいフォルダー", "新建文件夹", "新增資料夾", "Nouveau dossier", "Neuer Ordner", "Nueva carpeta", "Nuova cartella"],
    TipView => ["보기 형식", "View", "表示形式", "视图", "檢視", "Affichage", "Ansicht", "Vista", "Visualizza"],
    TipRefresh => ["새로 고침", "Refresh", "最新の情報に更新", "刷新", "重新整理", "Actualiser", "Aktualisieren", "Actualizar", "Aggiorna"],
    TipSplit => ["{n}분할", "{n}-pane layout", "{n} 分割", "{n} 分屏", "{n} 分割", "Disposition à {n} volet(s)", "Layout mit {n} Bereich(en)", "Diseño de {n} panel(es)", "Layout a {n} riquadri"],
    TipCascade => ["오른쪽 클릭: 상위 폴더부터 나란히 열기", "right-click: open the parent folders side by side", "右クリック: 上位フォルダーから並べて開く", "右键单击：从上级文件夹起并排打开", "按右鍵：從上層資料夾起並排開啟", "clic droit : ouvrir les dossiers parents côte à côte", "Rechtsklick: übergeordnete Ordner nebeneinander öffnen", "clic derecho: abrir las carpetas superiores en paralelo", "clic destro: apri le cartelle superiori affiancate"],
    TipSearch => ["파일 검색", "File search", "ファイル検索", "文件搜索", "檔案搜尋", "Recherche de fichiers", "Dateisuche", "Búsqueda de archivos", "Ricerca file"],
    TipSettings => ["설정 (색상 테마 · 파일 검색 · 언어)", "Settings (theme · file search · language)", "設定 (テーマ・ファイル検索・言語)", "设置（主题 · 文件搜索 · 语言）", "設定（佈景主題 · 檔案搜尋 · 語言）", "Paramètres (thème · recherche · langue)", "Einstellungen (Farbschema · Dateisuche · Sprache)", "Configuración (tema · búsqueda · idioma)", "Impostazioni (tema · ricerca · lingua)"],
    TipMin => ["최소화", "Minimize", "最小化", "最小化", "最小化", "Réduire", "Minimieren", "Minimizar", "Riduci a icona"],
    TipMax => ["최대화 / 이전 크기", "Maximize / Restore", "最大化 / 元のサイズに戻す", "最大化 / 还原", "最大化 / 還原", "Agrandir / Restaurer", "Maximieren / Wiederherstellen", "Maximizar / Restaurar", "Ingrandisci / Ripristina"],
    TipClose => ["닫기", "Close", "閉じる", "关闭", "關閉", "Fermer", "Schließen", "Cerrar", "Chiudi"],
    TipTree => ["폴더 트리", "Folder tree", "フォルダー ツリー", "文件夹树", "資料夾樹", "Arborescence", "Ordnerbaum", "Árbol de carpetas", "Albero cartelle"],
    TipPresetAdd => ["현재 상태를 프리셋으로 저장", "Save this window as a preset", "現在の状態をプリセットとして保存", "将当前状态保存为预设", "將目前狀態儲存為預設集", "Enregistrer cette fenêtre comme préréglage", "Dieses Fenster als Vorlage speichern", "Guardar esta ventana como preajuste", "Salva questa finestra come preset"],
    PresetHere => ["이 창을 프리셋으로 바꾸기", "Replace this window", "このウィンドウを置き換える", "替换此窗口", "取代此視窗", "Remplacer cette fenêtre", "Dieses Fenster ersetzen", "Reemplazar esta ventana", "Sostituisci questa finestra"],
    PresetJoin => ["이 창에 추가", "Add to this window", "このウィンドウに追加", "添加到此窗口", "新增至此視窗", "Ajouter à cette fenêtre", "Zu diesem Fenster hinzufügen", "Añadir a esta ventana", "Aggiungi a questa finestra"],
    PresetSave => ["현재 상태로 덮어쓰기", "Overwrite with this window", "現在の状態で上書き", "用当前状态覆盖", "以目前狀態覆寫", "Remplacer par cette fenêtre", "Mit diesem Fenster überschreiben", "Sobrescribir con esta ventana", "Sovrascrivi con questa finestra"],
    PresetBoot => ["Windows 시작 시 열기", "Open when Windows starts", "Windows の起動時に開く", "Windows 启动时打开", "Windows 啟動時開啟", "Ouvrir au démarrage de Windows", "Beim Start von Windows öffnen", "Abrir al iniciar Windows", "Apri all'avvio di Windows"],
    PresetDelete => ["삭제", "Delete", "削除", "删除", "刪除", "Supprimer", "Löschen", "Eliminar", "Elimina"],
    PresetAsk => ["프리셋 \"{name}\"을(를) 삭제할까요?", "Delete the preset \"{name}\"?", "プリセット「{name}」を削除しますか?", "删除预设“{name}”？", "刪除預設集「{name}」？", "Supprimer le préréglage « {name} » ?", "Vorlage \"{name}\" löschen?", "¿Eliminar el preajuste \"{name}\"?", "Eliminare il preset \"{name}\"?"],
    Denied => ["접근 권한이 없어 localChrome에서 열 수 없는 폴더입니다.\n{path}\n\nWindows 탐색기로 열까요?", "localChrome has no permission to open this folder.\n{path}\n\nOpen it in Windows Explorer?", "アクセス権がないため、localChrome ではこのフォルダーを開けません。\n{path}\n\nWindows のエクスプローラーで開きますか?", "localChrome 没有权限打开此文件夹。\n{path}\n\n是否在 Windows 资源管理器中打开？", "localChrome 沒有權限開啟此資料夾。\n{path}\n\n要在 Windows 檔案總管中開啟嗎？", "localChrome n'a pas l'autorisation d'ouvrir ce dossier.\n{path}\n\nL'ouvrir dans l'Explorateur Windows ?", "localChrome darf diesen Ordner nicht öffnen.\n{path}\n\nIm Windows-Explorer öffnen?", "localChrome no tiene permiso para abrir esta carpeta.\n{path}\n\n¿Abrirla en el Explorador de Windows?", "localChrome non ha l'autorizzazione per aprire questa cartella.\n{path}\n\nAprirla in Esplora file di Windows?"],
    PresetUndo => ["직전 상태로 되돌리기", "Go back to before", "直前の状態に戻す", "恢复到之前的状态", "還原到先前的狀態", "Revenir à l'état précédent", "Vorherigen Zustand wiederherstellen", "Volver al estado anterior", "Torna allo stato precedente"],
    Favorites => ["즐겨찾기", "Favorites", "お気に入り", "收藏夹", "我的最愛", "Favoris", "Favoriten", "Favoritos", "Preferiti"],
    TipHelp => ["기능 둘러보기", "Feature tour", "機能ツアー", "功能导览", "功能導覽", "Visite guidée", "Funktionstour", "Recorrido guiado", "Tour guidato"],

    CueSearch => ["파일 검색", "Search files", "ファイルを検索", "搜索文件", "搜尋檔案", "Rechercher des fichiers", "Dateien suchen", "Buscar archivos", "Cerca file"],
    CueHere => ["지금 칸의 폴더 안에서 검색", "Search in this pane's folder", "このペインのフォルダー内を検索", "在此窗格的文件夹中搜索", "在此窗格的資料夾中搜尋", "Rechercher dans le dossier de ce volet", "Im Ordner dieses Bereichs suchen", "Buscar en la carpeta de este panel", "Cerca nella cartella di questo riquadro"],
    CueExt => ["+ 확장자", "+ extension", "+ 拡張子", "+ 扩展名", "+ 副檔名", "+ extension", "+ Endung", "+ extensión", "+ estensione"],
    OptAll => ["PC 전역", "Whole PC", "PC 全体", "整台电脑", "整台電腦", "Tout le PC", "Ganzer PC", "Todo el PC", "Tutto il PC"],
    OptHere => ["이 폴더", "This folder", "このフォルダー", "此文件夹", "此資料夾", "Ce dossier", "Dieser Ordner", "Esta carpeta", "Questa cartella"],
    ChipFolder => ["폴더", "Folders", "フォルダー", "文件夹", "資料夾", "Dossiers", "Ordner", "Carpetas", "Cartelle"],
    ChipDev => ["</> 개발", "</> Dev", "</> 開発", "</> 开发", "</> 開發", "</> Dev", "</> Entwicklung", "</> Desarrollo", "</> Sviluppo"],
    ChipDate => ["날짜", "Date", "日付", "日期", "日期", "Date", "Datum", "Fecha", "Data"],
    DateTitle => ["수정한 날짜", "Date modified", "更新日時", "修改日期", "修改日期", "Date de modification", "Änderungsdatum", "Fecha de modificación", "Data di modifica"],
    DateToday => ["오늘", "Today", "今日", "今天", "今天", "Aujourd'hui", "Heute", "Hoy", "Oggi"],
    DateYesterday => ["어제", "Yesterday", "昨日", "昨天", "昨天", "Hier", "Gestern", "Ayer", "Ieri"],
    Date7 => ["최근 7일", "Last 7 days", "過去 7 日間", "最近 7 天", "最近 7 天", "7 derniers jours", "Letzte 7 Tage", "Últimos 7 días", "Ultimi 7 giorni"],
    Date30 => ["최근 30일", "Last 30 days", "過去 30 日間", "最近 30 天", "最近 30 天", "30 derniers jours", "Letzte 30 Tage", "Últimos 30 días", "Ultimi 30 giorni"],
    DateYear => ["올해", "This year", "今年", "今年", "今年", "Cette année", "Dieses Jahr", "Este año", "Quest'anno"],
    DateFrom => ["시작", "From", "開始", "开始", "開始", "Début", "Von", "Desde", "Da"],
    DateTo => ["끝", "To", "終了", "结束", "結束", "Fin", "Bis", "Hasta", "A"],
    DevTitle => ["개발용 확장자", "Developer extensions", "開発用の拡張子", "开发用扩展名", "開發用副檔名", "Extensions de développement", "Entwickler-Endungen", "Extensiones de desarrollo", "Estensioni per sviluppatori"],
    ClearAll => ["모두 해제", "Clear all", "すべて解除", "全部取消", "全部取消", "Tout effacer", "Alle aufheben", "Borrar todo", "Deseleziona tutto"],
    OpenBtn => ["파일 위치 폴더 열기…", "Open file location…", "ファイルの場所を開く…", "打开文件所在位置…", "開啟檔案位置…", "Ouvrir l'emplacement…", "Dateispeicherort öffnen…", "Abrir ubicación…", "Apri percorso file…"],
    PaneN => ["{n}번 칸 · {name}", "Pane {n} · {name}", "ペイン {n} · {name}", "窗格 {n} · {name}", "窗格 {n} · {name}", "Volet {n} · {name}", "Bereich {n} · {name}", "Panel {n} · {name}", "Riquadro {n} · {name}"],
    PickFirst => ["결과를 먼저 고르세요", "Select a result first", "先に結果を選んでください", "请先选择一个结果", "請先選擇一個結果", "Sélectionnez d'abord un résultat", "Zuerst ein Ergebnis auswählen", "Primero seleccione un resultado", "Seleziona prima un risultato"],
    Count => ["{n}개", "{n} found", "{n} 件", "{n} 项", "{n} 項", "{n} trouvé(s)", "{n} gefunden", "{n} encontrados", "{n} trovati"],
    InFolder => [" · {name} 안", " · in {name}", " · {name} 内", " · {name} 内", " · {name} 內", " · dans {name}", " · in {name}", " · en {name}", " · in {name}"],
    AllNotFolder => [" · 전체 (칸이 폴더 아님)", " · everywhere (pane is not a folder)", " · 全体 (ペインがフォルダーではない)", " · 全部（窗格不是文件夹）", " · 全部（窗格不是資料夾）", " · partout (le volet n'est pas un dossier)", " · überall (Bereich ist kein Ordner)", " · en todo (el panel no es una carpeta)", " · ovunque (il riquadro non è una cartella)"],
    NetWaiting => [" · 네트워크 드라이브 결과 기다리는 중", " · waiting for network drives", " · ネットワーク ドライブの結果を待機中", " · 正在等待网络驱动器结果", " · 正在等待網路磁碟機結果", " · en attente des lecteurs réseau", " · warte auf Netzlaufwerke", " · esperando unidades de red", " · in attesa delle unità di rete"],
    WalkOn => [" · 폴더 {n}개 훑는 중", " · searching, {n} folders so far", " · {n} フォルダーを検索中", " · 正在查找，已查 {n} 个文件夹", " · 正在尋找，已查 {n} 個資料夾", " · recherche, {n} dossiers parcourus", " · Suche läuft, {n} Ordner", " · buscando, {n} carpetas", " · ricerca, {n} cartelle"],
    WalkDone => [" · 폴더 {n}개 다 훑음", " · done, {n} folders", " · {n} フォルダーの検索完了", " · 已查完 {n} 个文件夹", " · 已查完 {n} 個資料夾", " · terminé, {n} dossiers", " · fertig, {n} Ordner", " · listo, {n} carpetas", " · finito, {n} cartelle"],
    WalkUnread => [" · {n}개는 못 읽음", " · {n} unreadable", " · {n} 件は読み取り不可", " · {n} 个无法读取", " · {n} 個無法讀取", " · {n} illisible(s)", " · {n} nicht lesbar", " · {n} ilegibles", " · {n} non leggibili"],
    WalkPlain => [" · 단어로만 찾음", " · plain words only", " · 単語のみで検索", " · 仅按单词查找", " · 僅按字詞尋找", " · mots simples seulement", " · nur einfache Wörter", " · solo palabras simples", " · solo parole semplici"],
    Indexing => ["네트워크 드라이브 색인 중", "Indexing network drives", "ネットワーク ドライブをインデックス中", "正在为网络驱动器编制索引", "正在為網路磁碟機建立索引", "Indexation des lecteurs réseau", "Netzlaufwerke werden indiziert", "Indexando unidades de red", "Indicizzazione unità di rete"],
    EngineMissing => ["검색 엔진을 준비하지 못했습니다 (%LOCALAPPDATA%\\localChrome에 쓸 수 없음)", "Could not set up the search engine (cannot write to %LOCALAPPDATA%\\localChrome)", "検索エンジンを準備できません (%LOCALAPPDATA%\\localChrome に書き込めません)", "无法准备搜索引擎（无法写入 %LOCALAPPDATA%\\localChrome）", "無法準備搜尋引擎（無法寫入 %LOCALAPPDATA%\\localChrome）", "Impossible de préparer le moteur de recherche (écriture impossible dans %LOCALAPPDATA%\\localChrome)", "Suchmodul nicht bereit (kein Schreibzugriff auf %LOCALAPPDATA%\\localChrome)", "No se pudo preparar el motor de búsqueda (no se puede escribir en %LOCALAPPDATA%\\localChrome)", "Impossibile preparare il motore di ricerca (scrittura non consentita in %LOCALAPPDATA%\\localChrome)"],
    EngineStarting => ["검색 색인 준비 중… (처음 한 번은 10~20초)", "Preparing the search index… (10–20 s the first time)", "検索インデックスを準備中… (初回は 10～20 秒)", "正在准备搜索索引…（首次需 10～20 秒）", "正在準備搜尋索引…（第一次需 10～20 秒）", "Préparation de l'index… (10 à 20 s la première fois)", "Suchindex wird vorbereitet… (beim ersten Mal 10–20 s)", "Preparando el índice… (10–20 s la primera vez)", "Preparazione dell'indice… (10–20 s la prima volta)"],
    EngineNotStarted => ["검색 엔진이 시작되지 않았습니다", "The search engine did not start", "検索エンジンが起動しませんでした", "搜索引擎未启动", "搜尋引擎未啟動", "Le moteur de recherche n'a pas démarré", "Das Suchmodul wurde nicht gestartet", "El motor de búsqueda no se inició", "Il motore di ricerca non si è avviato"],
    EngineNoRequest => ["검색 엔진이 요청을 받지 않았습니다", "The search engine did not take the request", "検索エンジンが要求を受け付けませんでした", "搜索引擎未接受请求", "搜尋引擎未接受要求", "Le moteur de recherche n'a pas accepté la requête", "Das Suchmodul hat die Anfrage nicht angenommen", "El motor de búsqueda no aceptó la solicitud", "Il motore di ricerca non ha accettato la richiesta"],
    ReadFail => ["검색 결과를 읽지 못했습니다", "Could not read the search results", "検索結果を読み取れませんでした", "无法读取搜索结果", "無法讀取搜尋結果", "Impossible de lire les résultats", "Suchergebnisse konnten nicht gelesen werden", "No se pudieron leer los resultados", "Impossibile leggere i risultati"],

    OpenWindow => ["새 창에서 열기", "Open in new window", "新しいウィンドウで開く", "在新窗口中打开", "在新視窗中開啟", "Ouvrir dans une nouvelle fenêtre", "In neuem Fenster öffnen", "Abrir en una ventana nueva", "Apri in una nuova finestra"],
    TabNew => ["새 탭", "New tab", "新しいタブ", "新建标签页", "新增索引標籤", "Nouvel onglet", "Neuer Tab", "Nueva pestaña", "Nuova scheda"],
    TabDup => ["탭 복제", "Duplicate tab", "タブを複製", "复制标签页", "複製索引標籤", "Dupliquer l'onglet", "Tab duplizieren", "Duplicar pestaña", "Duplica scheda"],
    TabRename => ["탭 이름 바꾸기\t더블클릭", "Rename tab\tDouble-click", "タブ名を変更\tダブルクリック", "重命名标签页\t双击", "重新命名索引標籤\t按兩下", "Renommer l'onglet\tDouble-clic", "Tab umbenennen\tDoppelklick", "Cambiar nombre\tDoble clic", "Rinomina scheda\tDoppio clic"],
    TabResetName => ["이름 초기화", "Reset name", "名前をリセット", "恢复名称", "重設名稱", "Réinitialiser le nom", "Namen zurücksetzen", "Restablecer nombre", "Ripristina nome"],
    PresetName => ["프리셋 이름", "Name this preset", "プリセット名", "为此预设命名", "為此預設集命名", "Nommer ce préréglage", "Vorlage benennen", "Nombre del preajuste", "Nome del preset"],
    TabClose => ["탭 닫기", "Close tab", "タブを閉じる", "关闭标签页", "關閉索引標籤", "Fermer l'onglet", "Tab schließen", "Cerrar pestaña", "Chiudi scheda"],

    TabReopen => ["닫은 탭 다시 열기", "Reopen closed tab", "閉じたタブを開き直す", "重新打开关闭的标签页", "重新開啟已關閉的索引標籤", "Rouvrir l'onglet fermé", "Geschlossenen Tab wieder öffnen", "Reabrir pestaña cerrada", "Riapri scheda chiusa"],
    PageKeys => ["단축키", "Shortcuts", "ショートカット キー", "快捷键", "快速鍵", "Raccourcis", "Tastenkürzel", "Atajos", "Scorciatoie"],
    KeyPress => ["키를 누르세요 (Esc 취소)", "Press a key (Esc cancels)", "キーを押してください (Esc で取消)", "请按键（Esc 取消）", "請按鍵（Esc 取消）", "Appuyez sur une touche (Échap annule)", "Taste drücken (Esc bricht ab)", "Pulse una tecla (Esc cancela)", "Premi un tasto (Esc annulla)"],
    KeysReset => ["기본값으로", "Reset to defaults", "既定に戻す", "恢复默认", "還原預設值", "Valeurs par défaut", "Standard wiederherstellen", "Restablecer", "Ripristina predefiniti"],
    KeysNote => ["칸을 클릭하고 새 키를 누릅니다. ×를 누르면 지웁니다. 이미 쓰는 키는 원래 자리에서 빠집니다.", "Click a box and press the new key; × clears it. A key already in use leaves its old place.", "枠をクリックして新しいキーを押します。× で消去します。使用中のキーは元の場所から外れます。", "单击方框并按新键；× 清除。已在使用的键会从原位置移除。", "按一下方框並按新鍵；× 清除。已使用的按鍵會從原位置移除。", "Cliquez sur une case puis appuyez sur la nouvelle touche ; × l'efface. Une touche déjà utilisée quitte son ancienne place.", "Feld anklicken und neue Taste drücken; × löscht. Eine schon belegte Taste wird dort entfernt.", "Haga clic en un cuadro y pulse la nueva tecla; × la borra. Una tecla ya usada deja su lugar anterior.", "Fai clic su una casella e premi il nuovo tasto; × la cancella. Un tasto già in uso lascia il posto precedente."],
    ActNewTab => ["새 탭 (현재 경로)", "New tab (same folder)", "新しいタブ (同じフォルダー)", "新建标签页（同一文件夹）", "新增索引標籤（相同資料夾）", "Nouvel onglet (même dossier)", "Neuer Tab (gleicher Ordner)", "Nueva pestaña (misma carpeta)", "Nuova scheda (stessa cartella)"],
    ActReopenTab => ["닫은 탭 다시 열기 (없으면 새 탭)", "Reopen closed tab (or new tab)", "閉じたタブを開き直す (なければ新しいタブ)", "重新打开关闭的标签页（无则新建）", "重新開啟已關閉的索引標籤（無則新增）", "Rouvrir l'onglet fermé (sinon nouvel onglet)", "Geschlossenen Tab öffnen (sonst neuer Tab)", "Reabrir pestaña cerrada (o nueva)", "Riapri scheda chiusa (o nuova)"],
    ActNextTab => ["다음 탭", "Next tab", "次のタブ", "下一个标签页", "下一個索引標籤", "Onglet suivant", "Nächster Tab", "Pestaña siguiente", "Scheda successiva"],
    ActPrevTab => ["이전 탭", "Previous tab", "前のタブ", "上一个标签页", "上一個索引標籤", "Onglet précédent", "Vorheriger Tab", "Pestaña anterior", "Scheda precedente"],
    ActTabN => ["n번째 탭", "Tab by number", "n 番目のタブ", "第 n 个标签页", "第 n 個索引標籤", "Onglet n°", "Tab Nummer", "Pestaña n.º", "Scheda n."],
    ActSplitV => ["칸 나누기 (좌우)", "Split pane (side by side)", "ペインを分割 (左右)", "拆分窗格（左右）", "分割窗格（左右）", "Diviser (côte à côte)", "Teilen (nebeneinander)", "Dividir (lado a lado)", "Dividi (affiancati)"],
    ActSplitH => ["칸 나누기 (위아래)", "Split pane (one above the other)", "ペインを分割 (上下)", "拆分窗格（上下）", "分割窗格（上下）", "Diviser (l'un sur l'autre)", "Teilen (übereinander)", "Dividir (uno sobre otro)", "Dividi (uno sopra l'altro)"],
    ActPaneLeft => ["왼쪽 칸으로", "Pane to the left", "左のペインへ", "左侧窗格", "左側窗格", "Volet de gauche", "Bereich links", "Panel izquierdo", "Riquadro a sinistra"],
    ActPaneRight => ["오른쪽 칸으로", "Pane to the right", "右のペインへ", "右侧窗格", "右側窗格", "Volet de droite", "Bereich rechts", "Panel derecho", "Riquadro a destra"],
    ActPaneUp => ["위 칸으로", "Pane above", "上のペインへ", "上方窗格", "上方窗格", "Volet du haut", "Bereich oben", "Panel superior", "Riquadro sopra"],
    ActPaneDown => ["아래 칸으로", "Pane below", "下のペインへ", "下方窗格", "下方窗格", "Volet du bas", "Bereich unten", "Panel inferior", "Riquadro sotto"],
    ActLayoutN => ["n분할 레이아웃", "Layout with n panes", "n 分割レイアウト", "n 分屏布局", "n 分割配置", "Disposition à n volets", "Layout mit n Bereichen", "Diseño de n paneles", "Layout a n riquadri"],
    ActAddress => ["주소창으로", "Go to address bar", "アドレス バーへ", "转到地址栏", "移至網址列", "Aller à la barre d'adresse", "Zur Adressleiste", "Ir a la barra de direcciones", "Vai alla barra degli indirizzi"],

    ActSpotlight => ["어디서나 파일 검색 (전역 키)", "Search files from anywhere (global key)", "どこからでもファイル検索 (グローバル キー)", "随处搜索文件（全局快捷键）", "隨處搜尋檔案（全域快速鍵）", "Rechercher partout (raccourci global)", "Dateisuche überall (globale Taste)", "Buscar desde cualquier lugar (tecla global)", "Cerca ovunque (tasto globale)"],
    KeyPressGlobal => ["Ctrl이나 Alt와 함께 키를 누르세요 (Esc 취소)", "Press a key with Ctrl or Alt (Esc cancels)", "Ctrl か Alt と一緒にキーを押してください (Esc で取消)", "请按 Ctrl 或 Alt 加一个键（Esc 取消）", "請按 Ctrl 或 Alt 加一個鍵（Esc 取消）", "Appuyez sur une touche avec Ctrl ou Alt (Échap annule)", "Taste mit Strg oder Alt drücken (Esc bricht ab)", "Pulse una tecla con Ctrl o Alt (Esc cancela)", "Premi un tasto con Ctrl o Alt (Esc annulla)"],
    KeyTaken => ["{name} 키를 다른 프로그램이 쓰고 있습니다. 설정 > 단축키에서 다른 키로 바꿔 주세요.", "{name} is in use by another program. Choose another key in Settings > Shortcuts.", "{name} は別のプログラムが使用中です。設定 > ショートカット キーで別のキーを選んでください。", "{name} 已被其他程序占用。请在“设置 > 快捷键”中选择其他按键。", "{name} 已被其他程式使用。請在「設定 > 快速鍵」選擇其他按鍵。", "{name} est utilisé par un autre programme. Choisissez une autre touche dans Paramètres > Raccourcis.", "{name} wird von einem anderen Programm verwendet. Wählen Sie unter Einstellungen > Tastenkürzel eine andere Taste.", "Otro programa usa {name}. Elija otra tecla en Configuración > Atajos.", "{name} è usato da un altro programma. Scegli un altro tasto in Impostazioni > Scorciatoie."],
    SpotTip => ["띄어쓰기 = 모두 포함 · | = 또는 · ! = 제외 · \"…\" = 붙은 문구", "space = all words · | = or · ! = not · \"…\" = exact phrase", "空白 = すべて含む · | = または · ! = 除外 · \"…\" = 語句どおり", "空格 = 全部包含 · | = 或 · ! = 排除 · \"…\" = 完整短语", "空格 = 全部包含 · | = 或 · ! = 排除 · \"…\" = 完整片語", "espace = tous les mots · | = ou · ! = sauf · \"…\" = expression exacte", "Leerzeichen = alle Wörter · | = oder · ! = ohne · \"…\" = genaue Wortfolge", "espacio = todas las palabras · | = o · ! = sin · \"…\" = frase exacta", "spazio = tutte le parole · | = o · ! = senza · \"…\" = frase esatta"],
    SpotHint => ["Tab 필터 · Enter 열기 · Ctrl+Enter 파일 위치 · Esc 닫기", "Tab filter · Enter open · Ctrl+Enter file location · Esc close", "Tab フィルター · Enter 開く · Ctrl+Enter ファイルの場所 · Esc 閉じる", "Tab 筛选 · Enter 打开 · Ctrl+Enter 文件位置 · Esc 关闭", "Tab 篩選 · Enter 開啟 · Ctrl+Enter 檔案位置 · Esc 關閉", "Tab filtres · Entrée ouvrir · Ctrl+Entrée emplacement · Échap fermer", "Tab Filter · Enter öffnen · Strg+Enter Speicherort · Esc schließen", "Tab filtros · Intro abrir · Ctrl+Intro ubicación · Esc cerrar", "Tab filtri · Invio apri · Ctrl+Invio percorso · Esc chiudi"],
    SpotFail => ["열 수 없습니다. 파일이 옮겨졌거나 지워졌을 수 있습니다.", "Could not open it. It may have been moved or deleted.", "開けません。移動または削除された可能性があります。", "无法打开，文件可能已被移动或删除。", "無法開啟，檔案可能已被移動或刪除。", "Ouverture impossible. L'élément a peut-être été déplacé ou supprimé.", "Öffnen nicht möglich. Die Datei wurde evtl. verschoben oder gelöscht.", "No se pudo abrir. Puede que se haya movido o eliminado.", "Impossibile aprire. Potrebbe essere stato spostato o eliminato."],
    PageAddr => ["주소와 탭", "Address and tabs", "アドレスとタブ", "地址和标签页", "網址與索引標籤", "Adresse et onglets", "Adresse und Tabs", "Dirección y pestañas", "Indirizzo e schede"],
    Crumbs => ["경로를 폴더별 버튼으로 표시", "Show the path as folder buttons", "パスをフォルダーごとのボタンで表示", "将路径显示为文件夹按钮", "將路徑顯示為資料夾按鈕", "Afficher le chemin sous forme de boutons", "Pfad als Ordner-Schaltflächen anzeigen", "Mostrar la ruta como botones de carpeta", "Mostra il percorso come pulsanti di cartella"],
    CrumbsNote => ["폴더 이름을 누르면 그 폴더로 이동합니다. 빈 곳을 누르면 경로를 직접 입력하거나 복사할 수 있습니다.", "Click a folder's name to go there. Click the empty part to type or copy the path.", "フォルダー名をクリックするとそのフォルダーへ移動します。空いている部分をクリックするとパスを入力・コピーできます。", "单击文件夹名称即可转到该文件夹。单击空白处可输入或复制路径。", "按一下資料夾名稱即可前往該資料夾。按一下空白處可輸入或複製路徑。", "Cliquez sur le nom d'un dossier pour y aller. Cliquez sur la partie vide pour saisir ou copier le chemin.", "Klicken Sie auf einen Ordnernamen, um dorthin zu wechseln. Klicken Sie auf die leere Fläche, um den Pfad einzugeben oder zu kopieren.", "Haga clic en el nombre de una carpeta para ir a ella. Haga clic en la parte vacía para escribir o copiar la ruta.", "Fai clic sul nome di una cartella per aprirla. Fai clic sulla parte vuota per digitare o copiare il percorso."],
    Tabs => ["칸마다 탭 여러 개 사용", "Several tabs in each pane", "ペインごとに複数のタブを使う", "每个窗格使用多个标签页", "每個窗格使用多個索引標籤", "Plusieurs onglets par volet", "Mehrere Tabs pro Bereich", "Varias pestañas en cada panel", "Più schede in ogni riquadro"],
    TabsNote => ["끄면 칸마다 폴더 하나만 열고, ×를 누르면 그 칸이 닫힙니다. 지금 끄면 칸마다 보고 있는 탭만 남습니다.", "When off, each pane shows one folder, and × closes the pane. Turning it off keeps only the open tab of each pane.", "オフにすると、ペインごとにフォルダーを 1 つだけ開き、× でそのペインを閉じます。オフにした時点で開いているタブだけが残ります。", "关闭后，每个窗格只显示一个文件夹，单击 × 会关闭该窗格。关闭此选项时，每个窗格只保留当前标签页。", "關閉後，每個窗格只顯示一個資料夾，按 × 會關閉該窗格。關閉此選項時，每個窗格只保留目前的索引標籤。", "Désactivé, chaque volet affiche un seul dossier et × ferme le volet. À la désactivation, seul l'onglet ouvert de chaque volet reste.", "Wenn aus, zeigt jeder Bereich einen Ordner, und × schließt den Bereich. Beim Ausschalten bleibt nur der offene Tab jedes Bereichs.", "Si está desactivado, cada panel muestra una carpeta y × cierra el panel. Al desactivarlo solo queda la pestaña abierta de cada panel.", "Se disattivato, ogni riquadro mostra una cartella e × chiude il riquadro. Disattivandolo resta solo la scheda aperta di ogni riquadro."],
    PageTray => ["백그라운드 실행", "Background", "バックグラウンド", "后台运行", "背景執行", "Arrière-plan", "Hintergrund", "Segundo plano", "In background"],
    TrayClose => ["창을 닫으면 트레이로", "Close to the tray", "ウィンドウを閉じたらトレイに残す", "关闭窗口时最小化到托盘", "關閉視窗時縮到系統匣", "Réduire dans la zone de notification à la fermeture", "Beim Schließen im Infobereich bleiben", "Al cerrar, mantener en la bandeja", "Alla chiusura resta nell'area di notifica"],
    TrayCloseNote => ["창을 닫아도 localChrome이 알림 영역에 남아 전역 키로 바로 검색할 수 있습니다. 끝내려면 트레이 아이콘을 오른쪽 클릭하고 종료를 고르세요.", "localChrome stays in the notification area, so the global key still brings up the search. To end it, right-click the tray icon and choose Exit.", "ウィンドウを閉じても localChrome は通知領域に残り、グローバル キーですぐ検索できます。終了するにはトレイ アイコンを右クリックして「終了」を選びます。", "关闭窗口后 localChrome 仍留在通知区域，可用全局快捷键随时搜索。要退出，请右键单击托盘图标并选择“退出”。", "關閉視窗後 localChrome 仍留在通知區域，可用全域快速鍵隨時搜尋。要結束，請以滑鼠右鍵按一下系統匣圖示並選擇「結束」。", "localChrome reste dans la zone de notification et le raccourci global ouvre toujours la recherche. Pour quitter, clic droit sur l'icône puis Quitter.", "localChrome bleibt im Infobereich, die globale Taste öffnet weiter die Suche. Zum Beenden das Symbol rechts anklicken und Beenden wählen.", "localChrome sigue en el área de notificación y la tecla global abre la búsqueda. Para terminar, clic derecho en el icono y Salir.", "localChrome resta nell'area di notifica e il tasto globale apre la ricerca. Per terminare, clic destro sull'icona e Esci."],
    AutoStart => ["Windows 시작 시 실행", "Start with Windows", "Windows の起動時に実行", "随 Windows 启动", "隨 Windows 啟動", "Lancer au démarrage de Windows", "Mit Windows starten", "Iniciar con Windows", "Avvia con Windows"],
    AutoStartNote => ["로그인하면 창을 띄우지 않고 트레이에서 시작합니다.", "Starts in the tray at sign-in, without opening a window.", "サインイン時にウィンドウを開かずトレイで起動します。", "登录后在托盘中启动，不打开窗口。", "登入後在系統匣中啟動，不開啟視窗。", "Démarre dans la zone de notification à l'ouverture de session, sans fenêtre.", "Startet bei der Anmeldung im Infobereich, ohne Fenster.", "Se inicia en la bandeja al iniciar sesión, sin abrir ventana.", "All'accesso si avvia nell'area di notifica, senza aprire finestre."],
    TrayFirst => ["localChrome이 트레이에서 계속 실행 중입니다. 종료하려면 트레이 아이콘을 오른쪽 클릭해 종료를 고르세요.", "localChrome is still running in the tray. To end it, right-click the tray icon and choose Exit.", "localChrome はトレイで実行中です。終了するにはトレイ アイコンを右クリックして「終了」を選びます。", "localChrome 仍在托盘中运行。要退出，请右键单击托盘图标并选择“退出”。", "localChrome 仍在系統匣中執行。要結束，請以滑鼠右鍵按一下系統匣圖示並選擇「結束」。", "localChrome reste actif dans la zone de notification. Pour quitter, clic droit sur l'icône puis Quitter.", "localChrome läuft im Infobereich weiter. Zum Beenden das Symbol rechts anklicken und Beenden wählen.", "localChrome sigue activo en la bandeja. Para terminar, clic derecho en el icono y Salir.", "localChrome resta attivo nell'area di notifica. Per terminare, clic destro sull'icona e Esci."],
    TrayOpen => ["열기", "Open", "開く", "打开", "開啟", "Ouvrir", "Öffnen", "Abrir", "Apri"],
    TrayPrefs => ["설정", "Settings", "設定", "设置", "設定", "Paramètres", "Einstellungen", "Configuración", "Impostazioni"],
    TrayQuit => ["종료", "Exit", "終了", "退出", "結束", "Quitter", "Beenden", "Salir", "Esci"],

    ViewXL => ["아주 큰 아이콘", "Extra large icons", "特大アイコン", "超大图标", "超大圖示", "Très grandes icônes", "Extra große Symbole", "Iconos muy grandes", "Icone molto grandi"],
    ViewL => ["큰 아이콘", "Large icons", "大アイコン", "大图标", "大圖示", "Grandes icônes", "Große Symbole", "Iconos grandes", "Icone grandi"],
    ViewM => ["보통 아이콘", "Medium icons", "中アイコン", "中等图标", "中圖示", "Icônes moyennes", "Mittelgroße Symbole", "Iconos medianos", "Icone medie"],
    ViewS => ["작은 아이콘", "Small icons", "小アイコン", "小图标", "小圖示", "Petites icônes", "Kleine Symbole", "Iconos pequeños", "Icone piccole"],
    ViewList => ["목록", "List", "一覧", "列表", "清單", "Liste", "Liste", "Lista", "Elenco"],
    ViewDetails => ["자세히", "Details", "詳細", "详细信息", "詳細資料", "Détails", "Details", "Detalles", "Dettagli"],
    ViewTiles => ["타일", "Tiles", "並べて表示", "平铺", "並排", "Mosaïques", "Kacheln", "Mosaicos", "Riquadri"],
    ViewContent => ["내용", "Content", "コンテンツ", "内容", "內容", "Contenu", "Inhalt", "Contenido", "Contenuto"],

    SettingsTitle => ["localChrome 설정", "localChrome settings", "localChrome の設定", "localChrome 设置", "localChrome 設定", "Paramètres de localChrome", "localChrome-Einstellungen", "Configuración de localChrome", "Impostazioni di localChrome"],
    PageTheme => ["색상 테마", "Color theme", "テーマ", "颜色主题", "色彩主題", "Thème", "Farbschema", "Tema de color", "Tema colori"],
    PageSearch => ["파일 검색 설정", "File search", "ファイル検索", "文件搜索", "檔案搜尋", "Recherche de fichiers", "Dateisuche", "Búsqueda de archivos", "Ricerca file"],
    PageLang => ["언어", "Language", "言語", "语言", "語言", "Langue", "Sprache", "Idioma", "Lingua"],
    PagePerf => ["성능", "Performance", "パフォーマンス", "性能", "效能", "Performances", "Leistung", "Rendimiento", "Prestazioni"],
    TabCorner => ["탭 모서리", "Tab corners", "タブの角", "标签页边角", "索引標籤邊角", "Coins des onglets", "Tab-Ecken", "Esquinas de pestañas", "Angoli delle schede"],
    CornerSquare => ["각지게", "Square", "角ばった", "直角", "直角", "Carrés", "Eckig", "Rectas", "Squadrati"],
    CornerRound => ["둥글게", "Round", "丸い", "圆角", "圓角", "Arrondis", "Rund", "Redondeadas", "Arrotondati"],
    Motion => ["애니메이션", "Animations", "アニメーション", "动画", "動畫", "Animations", "Animationen", "Animaciones", "Animazioni"],
    MotionNote => ["저사양 PC이거나 가볍게 쓰고 싶으시면 애니메이션 옵션을 꺼 주세요.", "On a low-end PC, or for a lighter feel, turn Animations off.", "低スペックの PC や軽く使いたい場合は、アニメーションをオフにしてください。", "如果电脑配置较低或希望更轻快，请关闭动画。", "如果電腦規格較低或想要更輕快，請關閉動畫。", "Sur un PC peu puissant, ou pour plus de légèreté, désactivez les animations.", "Auf einem schwachen PC oder für ein leichteres Gefühl Animationen ausschalten.", "En un PC poco potente, o para un uso más ligero, desactiva las animaciones.", "Su un PC poco potente, o per un uso più leggero, disattiva le animazioni."],
    LangNote => ["localChrome 화면 글자의 언어입니다. 폴더 목록과 오른쪽 클릭 메뉴는 Windows 언어를 따릅니다.", "Language of localChrome's own text. Folder views and right-click menus follow the Windows language.", "localChrome の画面の言語です。フォルダーの表示と右クリック メニューは Windows の言語に従います。", "localChrome 界面文字的语言。文件夹视图和右键菜单跟随 Windows 语言。", "localChrome 介面文字的語言。資料夾檢視和右鍵功能表會跟隨 Windows 語言。", "Langue des textes de localChrome. Les dossiers et les menus contextuels suivent la langue de Windows.", "Sprache der localChrome-Texte. Ordneransichten und Kontextmenüs folgen der Windows-Sprache.", "Idioma de los textos de localChrome. Las carpetas y los menús contextuales siguen el idioma de Windows.", "Lingua dei testi di localChrome. Le cartelle e i menu contestuali seguono la lingua di Windows."],
    EngInstalled => ["PC에 설치된 검색 엔진 사용 중", "Using the search engine installed on this PC", "この PC にインストールされた検索エンジンを使用中", "正在使用本机安装的搜索引擎", "正在使用本機安裝的搜尋引擎", "Moteur de recherche installé sur ce PC utilisé", "Auf diesem PC installiertes Suchmodul wird verwendet", "Usando el motor de búsqueda instalado en este PC", "In uso il motore di ricerca installato sul PC"],
    EngBundledOn => ["내장 검색 엔진 실행 중", "Built-in search engine running", "内蔵検索エンジンを実行中", "内置搜索引擎正在运行", "內建搜尋引擎執行中", "Moteur de recherche intégré actif", "Integriertes Suchmodul läuft", "Motor de búsqueda integrado en ejecución", "Motore di ricerca integrato attivo"],
    EngBundledOff => ["내장 검색 엔진 꺼짐 (검색하면 켜집니다)", "Built-in search engine off (starts when you search)", "内蔵検索エンジン停止中 (検索すると起動します)", "内置搜索引擎已关闭（搜索时启动）", "內建搜尋引擎已關閉（搜尋時啟動）", "Moteur intégré arrêté (démarre à la recherche)", "Integriertes Suchmodul aus (startet bei der Suche)", "Motor integrado detenido (se inicia al buscar)", "Motore integrato spento (si avvia alla ricerca)"],
    NetIndexing => [" · 네트워크 드라이브 색인 중", " · indexing network drives", " · ネットワーク ドライブをインデックス中", " · 正在为网络驱动器编制索引", " · 正在為網路磁碟機建立索引", " · indexation des lecteurs réseau", " · Netzlaufwerke werden indiziert", " · indexando unidades de red", " · indicizzazione unità di rete"],
    NetReady => [" · 네트워크 드라이브 검색 준비됨", " · network drives ready", " · ネットワーク ドライブの検索準備完了", " · 网络驱动器已就绪", " · 網路磁碟機已就緒", " · lecteurs réseau prêts", " · Netzlaufwerke bereit", " · unidades de red listas", " · unità di rete pronte"],
    NetToggle => ["등록한 네트워크·클라우드 폴더 색인", "Index the registered network and cloud folders", "登録したネットワーク・クラウド フォルダーをインデックス", "为已登记的网络和云文件夹编制索引", "為已登錄的網路與雲端資料夾建立索引", "Indexer les dossiers réseau et cloud enregistrés", "Eingetragene Netz- und Cloudordner indizieren", "Indexar las carpetas de red y nube registradas", "Indicizza le cartelle di rete e cloud registrate"],
    NetNote1 => ["등록한 폴더만 색인합니다. 큰 드라이브 전체는 몇 시간 걸릴 수 있으니 자주 쓰는 하위 폴더를 등록하세요.", "Only registered folders are indexed. A whole large drive can take hours, so register the subfolders you use.", "登録したフォルダーだけをインデックスします。大きなドライブ全体は数時間かかるため、よく使うサブフォルダーを登録してください。", "仅为已登记的文件夹编制索引。整个大驱动器可能需要数小时，建议登记常用的子文件夹。", "僅為已登錄的資料夾建立索引。整個大型磁碟機可能需要數小時，建議登錄常用的子資料夾。", "Seuls les dossiers enregistrés sont indexés. Un grand lecteur entier peut prendre des heures : préférez les sous-dossiers utilisés.", "Nur eingetragene Ordner werden indiziert. Ein ganzes großes Laufwerk kann Stunden dauern, besser häufig genutzte Unterordner.", "Solo se indexan las carpetas registradas. Una unidad grande entera puede tardar horas; registre las subcarpetas que usa.", "Si indicizzano solo le cartelle registrate. Un'unità grande intera può richiedere ore: registri le sottocartelle che usa."],
    NetNote2 => ["등록하지 않은 폴더는 검색칸에서 '이 폴더'를 켜면 바로 훑어 찾습니다.", "Other network folders are searched directly with 'This folder' in the search box.", "登録していないフォルダーは、検索欄で「このフォルダー」を選ぶと直接検索します。", "未登记的文件夹可在搜索框中选择“此文件夹”直接查找。", "未登錄的資料夾可在搜尋框選擇「此資料夾」直接尋找。", "Les autres dossiers réseau sont parcourus directement avec « Ce dossier ».", "Andere Netzordner werden mit „Dieser Ordner“ direkt durchsucht.", "Las demás carpetas de red se recorren directamente con «Esta carpeta».", "Le altre cartelle di rete si cercano direttamente con «Questa cartella»."],
    NetSlow => ["네트워크·클라우드 드라이브는 파일 목록(MFT)을 한 번에 읽을 수 없어 폴더를 하나씩 훑습니다. 그래서 색인 목록 작성에 시간이 걸리고 있습니다.", "Network and cloud drives offer no file table (MFT) to read at once, so folders are listed one by one. That is why indexing takes time.", "ネットワークやクラウドのドライブはファイル一覧 (MFT) を一括で読めないため、フォルダーを 1 つずつ調べます。インデックス作成に時間がかかっています。", "网络和云驱动器无法一次读取文件表 (MFT)，只能逐个扫描文件夹，因此编制索引需要一些时间。", "網路和雲端磁碟機無法一次讀取檔案表 (MFT)，只能逐一掃描資料夾，因此建立索引需要一些時間。", "Les lecteurs réseau et cloud n'ont pas de table de fichiers (MFT) lisible d'un coup : les dossiers sont parcourus un par un, ce qui prend du temps.", "Netz- und Cloudlaufwerke bieten keine Dateitabelle (MFT) zum Auslesen. Ordner werden einzeln gelesen, daher dauert es.", "Las unidades de red y nube no ofrecen una tabla de archivos (MFT): las carpetas se recorren una a una y por eso tarda.", "Le unità di rete e cloud non offrono una tabella dei file (MFT): le cartelle si leggono una a una, perciò serve tempo."],
    NetSeen => ["지금까지 폴더 약 {n}개를 훑었습니다", "About {n} folders listed so far", "これまでに約 {n} フォルダーを調べました", "目前已扫描约 {n} 个文件夹", "目前已掃描約 {n} 個資料夾", "Environ {n} dossiers parcourus jusqu'ici", "Bisher etwa {n} Ordner gelesen", "Unas {n} carpetas recorridas hasta ahora", "Circa {n} cartelle lette finora"],
    NetList => ["색인할 폴더", "Folders to index", "インデックスするフォルダー", "要编制索引的文件夹", "要建立索引的資料夾", "Dossiers à indexer", "Zu indizierende Ordner", "Carpetas para indexar", "Cartelle da indicizzare"],
    NetAdd => ["폴더 추가…", "Add folder…", "フォルダー追加…", "添加文件夹…", "新增資料夾…", "Ajouter…", "Hinzufügen…", "Añadir…", "Aggiungi…"],
    NetAddAll => ["연결된 드라이브 모두 추가", "Add all connected drives", "接続中のドライブをすべて追加", "添加所有已连接的驱动器", "新增所有已連線磁碟機", "Ajouter les lecteurs connectés", "Verbundene Laufwerke hinzuf.", "Añadir unidades conectadas", "Aggiungi unità collegate"],
    NoneFound => ["없음", "None", "なし", "无", "無", "Aucun", "Keine", "Ninguna", "Nessuna"],
    Reindex => ["지금 다시 색인", "Re-index now", "今すぐ再インデックス", "立即重建索引", "立即重建索引", "Réindexer", "Jetzt neu indizieren", "Reindexar ahora", "Reindicizza ora"],

    TourTitle => ["localChrome 둘러보기", "localChrome tour", "localChrome ツアー", "localChrome 导览", "localChrome 導覽", "Visite de localChrome", "localChrome-Tour", "Recorrido por localChrome", "Tour di localChrome"],
    Tour1T => ["폴더 트리", "Folder tree", "フォルダー ツリー", "文件夹树", "資料夾樹", "Arborescence", "Ordnerbaum", "Árbol de carpetas", "Albero delle cartelle"],
    Tour1B => ["왼쪽 폴더 트리를 열고 닫습니다 (Ctrl+B). 트리 오른쪽 경계선을 끌어 너비를 바꿉니다.", "Shows or hides the folder tree on the left (Ctrl+B). Drag its right edge to change the width.", "左のフォルダー ツリーを開閉します (Ctrl+B)。ツリーの右端をドラッグすると幅が変わります。", "打开或关闭左侧文件夹树 (Ctrl+B)。拖动其右边缘可调整宽度。", "開啟或關閉左側資料夾樹 (Ctrl+B)。拖曳其右邊緣可調整寬度。", "Affiche ou masque l'arborescence à gauche (Ctrl+B). Faites glisser son bord droit pour la redimensionner.", "Blendet den Ordnerbaum links ein oder aus (Strg+B). Den rechten Rand ziehen, um die Breite zu ändern.", "Muestra u oculta el árbol de carpetas (Ctrl+B). Arrastre su borde derecho para cambiar el ancho.", "Mostra o nasconde l'albero delle cartelle (Ctrl+B). Trascina il bordo destro per cambiarne la larghezza."],
    Tour2T => ["창 나누기", "Split view", "画面の分割", "分屏", "分割畫面", "Volets", "Bereiche", "Dividir la vista", "Dividi la vista"],
    Tour2B => ["화면을 1~4칸으로 나눕니다 (Alt+1~4). 칸 사이 경계선을 끌어 크기를 바꾸고, 두 번 클릭하면 똑같이 나뉩니다.", "Splits the window into 1 to 4 panes (Alt+1–4). Drag a divider to resize; double-click it to make the panes equal.", "画面を 1～4 個のペインに分割します (Alt+1～4)。境界線をドラッグで大きさを変え、ダブルクリックで均等にします。", "将窗口分为 1～4 个窗格 (Alt+1～4)。拖动分隔线调整大小，双击使窗格等分。", "將視窗分為 1～4 個窗格 (Alt+1～4)。拖曳分隔線調整大小，按兩下使窗格等分。", "Divise la fenêtre en 1 à 4 volets (Alt+1–4). Faites glisser un séparateur pour redimensionner ; double-cliquez pour égaliser.", "Teilt das Fenster in 1 bis 4 Bereiche (Alt+1–4). Trennlinie ziehen zum Anpassen, Doppelklick für gleiche Größen.", "Divide la ventana en 1 a 4 paneles (Alt+1–4). Arrastre un divisor para cambiar el tamaño; doble clic para igualarlos.", "Divide la finestra in 1–4 riquadri (Alt+1–4). Trascina un divisore per ridimensionare; doppio clic per uguagliarli."],
    Tour3T => ["칸마다 폴더 하나", "A folder in every pane", "ペインごとにフォルダー", "每个窗格一个文件夹", "每個窗格一個資料夾", "Un dossier par volet", "Ein Ordner pro Bereich", "Una carpeta en cada panel", "Una cartella per riquadro"],
    Tour3B => ["오른쪽 끝의 ×를 누르면 그 칸이 닫히고 나머지가 넓어집니다 (Ctrl+W). Ctrl+Shift+T로 다시 엽니다. 폴더 색은 깊을수록 진해집니다. 칸마다 탭을 여러 개 쓰려면 설정에서 켜세요.", "The × at the right end closes the pane, and the others share its room (Ctrl+W). Ctrl+Shift+T brings it back. The deeper a folder, the stronger its color. Settings can turn on several tabs per pane.", "右端の × でそのペインを閉じ、残りが広がります (Ctrl+W)。Ctrl+Shift+T で元に戻します。フォルダーの色は深いほど濃くなります。ペインごとに複数のタブを使うには設定でオンにします。", "单击右端的 × 可关闭该窗格，其余窗格随之变宽 (Ctrl+W)。Ctrl+Shift+T 可重新打开。文件夹层级越深，颜色越深。如需在每个窗格使用多个标签页，请在设置中开启。", "按右端的 × 可關閉該窗格，其餘窗格隨之變寬 (Ctrl+W)。Ctrl+Shift+T 可重新開啟。資料夾層級越深，顏色越深。如需在每個窗格使用多個索引標籤，請在設定中開啟。", "Le × à droite ferme le volet et les autres s'élargissent (Ctrl+W). Ctrl+Shift+T le rouvre. Plus un dossier est profond, plus sa couleur est soutenue. Les paramètres permettent plusieurs onglets par volet.", "Das × am rechten Ende schließt den Bereich, die anderen werden breiter (Strg+W). Strg+Umschalt+T holt ihn zurück. Je tiefer ein Ordner, desto kräftiger seine Farbe. Mehrere Tabs pro Bereich lassen sich in den Einstellungen einschalten.", "La × del extremo derecho cierra el panel y los demás se ensanchan (Ctrl+W). Ctrl+Shift+T lo recupera. Cuanto más profunda es una carpeta, más intenso es su color. En la configuración se pueden activar varias pestañas por panel.", "La × all'estremità destra chiude il riquadro e gli altri si allargano (Ctrl+W). Ctrl+Shift+T lo riapre. Più una cartella è profonda, più intenso è il suo colore. Dalle impostazioni si possono attivare più schede per riquadro."],
    Tour4T => ["주소창과 이동 버튼", "Address bar and buttons", "アドレス バーとボタン", "地址栏和按钮", "網址列和按鈕", "Barre d'adresse et boutons", "Adressleiste und Schaltflächen", "Barra de direcciones y botones", "Barra degli indirizzi e pulsanti"],
    Tour4B => ["왼쪽은 뒤로 · 앞으로 · 상위 폴더, 오른쪽은 새 폴더 · 보기 형식 · 새로 고침입니다. 버튼은 그 칸에만 작동합니다.", "Left: back, forward, up one folder. Right: new folder, view, refresh. The buttons act on their own pane only.", "左は戻る・進む・上のフォルダー、右は新しいフォルダー・表示形式・更新です。ボタンはそのペインにだけ働きます。", "左侧为后退、前进、上一级，右侧为新建文件夹、视图、刷新。按钮只作用于所在窗格。", "左側為返回、前進、上一層，右側為新增資料夾、檢視、重新整理。按鈕只作用於所在窗格。", "À gauche : précédent, suivant, dossier parent. À droite : nouveau dossier, affichage, actualiser. Les boutons n'agissent que sur leur volet.", "Links: zurück, vorwärts, übergeordneter Ordner. Rechts: neuer Ordner, Ansicht, aktualisieren. Die Schaltflächen wirken nur auf ihren Bereich.", "Izquierda: atrás, adelante, carpeta superior. Derecha: nueva carpeta, vista, actualizar. Los botones actúan solo en su panel.", "A sinistra: indietro, avanti, cartella superiore. A destra: nuova cartella, visualizza, aggiorna. I pulsanti agiscono solo sul proprio riquadro."],
    Tour5T => ["파일 검색", "File search", "ファイル検索", "文件搜索", "檔案搜尋", "Recherche de fichiers", "Dateisuche", "Búsqueda de archivos", "Ricerca file"],
    Tour5B => ["검색창을 엽니다 (Ctrl+Shift+F). pdf · docx 같은 칩으로 형식을 거르고, 결과는 '파일 위치 폴더 열기'로 원하는 칸에 띄웁니다. 검색칸 오른쪽 Aa · ab · .*는 대소문자 · 단어 단위 · 정규식, 'PC 전역'을 누르면 '이 폴더'로 바뀌어 지금 칸의 폴더 안에서만 찾습니다. *.dwg 같은 와일드카드도 됩니다. 네트워크 드라이브를 색인하는 동안 이 버튼에 도는 표시가 나타납니다.",
               "Opens the search panel (Ctrl+Shift+F). Filter by type with chips such as pdf or docx, and open a result in any pane with 'Open file location'. Aa, ab and .* match case, whole words and regular expressions; click 'Whole PC' to switch to 'This folder' and search only the current pane's folder. Wildcards such as *.dwg work too. A spinning mark on this button means network drives are being indexed.",
               "検索パネルを開きます (Ctrl+Shift+F)。pdf や docx などのチップで種類を絞り、結果は「ファイルの場所を開く」で好きなペインに表示します。Aa・ab・.* は大文字と小文字の区別・単語単位・正規表現、「PC 全体」を押すと「このフォルダー」に切り替わり、現在のペインのフォルダー内だけを検索します。*.dwg のようなワイルドカードも使えます。ネットワーク ドライブのインデックス中はこのボタンに回転マークが出ます。",
               "打开搜索面板 (Ctrl+Shift+F)。用 pdf、docx 等标签筛选类型，并用“打开文件所在位置”在任意窗格中打开结果。Aa、ab、.* 分别为区分大小写、全字匹配和正则表达式；点击“整台电脑”切换为“此文件夹”，只在当前窗格的文件夹中搜索。也支持 *.dwg 这样的通配符。为网络驱动器编制索引时，此按钮上会显示旋转标记。",
               "開啟搜尋面板 (Ctrl+Shift+F)。用 pdf、docx 等標籤篩選類型，並用「開啟檔案位置」在任一窗格開啟結果。Aa、ab、.* 分別為區分大小寫、全字拼寫須相符和規則運算式；按一下「整台電腦」切換為「此資料夾」，只在目前窗格的資料夾中搜尋。也支援 *.dwg 這類萬用字元。為網路磁碟機建立索引時，此按鈕會顯示旋轉標記。",
               "Ouvre le panneau de recherche (Ctrl+Maj+F). Filtrez par type avec des puces comme pdf ou docx, et ouvrez un résultat dans un volet avec « Ouvrir l'emplacement ». Aa, ab et .* : respect de la casse, mot entier et expressions régulières ; « Tout le PC » bascule sur « Ce dossier » pour limiter la recherche au dossier du volet. Les jokers comme *.dwg fonctionnent aussi. Une icône qui tourne sur ce bouton signale l'indexation des lecteurs réseau.",
               "Öffnet die Suche (Strg+Umschalt+F). Mit Chips wie pdf oder docx nach Typ filtern und ein Ergebnis über „Dateispeicherort öffnen“ in einem Bereich anzeigen. Aa, ab und .*: Groß-/Kleinschreibung, ganzes Wort und reguläre Ausdrücke; „Ganzer PC“ wechselt per Klick zu „Dieser Ordner“ und sucht dann nur im Ordner des aktuellen Bereichs. Platzhalter wie *.dwg gehen auch. Ein drehendes Zeichen auf dieser Schaltfläche bedeutet, dass Netzlaufwerke indiziert werden.",
               "Abre el panel de búsqueda (Ctrl+Mayús+F). Filtre por tipo con etiquetas como pdf o docx y abra un resultado en cualquier panel con «Abrir ubicación». Aa, ab y .* distinguen mayúsculas, palabras completas y expresiones regulares; «Todo el PC» cambia a «Esta carpeta» para buscar solo en la carpeta del panel actual. También funcionan comodines como *.dwg. Un icono girando en este botón indica que se están indexando unidades de red.",
               "Apre il pannello di ricerca (Ctrl+Maiusc+F). Filtra per tipo con etichette come pdf o docx e apri un risultato in un riquadro con «Apri percorso file». Aa, ab e .* distinguono maiuscole, parole intere ed espressioni regolari; «Tutto il PC» passa a «Questa cartella» per cercare solo nella cartella del riquadro attivo. Funzionano anche caratteri jolly come *.dwg. Un'icona che gira su questo pulsante indica l'indicizzazione delle unità di rete."],
    TourWordsT => ["검색어 조합하기", "Combining search words", "検索語の組み合わせ", "组合搜索词", "組合搜尋詞", "Combiner les mots", "Suchwörter kombinieren", "Combinar palabras", "Combinare le parole"],
    TourWordsB => ["단어를 띄어 쓰면 모두 들어간 이름만 찾습니다.\n\n배관 해석  =  둘 다 포함\n배관 | 해석  =  하나라도 포함\n배관 !초안  =  '초안'은 제외\n\"배관 해석\"  =  붙은 문구 그대로\npath:과제 배관  =  폴더 경로에서도 찾기\n\n정규식(.*)을 켜면 띄어쓰기도 글자 그대로 찾습니다.",
               "Words separated by spaces must all be in the name.\n\npipe report  =  both words\npipe | report  =  either word\npipe !draft  =  without 'draft'\n\"pipe report\"  =  the exact phrase\npath:project pipe  =  looks in the folder path too\n\nWith regular expressions (.*) on, a space is just a space.",
               "空白で区切った単語をすべて含む名前だけを探します。\n\n配管 解析  =  両方を含む\n配管 | 解析  =  どちらかを含む\n配管 !下書き  =  「下書き」を除く\n\"配管 解析\"  =  語句どおり\npath:案件 配管  =  フォルダーのパスも対象\n\n正規表現 (.*) をオンにすると、空白も文字として扱います。",
               "用空格分开的词必须全部出现在名称中。\n\n管道 分析  =  两个词都包含\n管道 | 分析  =  包含任意一个\n管道 !草稿  =  排除“草稿”\n\"管道 分析\"  =  完整短语\npath:项目 管道  =  也查找文件夹路径\n\n开启正则表达式 (.*) 后，空格按普通字符处理。",
               "用空格分開的詞必須全部出現在名稱中。\n\n管線 分析  =  兩個詞都包含\n管線 | 分析  =  包含任一個\n管線 !草稿  =  排除「草稿」\n\"管線 分析\"  =  完整片語\npath:專案 管線  =  也搜尋資料夾路徑\n\n開啟規則運算式 (.*) 後，空格視為一般字元。",
               "Les mots séparés par une espace doivent tous figurer dans le nom.\n\ntuyau rapport  =  les deux mots\ntuyau | rapport  =  l'un ou l'autre\ntuyau !brouillon  =  sans « brouillon »\n\"tuyau rapport\"  =  l'expression exacte\npath:projet tuyau  =  cherche aussi dans le chemin\n\nAvec les expressions régulières (.*), l'espace est un caractère comme un autre.",
               "Durch Leerzeichen getrennte Wörter müssen alle im Namen stehen.\n\nRohr Bericht  =  beide Wörter\nRohr | Bericht  =  eines von beiden\nRohr !Entwurf  =  ohne „Entwurf“\n\"Rohr Bericht\"  =  genaue Wortfolge\npath:Projekt Rohr  =  sucht auch im Ordnerpfad\n\nMit regulären Ausdrücken (.*) zählt das Leerzeichen als normales Zeichen.",
               "Las palabras separadas por espacios deben estar todas en el nombre.\n\ntubo informe  =  las dos palabras\ntubo | informe  =  una u otra\ntubo !borrador  =  sin «borrador»\n\"tubo informe\"  =  la frase exacta\npath:proyecto tubo  =  busca también en la ruta\n\nCon las expresiones regulares (.*), el espacio es un carácter más.",
               "Le parole separate da spazi devono essere tutte nel nome.\n\ntubo rapporto  =  entrambe le parole\ntubo | rapporto  =  una delle due\ntubo !bozza  =  senza «bozza»\n\"tubo rapporto\"  =  la frase esatta\npath:progetto tubo  =  cerca anche nel percorso\n\nCon le espressioni regolari (.*), lo spazio è un carattere come gli altri."],
    Tour6T => ["도움말과 설정", "Help and settings", "ヘルプと設定", "帮助和设置", "說明與設定", "Aide et paramètres", "Hilfe und Einstellungen", "Ayuda y configuración", "Guida e impostazioni"],
    Tour6B => ["? 버튼으로 이 안내를 다시 봅니다. 톱니바퀴에서 색상 테마, 파일 검색 범위, 언어, 성능을 바꿉니다.", "The ? button shows this tour again. The gear opens settings for the theme, the search scope and the language.", "? ボタンでこのツアーをもう一度見られます。歯車ではテーマ、検索範囲、言語を変更できます。", "点击 ? 按钮可再次查看本导览。齿轮按钮可更改主题、搜索范围和语言。", "按 ? 按鈕可再次檢視本導覽。齒輪按鈕可變更佈景主題、搜尋範圍和語言。", "Le bouton ? relance cette visite. La roue dentée ouvre les paramètres : thème, étendue de la recherche et langue.", "Mit ? startet diese Tour erneut. Das Zahnrad öffnet die Einstellungen für Farbschema, Suchbereich und Sprache.", "El botón ? vuelve a mostrar este recorrido. El engranaje abre la configuración del tema, el ámbito de búsqueda y el idioma.", "Il pulsante ? mostra di nuovo questo tour. L'ingranaggio apre le impostazioni di tema, ambito di ricerca e lingua."],
    Tour7T => ["가볍게 쓰려면", "For a lighter feel", "軽く使うには", "想用得更轻快", "想用得更輕快", "Pour plus de légèreté", "Für ein leichteres Gefühl", "Para un uso más ligero", "Per un uso più leggero"],
    Tour7B => ["저사양 PC이거나 가볍게 쓰고 싶으시면 톱니바퀴 > 성능에서 애니메이션 옵션을 꺼 주세요. 화면 분할, 패널, 설정 창이 움직임 없이 바로 바뀝니다.", "On a low-end PC, or for a lighter feel, turn Animations off under the gear > Performance. Panes, panels and the settings window then change at once, without motion.", "低スペックの PC や軽く使いたい場合は、歯車 > パフォーマンスでアニメーションをオフにしてください。分割、パネル、設定ウィンドウが動きなしですぐに切り替わります。", "如果电脑配置较低或希望更轻快，请在齿轮 > 性能中关闭动画。分屏、面板和设置窗口将立即切换，不再有动画。", "如果電腦規格較低或想要更輕快，請在齒輪 > 效能中關閉動畫。分割、面板和設定視窗會立即切換，不再有動畫。", "Sur un PC peu puissant, ou pour plus de légèreté, désactivez les animations dans la roue dentée > Performances. Volets, panneaux et paramètres changent alors aussitôt, sans mouvement.", "Auf einem schwachen PC oder für ein leichteres Gefühl Animationen unter Zahnrad > Leistung ausschalten. Bereiche, Leisten und Einstellungen wechseln dann sofort, ohne Bewegung.", "En un PC poco potente, o para un uso más ligero, desactiva las animaciones en el engranaje > Rendimiento. Paneles y configuración cambian al instante, sin movimiento.", "Su un PC poco potente, o per un uso più leggero, disattiva le animazioni da ingranaggio > Prestazioni. Riquadri, pannelli e impostazioni cambiano subito, senza movimento."],
    Skip => ["건너뛰기", "Skip", "スキップ", "跳过", "略過", "Passer", "Überspringen", "Omitir", "Salta"],
    Prev => ["이전", "Back", "戻る", "上一步", "上一步", "Précédent", "Zurück", "Anterior", "Indietro"],
    Next => ["다음", "Next", "次へ", "下一步", "下一步", "Suivant", "Weiter", "Siguiente", "Avanti"],
    Done => ["완료", "Done", "完了", "完成", "完成", "Terminé", "Fertig", "Listo", "Fine"],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_language_ids_map_to_languages() {
        assert_eq!(from_langid(0x0412), Lang::Ko);
        assert_eq!(from_langid(0x0409), Lang::En);
        assert_eq!(from_langid(0x0411), Lang::Ja);
        assert_eq!(from_langid(0x0804), Lang::ZhHans);
        assert_eq!(from_langid(0x0404), Lang::ZhHant);
        assert_eq!(from_langid(0x0c04), Lang::ZhHant);
        assert_eq!(from_langid(0x040c), Lang::Fr);
        assert_eq!(from_langid(0x0407), Lang::De);
        assert_eq!(from_langid(0x0c0a), Lang::Es);
        assert_eq!(from_langid(0x0410), Lang::It);
        assert_eq!(from_langid(0x0419), Lang::En);
    }

    #[test]
    fn codes_round_trip_and_every_text_is_filled() {
        for (l, c, _) in LANGS {
            assert_eq!(from_code(c), Some(l));
            assert_eq!(code(l), c);
        }
        assert!(TABLE.iter().flatten().all(|s| !s.is_empty()));
        // placeholders survive translation
        for t in [T::TipSplit, T::Count, T::PaneN, T::InFolder, T::WalkOn, T::WalkDone, T::WalkUnread, T::NetSeen, T::KeyTaken, T::PresetAsk] {
            let marks = |s: &str| (s.matches("{n}").count(), s.matches("{name}").count());
            assert!(TABLE[t as usize].iter().all(|s| marks(s) == marks(TABLE[t as usize][0])), "{t:?}");
        }
    }
}
