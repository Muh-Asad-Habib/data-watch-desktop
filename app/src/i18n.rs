//! UI translations. Every entry has exactly one string per language in `LANGS`
//! order; the array type makes a missing translation a compile error.

use crate::L;

/// Native language names, in index order (also the config value).
pub const LANGS: [&str; 10] = [
    "English",
    "Bahasa Indonesia",
    "Bahasa Melayu",
    "Español",
    "Português",
    "Français",
    "Deutsch",
    "Русский",
    "中文 (简体)",
    "日本語",
];
const N: usize = LANGS.len();

/// Locale prefixes matching `LANGS` (index 0 is the fallback).
const LOCALES: [&[&str]; N] = [&["en"], &["id", "in"], &["ms"], &["es"], &["pt"], &["fr"], &["de"], &["ru"], &["zh"], &["ja"]];

pub fn from_locale(loc: &str) -> i32 {
    let loc = loc.to_ascii_lowercase();
    let primary = loc.split(['-', '_', '.']).next().unwrap_or("");
    LOCALES.iter().position(|p| p.contains(&primary)).unwrap_or(0) as i32
}

macro_rules! table {
    (
        ui { $($k:ident / $set:ident: [$($u:expr),+ $(,)?],)* }
        rust { $($r:ident: [$($v:expr),+ $(,)?],)* }
    ) => {
        pub struct Tr {
            $(pub $k: &'static str,)*
            $(pub $r: &'static str,)*
        }

        pub fn tr(lang: i32) -> Tr {
            let i = (lang.max(0) as usize).min(N - 1);
            Tr {
                $($k: { let a: [&'static str; N] = [$($u),+]; a[i] },)*
                $($r: { let a: [&'static str; N] = [$($v),+]; a[i] },)*
            }
        }

        /// Pushes all UI strings into a window's `L` global.
        pub fn apply(l: &L<'_>, t: &Tr) {
            $(l.$set(t.$k.into());)*
        }

        #[cfg(test)]
        pub fn all(t: &Tr) -> Vec<&'static str> {
            vec![$(t.$k,)* $(t.$r,)*]
        }
    };
}

//            English | Indonesia | Melayu | Español | Português | Français | Deutsch | Русский | 中文 | 日本語
table! {
ui {
    overview / set_overview: ["Overview", "Ringkasan", "Gambaran", "Resumen", "Visão geral", "Aperçu", "Übersicht", "Обзор", "概览", "概要"],
    apps / set_apps: ["Apps", "Aplikasi", "Aplikasi", "Aplicaciones", "Aplicativos", "Applications", "Apps", "Приложения", "应用", "アプリ"],
    networks / set_networks: ["Networks", "Jaringan", "Rangkaian", "Redes", "Redes", "Réseaux", "Netzwerke", "Сети", "网络", "ネットワーク"],
    settings / set_settings: ["Settings", "Pengaturan", "Tetapan", "Ajustes", "Configurações", "Paramètres", "Einstellungen", "Настройки", "设置", "設定"],
    today / set_today: ["Today", "Hari ini", "Hari ini", "Hoy", "Hoje", "Aujourd'hui", "Heute", "Сегодня", "今天", "今日"],
    per_day / set_per_day: ["Per day", "Per hari", "Setiap hari", "Por día", "Por dia", "Par jour", "Pro Tag", "По дням", "按天", "日別"],
    last7 / set_last7: ["Last 7 days", "7 hari terakhir", "7 hari lepas", "Últimos 7 días", "Últimos 7 dias", "7 derniers jours", "Letzte 7 Tage", "Последние 7 дней", "最近 7 天", "過去 7 日間"],
    last30 / set_last30: ["Last 30 days", "30 hari terakhir", "30 hari lepas", "Últimos 30 días", "Últimos 30 dias", "30 derniers jours", "Letzte 30 Tage", "Последние 30 дней", "最近 30 天", "過去 30 日間"],
    last90 / set_last90: ["Last 90 days", "90 hari terakhir", "90 hari lepas", "Últimos 90 días", "Últimos 90 dias", "90 derniers jours", "Letzte 90 Tage", "Последние 90 дней", "最近 90 天", "過去 90 日間"],
    pick_hint / set_pick_hint: [
        "Click a bar to see that day", "Klik batang untuk melihat rincian hari itu", "Klik bar untuk melihat hari itu",
        "Haz clic en una barra para ver ese día", "Clique numa barra para ver esse dia", "Cliquez sur une barre pour voir ce jour",
        "Balken anklicken, um den Tag zu sehen", "Нажмите на столбец, чтобы открыть день", "点击柱状条查看当天", "バーをクリックしてその日を表示",
    ],
    peak / set_peak: ["Peak", "Puncak", "Puncak", "Pico", "Pico", "Pic", "Spitze", "Пик", "峰值", "ピーク"],
    month / set_month: ["This month", "Bulan ini", "Bulan ini", "Este mes", "Este mês", "Ce mois-ci", "Dieser Monat", "Этот месяц", "本月", "今月"],
    total / set_total: ["Total usage", "Total pemakaian", "Jumlah penggunaan", "Uso total", "Uso total", "Utilisation totale", "Gesamtnutzung", "Всего", "总用量", "合計使用量"],
    download / set_download: ["Download", "Unduh", "Muat turun", "Descarga", "Download", "Téléchargement", "Download", "Загрузка", "下载", "ダウンロード"],
    upload / set_upload: ["Upload", "Unggah", "Muat naik", "Subida", "Upload", "Envoi", "Upload", "Отдача", "上传", "アップロード"],
    now / set_now: ["Now", "Sekarang", "Sekarang", "Ahora", "Agora", "Maintenant", "Jetzt", "Сейчас", "当前", "現在"],
    by_type / set_by_type: ["By network type", "Per jenis jaringan", "Mengikut jenis rangkaian", "Por tipo de red", "Por tipo de rede", "Par type de réseau", "Nach Netzwerktyp", "По типу сети", "按网络类型", "ネットワーク種別"],
    top_apps / set_top_apps: ["Top apps", "Aplikasi teratas", "Aplikasi teratas", "Apps principales", "Principais apps", "Applications principales", "Top-Apps", "Топ приложений", "热门应用", "上位アプリ"],
    top_nets / set_top_nets: ["Top networks", "Jaringan teratas", "Rangkaian teratas", "Redes principales", "Principais redes", "Réseaux principaux", "Top-Netzwerke", "Топ сетей", "热门网络", "上位ネットワーク"],
    all_nets / set_all_nets: ["All networks", "Semua jaringan", "Semua rangkaian", "Todas las redes", "Todas as redes", "Tous les réseaux", "Alle Netzwerke", "Все сети", "所有网络", "すべてのネットワーク"],
    no_data / set_no_data: ["No data yet", "Belum ada data", "Belum ada data", "Aún no hay datos", "Ainda sem dados", "Pas encore de données", "Noch keine Daten", "Данных пока нет", "暂无数据", "データがまだありません"],
    offline / set_offline: [
        "The Data Watch service is not running. Re-run the installer or: data-watch-daemon install (as admin/root).",
        "Layanan Data Watch tidak berjalan. Jalankan installer lagi atau: data-watch-daemon install (sebagai admin/root).",
        "Perkhidmatan Data Watch tidak berjalan. Jalankan semula pemasang atau: data-watch-daemon install (sebagai admin/root).",
        "El servicio Data Watch no se está ejecutando. Vuelve a ejecutar el instalador o: data-watch-daemon install (como admin/root).",
        "O serviço Data Watch não está em execução. Execute o instalador novamente ou: data-watch-daemon install (como admin/root).",
        "Le service Data Watch n'est pas lancé. Relancez l'installateur ou : data-watch-daemon install (en admin/root).",
        "Der Data-Watch-Dienst läuft nicht. Installationsprogramm erneut ausführen oder: data-watch-daemon install (als Admin/root).",
        "Служба Data Watch не запущена. Запустите установщик снова или: data-watch-daemon install (от имени администратора/root).",
        "Data Watch 服务未运行。请重新运行安装程序或执行：data-watch-daemon install（需管理员/root）。",
        "Data Watch サービスが実行されていません。インストーラーを再実行するか、data-watch-daemon install（管理者/root）を実行してください。",
    ],
    not_collecting / set_not_collecting: [
        "The service cannot capture traffic: ", "Layanan tidak bisa merekam trafik: ", "Perkhidmatan tidak dapat merekod trafik: ",
        "El servicio no puede capturar tráfico: ", "O serviço não consegue capturar o tráfego: ", "Le service ne peut pas capturer le trafic : ",
        "Der Dienst kann keinen Datenverkehr erfassen: ", "Служба не может перехватывать трафик: ", "服务无法捕获流量：", "サービスが通信を取得できません：",
    ],
    not_connected / set_not_connected: ["Not connected", "Tidak terhubung", "Tidak bersambung", "Sin conexión", "Desconectado", "Non connecté", "Nicht verbunden", "Нет подключения", "未连接", "未接続"],
    general / set_general: ["General", "Umum", "Umum", "General", "Geral", "Général", "Allgemein", "Общие", "常规", "一般"],
    appearance / set_appearance: ["Appearance", "Tampilan", "Paparan", "Apariencia", "Aparência", "Apparence", "Darstellung", "Оформление", "外观", "外観"],
    language / set_language: ["Language", "Bahasa", "Bahasa", "Idioma", "Idioma", "Langue", "Sprache", "Язык", "语言", "言語"],
    theme / set_theme: ["Theme", "Tema", "Tema", "Tema", "Tema", "Thème", "Design", "Тема", "主题", "テーマ"],
    theme_system / set_theme_system: ["Follow system", "Ikuti sistem", "Ikut sistem", "Según el sistema", "Seguir o sistema", "Suivre le système", "Systemeinstellung", "Как в системе", "跟随系统", "システムに合わせる"],
    theme_light / set_theme_light: ["Light", "Terang", "Cerah", "Claro", "Claro", "Clair", "Hell", "Светлая", "浅色", "ライト"],
    theme_dark / set_theme_dark: ["Dark", "Gelap", "Gelap", "Oscuro", "Escuro", "Sombre", "Dunkel", "Тёмная", "深色", "ダーク"],
    autostart / set_autostart: ["Start at login", "Jalankan saat login", "Mula semasa log masuk", "Iniciar al iniciar sesión", "Iniciar com o sistema", "Lancer à l'ouverture de session", "Bei Anmeldung starten", "Запускать при входе", "登录时启动", "ログイン時に起動"],
    widget / set_widget: ["Desktop widget", "Widget desktop", "Widget desktop", "Widget de escritorio", "Widget da área de trabalho", "Widget de bureau", "Desktop-Widget", "Виджет рабочего стола", "桌面小组件", "デスクトップウィジェット"],
    widget_hint / set_widget_hint: [
        "Small meter on the desktop, shown only when enabled. Drag to move, double-click to open, X to close.",
        "Meter kecil di desktop, hanya tampil jika diaktifkan. Seret untuk memindah, klik dua kali untuk membuka, tombol X untuk menutup.",
        "Meter kecil di desktop, dipaparkan hanya apabila didayakan. Seret untuk alih, klik dua kali untuk buka, X untuk tutup.",
        "Pequeño medidor en el escritorio, visible solo si está activado. Arrastra para mover, doble clic para abrir, X para cerrar.",
        "Pequeno medidor na área de trabalho, exibido apenas quando ativado. Arraste para mover, clique duas vezes para abrir, X para fechar.",
        "Petit compteur sur le bureau, affiché uniquement s'il est activé. Glissez pour déplacer, double-clic pour ouvrir, X pour fermer.",
        "Kleine Anzeige auf dem Desktop, nur sichtbar wenn aktiviert. Ziehen zum Verschieben, Doppelklick zum Öffnen, X zum Schließen.",
        "Небольшой индикатор на рабочем столе, виден только если включён. Перетащите для перемещения, двойной щелчок — открыть, X — закрыть.",
        "桌面上的小型流量表，仅在启用时显示。拖动可移动，双击打开，X 关闭。",
        "デスクトップ上の小さなメーター。有効時のみ表示。ドラッグで移動、ダブルクリックで開く、X で閉じる。",
    ],
    rename / set_rename: ["Rename", "Ganti nama", "Namakan semula", "Renombrar", "Renomear", "Renommer", "Umbenennen", "Переименовать", "重命名", "名前を変更"],
    cancel / set_cancel: ["Cancel", "Batal", "Batal", "Cancelar", "Cancelar", "Annuler", "Abbrechen", "Отмена", "取消", "キャンセル"],
    rename_hint / set_rename_hint: [
        "New name, Enter to save (empty = original)", "Nama baru, Enter untuk simpan (kosong = asli)", "Nama baharu, Enter untuk simpan (kosong = asal)",
        "Nuevo nombre, Enter para guardar (vacío = original)", "Novo nome, Enter para salvar (vazio = original)", "Nouveau nom, Entrée pour enregistrer (vide = original)",
        "Neuer Name, Enter zum Speichern (leer = Original)", "Новое имя, Enter — сохранить (пусто = исходное)", "新名称，按 Enter 保存（留空 = 原名）", "新しい名前、Enter で保存（空 = 元の名前）",
    ],
    last_seen / set_last_seen: ["Last seen", "Terakhir", "Kali terakhir", "Visto por última vez", "Visto por último", "Vu pour la dernière fois", "Zuletzt gesehen", "Последний раз", "上次连接", "最終接続"],
    connected / set_connected: ["Connected", "Terhubung", "Bersambung", "Conectado", "Conectado", "Connecté", "Verbunden", "Подключено", "已连接", "接続中"],
    open / set_open: ["Open Data Watch", "Buka Data Watch", "Buka Data Watch", "Abrir Data Watch", "Abrir Data Watch", "Ouvrir Data Watch", "Data Watch öffnen", "Открыть Data Watch", "打开 Data Watch", "Data Watch を開く"],
    show_widget / set_show_widget: ["Show widget", "Tampilkan widget", "Tunjukkan widget", "Mostrar widget", "Mostrar widget", "Afficher le widget", "Widget anzeigen", "Показать виджет", "显示小组件", "ウィジェットを表示"],
    hide_widget / set_hide_widget: ["Hide widget", "Sembunyikan widget", "Sembunyikan widget", "Ocultar widget", "Ocultar widget", "Masquer le widget", "Widget ausblenden", "Скрыть виджет", "隐藏小组件", "ウィジェットを非表示"],
    quit / set_quit: ["Quit", "Keluar", "Keluar", "Salir", "Sair", "Quitter", "Beenden", "Выход", "退出", "終了"],
    usage / set_usage: ["Usage", "Pemakaian", "Penggunaan", "Uso", "Uso", "Utilisation", "Nutzung", "Использование", "用量", "使用量"],
    service / set_service: ["Service", "Layanan", "Perkhidmatan", "Servicio", "Serviço", "Service", "Dienst", "Служба", "服务", "サービス"],
    about / set_about: ["About", "Tentang", "Perihal", "Acerca de", "Sobre", "À propos", "Über", "О программе", "关于", "情報"],
    apps_hint / set_apps_hint: [
        "Background = data used while the app was not the focused window.",
        "Latar belakang = data yang dipakai saat aplikasi tidak sedang aktif di depan.",
        "Latar belakang = data digunakan semasa aplikasi tidak berada di hadapan.",
        "Segundo plano = datos usados mientras la app no era la ventana activa.",
        "Segundo plano = dados usados enquanto o app não era a janela ativa.",
        "Arrière-plan = données utilisées quand l'app n'était pas la fenêtre active.",
        "Hintergrund = Daten, während die App nicht im Vordergrund war.",
        "Фон = данные, использованные, пока приложение не было активным окном.",
        "后台 = 应用不在前台窗口时使用的数据。",
        "バックグラウンド = アプリが前面にないときに使用したデータ。",
    ],
    show_all / set_show_all: ["Show all", "Lihat semua", "Lihat semua", "Ver todo", "Ver tudo", "Tout afficher", "Alle anzeigen", "Показать все", "查看全部", "すべて表示"],
    show_less / set_show_less: ["Show less", "Tampilkan lebih sedikit", "Tunjuk kurang", "Ver menos", "Ver menos", "Afficher moins", "Weniger anzeigen", "Свернуть", "收起", "折りたたむ"],
}
rust {
    yesterday: ["Yesterday", "Kemarin", "Semalam", "Ayer", "Ontem", "Hier", "Gestern", "Вчера", "昨天", "昨日"],
    background: ["background", "latar belakang", "latar belakang", "segundo plano", "segundo plano", "arrière-plan", "Hintergrund", "фон", "后台", "バックグラウンド"],
    cellular: ["Tethering/Cellular", "Tethering/Seluler", "Tethering/Selular", "Anclaje/Móvil", "Ancoragem/Celular", "Partage/Cellulaire", "Tethering/Mobilfunk", "Модем/Мобильная", "网络共享/蜂窝", "テザリング/モバイル"],
    other: ["Other", "Lainnya", "Lain-lain", "Otra", "Outra", "Autre", "Andere", "Другое", "其他", "その他"],
    weekdays: [
        "Mon Tue Wed Thu Fri Sat Sun", "Sen Sel Rab Kam Jum Sab Min", "Isn Sel Rab Kha Jum Sab Ahd", "lun mar mié jue vie sáb dom",
        "seg ter qua qui sex sáb dom", "lun. mar. mer. jeu. ven. sam. dim.", "Mo Di Mi Do Fr Sa So", "Пн Вт Ср Чт Пт Сб Вс",
        "周一 周二 周三 周四 周五 周六 周日", "月 火 水 木 金 土 日",
    ],
    service_name: ["Data Watch service", "Layanan Data Watch", "Perkhidmatan Data Watch", "Servicio Data Watch", "Serviço Data Watch", "Service Data Watch", "Data-Watch-Dienst", "Служба Data Watch", "Data Watch 服务", "Data Watch サービス"],
}
}

impl Tr {
    /// Short weekday name, Monday = 0.
    pub fn weekday(&self, i: usize) -> &'static str {
        self.weekdays.split(' ').nth(i).unwrap_or("")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_is_complete() {
        for lang in 0..N as i32 {
            let t = tr(lang);
            assert!(all(&t).iter().all(|s| !s.trim().is_empty()), "empty string in {}", LANGS[lang as usize]);
            assert_eq!(t.weekdays.split(' ').count(), 7, "weekdays in {}", LANGS[lang as usize]);
        }
    }

    #[test]
    fn locale_detection() {
        assert_eq!(from_locale("id-ID"), 1);
        assert_eq!(from_locale("in_ID.UTF-8"), 1);
        assert_eq!(from_locale("ms-MY"), 2);
        assert_eq!(from_locale("pt_BR"), 4);
        assert_eq!(from_locale("zh-Hans-CN"), 8);
        assert_eq!(from_locale("ja-JP"), 9);
        assert_eq!(from_locale("nl-NL"), 0);
        assert_eq!(from_locale(""), 0);
    }

    #[test]
    fn out_of_range_falls_back() {
        assert_eq!(tr(99).overview, tr(N as i32 - 1).overview);
        assert_eq!(tr(-1).overview, "Overview");
    }
}
