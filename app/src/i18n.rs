//! UI translations. Every entry has exactly one string per language in `LANGS`
//! order; the array type makes a missing translation a compile error.

use crate::L;

/// Native language names, in index order (also the config value).
pub const LANGS: [&str; 25] = [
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
    "العربية",
    "فارسی",
    "اردو",
    "עברית",
    "हिन्दी",
    "বাংলা",
    "한국어",
    "Türkçe",
    "Italiano",
    "Tiếng Việt",
    "ไทย",
    "Polski",
    "Українська",
    "Nederlands",
    "Filipino",
];
const N: usize = LANGS.len();

/// Locale prefixes matching `LANGS` (index 0 is the fallback).
const LOCALES: [&[&str]; N] = [
    &["en"],
    &["id", "in"],
    &["ms"],
    &["es"],
    &["pt"],
    &["fr"],
    &["de"],
    &["ru"],
    &["zh"],
    &["ja"],
    &["ar"],
    &["fa"],
    &["ur"],
    &["he", "iw"],
    &["hi"],
    &["bn"],
    &["ko"],
    &["tr"],
    &["it"],
    &["vi"],
    &["th"],
    &["pl"],
    &["uk"],
    &["nl"],
    &["fil", "tl"],
];

pub fn from_locale(loc: &str) -> i32 {
    let loc = loc.to_ascii_lowercase();
    let primary = loc.split(['-', '_', '.']).next().unwrap_or("");
    LOCALES.iter().position(|p| p.contains(&primary)).unwrap_or(0) as i32
}

/// ISO code of a language index (e.g. `"id"`).
pub fn code(lang: i32) -> &'static str {
    LOCALES[(lang.max(0) as usize).min(N - 1)][0]
}

/// Whether the language is written right-to-left (the UI is mirrored for it).
pub fn is_rtl(lang: i32) -> bool {
    matches!(code(lang), "ar" | "fa" | "ur" | "he")
}

/// Han glyphs differ per locale and the system fallback may pick a font that
/// lacks them (e.g. a Japanese font for Simplified Chinese), so CJK languages
/// get an explicit family. Empty means the platform default.
pub fn font_for(lang: i32) -> &'static str {
    let (win, mac, linux) = match code(lang) {
        "zh" => ("Microsoft YaHei UI", "PingFang SC", "Noto Sans CJK SC"),
        "ja" => ("Yu Gothic UI", "Hiragino Sans", "Noto Sans CJK JP"),
        "ko" => ("Malgun Gothic", "Apple SD Gothic Neo", "Noto Sans CJK KR"),
        _ => return "",
    };
    if cfg!(windows) {
        win
    } else if cfg!(target_os = "macos") {
        mac
    } else {
        linux
    }
}

macro_rules! table {
    (
        ui { $($k:ident / $set:ident: [$($u:expr),+ $(,)?],)* }
        rust { $($r:ident: [$($v:expr),+ $(,)?],)* }
    ) => {
        pub struct Tr {
            $(pub $k: &'static str,)*
            $(pub $r: &'static str,)*
            pub rtl: bool,
            pub font: &'static str,
        }

        pub fn tr(lang: i32) -> Tr {
            let i = (lang.max(0) as usize).min(N - 1);
            Tr {
                $($k: { let a: [&'static str; N] = [$($u),+]; a[i] },)*
                $($r: { let a: [&'static str; N] = [$($v),+]; a[i] },)*
                rtl: is_rtl(i as i32),
                font: font_for(i as i32),
            }
        }

        /// Pushes all UI strings into a window's `L` global.
        pub fn apply(l: &L<'_>, t: &Tr) {
            $(l.$set(t.$k.into());)*
            l.set_rtl(t.rtl);
            l.set_font(t.font.into());
        }

        #[cfg(test)]
        pub fn all(t: &Tr) -> Vec<&'static str> {
            vec![$(t.$k,)* $(t.$r,)*]
        }
    };
}

table! {
ui {
    overview / set_overview: [
        "Overview", // en
        "Ringkasan", // id
        "Gambaran", // ms
        "Resumen", // es
        "Visão geral", // pt
        "Aperçu", // fr
        "Übersicht", // de
        "Обзор", // ru
        "概览", // zh
        "概要", // ja
        "نظرة عامة", // ar
        "نمای کلی", // fa
        "جائزہ", // ur
        "סקירה", // he
        "अवलोकन", // hi
        "সারসংক্ষেপ", // bn
        "개요", // ko
        "Genel bakış", // tr
        "Panoramica", // it
        "Tổng quan", // vi
        "ภาพรวม", // th
        "Przegląd", // pl
        "Огляд", // uk
        "Overzicht", // nl
        "Pangkalahatan", // fil
    ],
    apps / set_apps: [
        "Apps", // en
        "Aplikasi", // id
        "Aplikasi", // ms
        "Aplicaciones", // es
        "Aplicativos", // pt
        "Applications", // fr
        "Apps", // de
        "Приложения", // ru
        "应用", // zh
        "アプリ", // ja
        "التطبيقات", // ar
        "برنامه‌ها", // fa
        "ایپس", // ur
        "אפליקציות", // he
        "ऐप्स", // hi
        "অ্যাপ", // bn
        "앱", // ko
        "Uygulamalar", // tr
        "App", // it
        "Ứng dụng", // vi
        "แอป", // th
        "Aplikacje", // pl
        "Застосунки", // uk
        "Apps", // nl
        "Mga app", // fil
    ],
    networks / set_networks: [
        "Networks", // en
        "Jaringan", // id
        "Rangkaian", // ms
        "Redes", // es
        "Redes", // pt
        "Réseaux", // fr
        "Netzwerke", // de
        "Сети", // ru
        "网络", // zh
        "ネットワーク", // ja
        "الشبكات", // ar
        "شبکه‌ها", // fa
        "نیٹ ورکس", // ur
        "רשתות", // he
        "नेटवर्क", // hi
        "নেটওয়ার্ক", // bn
        "네트워크", // ko
        "Ağlar", // tr
        "Reti", // it
        "Mạng", // vi
        "เครือข่าย", // th
        "Sieci", // pl
        "Мережі", // uk
        "Netwerken", // nl
        "Mga network", // fil
    ],
    settings / set_settings: [
        "Settings", // en
        "Pengaturan", // id
        "Tetapan", // ms
        "Ajustes", // es
        "Configurações", // pt
        "Paramètres", // fr
        "Einstellungen", // de
        "Настройки", // ru
        "设置", // zh
        "設定", // ja
        "الإعدادات", // ar
        "تنظیمات", // fa
        "ترتیبات", // ur
        "הגדרות", // he
        "सेटिंग्स", // hi
        "সেটিংস", // bn
        "설정", // ko
        "Ayarlar", // tr
        "Impostazioni", // it
        "Cài đặt", // vi
        "การตั้งค่า", // th
        "Ustawienia", // pl
        "Налаштування", // uk
        "Instellingen", // nl
        "Mga setting", // fil
    ],
    today / set_today: [
        "Today", // en
        "Hari ini", // id
        "Hari ini", // ms
        "Hoy", // es
        "Hoje", // pt
        "Aujourd'hui", // fr
        "Heute", // de
        "Сегодня", // ru
        "今天", // zh
        "今日", // ja
        "اليوم", // ar
        "امروز", // fa
        "آج", // ur
        "היום", // he
        "आज", // hi
        "আজ", // bn
        "오늘", // ko
        "Bugün", // tr
        "Oggi", // it
        "Hôm nay", // vi
        "วันนี้", // th
        "Dziś", // pl
        "Сьогодні", // uk
        "Vandaag", // nl
        "Ngayon", // fil
    ],
    per_day / set_per_day: [
        "Per day", // en
        "Per hari", // id
        "Setiap hari", // ms
        "Por día", // es
        "Por dia", // pt
        "Par jour", // fr
        "Pro Tag", // de
        "По дням", // ru
        "按天", // zh
        "日別", // ja
        "يوميًا", // ar
        "روزانه", // fa
        "روزانہ", // ur
        "לפי יום", // he
        "प्रति दिन", // hi
        "প্রতিদিন", // bn
        "일별", // ko
        "Günlük", // tr
        "Al giorno", // it
        "Theo ngày", // vi
        "รายวัน", // th
        "Dziennie", // pl
        "По днях", // uk
        "Per dag", // nl
        "Bawat araw", // fil
    ],
    last7 / set_last7: [
        "Last 7 days", // en
        "7 hari terakhir", // id
        "7 hari lepas", // ms
        "Últimos 7 días", // es
        "Últimos 7 dias", // pt
        "7 derniers jours", // fr
        "Letzte 7 Tage", // de
        "Последние 7 дней", // ru
        "最近 7 天", // zh
        "過去 7 日間", // ja
        "آخر 7 أيام", // ar
        "۷ روز گذشته", // fa
        "پچھلے 7 دن", // ur
        "7 הימים האחרונים", // he
        "पिछले 7 दिन", // hi
        "গত ৭ দিন", // bn
        "최근 7일", // ko
        "Son 7 gün", // tr
        "Ultimi 7 giorni", // it
        "7 ngày qua", // vi
        "7 วันที่ผ่านมา", // th
        "Ostatnie 7 dni", // pl
        "Останні 7 днів", // uk
        "Laatste 7 dagen", // nl
        "Huling 7 araw", // fil
    ],
    last30 / set_last30: [
        "Last 30 days", // en
        "30 hari terakhir", // id
        "30 hari lepas", // ms
        "Últimos 30 días", // es
        "Últimos 30 dias", // pt
        "30 derniers jours", // fr
        "Letzte 30 Tage", // de
        "Последние 30 дней", // ru
        "最近 30 天", // zh
        "過去 30 日間", // ja
        "آخر 30 يومًا", // ar
        "۳۰ روز گذشته", // fa
        "پچھلے 30 دن", // ur
        "30 הימים האחרונים", // he
        "पिछले 30 दिन", // hi
        "গত ৩০ দিন", // bn
        "최근 30일", // ko
        "Son 30 gün", // tr
        "Ultimi 30 giorni", // it
        "30 ngày qua", // vi
        "30 วันที่ผ่านมา", // th
        "Ostatnie 30 dni", // pl
        "Останні 30 днів", // uk
        "Laatste 30 dagen", // nl
        "Huling 30 araw", // fil
    ],
    last90 / set_last90: [
        "Last 90 days", // en
        "90 hari terakhir", // id
        "90 hari lepas", // ms
        "Últimos 90 días", // es
        "Últimos 90 dias", // pt
        "90 derniers jours", // fr
        "Letzte 90 Tage", // de
        "Последние 90 дней", // ru
        "最近 90 天", // zh
        "過去 90 日間", // ja
        "آخر 90 يومًا", // ar
        "۹۰ روز گذشته", // fa
        "پچھلے 90 دن", // ur
        "90 הימים האחרונים", // he
        "पिछले 90 दिन", // hi
        "গত ৯০ দিন", // bn
        "최근 90일", // ko
        "Son 90 gün", // tr
        "Ultimi 90 giorni", // it
        "90 ngày qua", // vi
        "90 วันที่ผ่านมา", // th
        "Ostatnie 90 dni", // pl
        "Останні 90 днів", // uk
        "Laatste 90 dagen", // nl
        "Huling 90 araw", // fil
    ],
    pick_hint / set_pick_hint: [
        "Click a bar to see that day", // en
        "Klik batang untuk melihat rincian hari itu", // id
        "Klik bar untuk melihat hari itu", // ms
        "Haz clic en una barra para ver ese día", // es
        "Clique numa barra para ver esse dia", // pt
        "Cliquez sur une barre pour voir ce jour", // fr
        "Balken anklicken, um den Tag zu sehen", // de
        "Нажмите на столбец, чтобы открыть день", // ru
        "点击柱状条查看当天", // zh
        "バーをクリックしてその日を表示", // ja
        "انقر على عمود لعرض ذلك اليوم", // ar
        "برای دیدن آن روز روی ستون کلیک کنید", // fa
        "اس دن کو دیکھنے کے لیے بار پر کلک کریں", // ur
        "לחצו על עמודה כדי לראות את היום", // he
        "उस दिन को देखने के लिए बार पर क्लिक करें", // hi
        "সেই দিন দেখতে একটি বারে ক্লিক করুন", // bn
        "막대를 클릭하면 그날을 볼 수 있습니다", // ko
        "O günü görmek için bir çubuğa tıklayın", // tr
        "Fai clic su una barra per vedere quel giorno", // it
        "Nhấp vào một cột để xem ngày đó", // vi
        "คลิกแท่งเพื่อดูวันนั้น", // th
        "Kliknij słupek, aby zobaczyć ten dzień", // pl
        "Натисніть стовпчик, щоб переглянути день", // uk
        "Klik op een balk om die dag te zien", // nl
        "I-click ang bar para makita ang araw na iyon", // fil
    ],
    peak / set_peak: [
        "Peak", // en
        "Puncak", // id
        "Puncak", // ms
        "Pico", // es
        "Pico", // pt
        "Pic", // fr
        "Spitze", // de
        "Пик", // ru
        "峰值", // zh
        "ピーク", // ja
        "الذروة", // ar
        "اوج", // fa
        "زیادہ سے زیادہ", // ur
        "שיא", // he
        "शिखर", // hi
        "সর্বোচ্চ", // bn
        "최고", // ko
        "Zirve", // tr
        "Picco", // it
        "Cao nhất", // vi
        "สูงสุด", // th
        "Szczyt", // pl
        "Пік", // uk
        "Piek", // nl
        "Pinakamataas", // fil
    ],
    month / set_month: [
        "This month", // en
        "Bulan ini", // id
        "Bulan ini", // ms
        "Este mes", // es
        "Este mês", // pt
        "Ce mois-ci", // fr
        "Dieser Monat", // de
        "Этот месяц", // ru
        "本月", // zh
        "今月", // ja
        "هذا الشهر", // ar
        "این ماه", // fa
        "اس مہینے", // ur
        "החודש", // he
        "इस महीने", // hi
        "এই মাস", // bn
        "이번 달", // ko
        "Bu ay", // tr
        "Questo mese", // it
        "Tháng này", // vi
        "เดือนนี้", // th
        "Ten miesiąc", // pl
        "Цей місяць", // uk
        "Deze maand", // nl
        "Ngayong buwan", // fil
    ],
    total / set_total: [
        "Total usage", // en
        "Total pemakaian", // id
        "Jumlah penggunaan", // ms
        "Uso total", // es
        "Uso total", // pt
        "Utilisation totale", // fr
        "Gesamtnutzung", // de
        "Всего", // ru
        "总用量", // zh
        "合計使用量", // ja
        "إجمالي الاستخدام", // ar
        "مصرف کل", // fa
        "کل استعمال", // ur
        "שימוש כולל", // he
        "कुल उपयोग", // hi
        "মোট ব্যবহার", // bn
        "총 사용량", // ko
        "Toplam kullanım", // tr
        "Utilizzo totale", // it
        "Tổng dung lượng", // vi
        "การใช้งานทั้งหมด", // th
        "Łączne zużycie", // pl
        "Загалом", // uk
        "Totaal gebruik", // nl
        "Kabuuang gamit", // fil
    ],
    download / set_download: [
        "Download", // en
        "Unduh", // id
        "Muat turun", // ms
        "Descarga", // es
        "Download", // pt
        "Téléchargement", // fr
        "Download", // de
        "Загрузка", // ru
        "下载", // zh
        "ダウンロード", // ja
        "التنزيل", // ar
        "دانلود", // fa
        "ڈاؤن لوڈ", // ur
        "הורדה", // he
        "डाउनलोड", // hi
        "ডাউনলোড", // bn
        "다운로드", // ko
        "İndirme", // tr
        "Download", // it
        "Tải xuống", // vi
        "ดาวน์โหลด", // th
        "Pobieranie", // pl
        "Завантаження", // uk
        "Download", // nl
        "Download", // fil
    ],
    upload / set_upload: [
        "Upload", // en
        "Unggah", // id
        "Muat naik", // ms
        "Subida", // es
        "Upload", // pt
        "Envoi", // fr
        "Upload", // de
        "Отдача", // ru
        "上传", // zh
        "アップロード", // ja
        "الرفع", // ar
        "آپلود", // fa
        "اپ لوڈ", // ur
        "העלאה", // he
        "अपलोड", // hi
        "আপলোড", // bn
        "업로드", // ko
        "Yükleme", // tr
        "Upload", // it
        "Tải lên", // vi
        "อัปโหลด", // th
        "Wysyłanie", // pl
        "Вивантаження", // uk
        "Upload", // nl
        "Upload", // fil
    ],
    now / set_now: [
        "Now", // en
        "Sekarang", // id
        "Sekarang", // ms
        "Ahora", // es
        "Agora", // pt
        "Maintenant", // fr
        "Jetzt", // de
        "Сейчас", // ru
        "当前", // zh
        "現在", // ja
        "الآن", // ar
        "اکنون", // fa
        "ابھی", // ur
        "עכשיו", // he
        "अभी", // hi
        "এখন", // bn
        "현재", // ko
        "Şimdi", // tr
        "Ora", // it
        "Hiện tại", // vi
        "ตอนนี้", // th
        "Teraz", // pl
        "Зараз", // uk
        "Nu", // nl
        "Ngayon", // fil
    ],
    by_type / set_by_type: [
        "By network type", // en
        "Per jenis jaringan", // id
        "Mengikut jenis rangkaian", // ms
        "Por tipo de red", // es
        "Por tipo de rede", // pt
        "Par type de réseau", // fr
        "Nach Netzwerktyp", // de
        "По типу сети", // ru
        "按网络类型", // zh
        "ネットワーク種別", // ja
        "حسب نوع الشبكة", // ar
        "بر اساس نوع شبکه", // fa
        "نیٹ ورک کی قسم کے لحاظ سے", // ur
        "לפי סוג רשת", // he
        "नेटवर्क प्रकार के अनुसार", // hi
        "নেটওয়ার্কের ধরন অনুযায়ী", // bn
        "네트워크 유형별", // ko
        "Ağ türüne göre", // tr
        "Per tipo di rete", // it
        "Theo loại mạng", // vi
        "ตามประเภทเครือข่าย", // th
        "Według typu sieci", // pl
        "За типом мережі", // uk
        "Per netwerktype", // nl
        "Ayon sa uri ng network", // fil
    ],
    top_apps / set_top_apps: [
        "Top apps", // en
        "Aplikasi teratas", // id
        "Aplikasi teratas", // ms
        "Apps principales", // es
        "Principais apps", // pt
        "Applications principales", // fr
        "Top-Apps", // de
        "Топ приложений", // ru
        "热门应用", // zh
        "上位アプリ", // ja
        "أكثر التطبيقات استخدامًا", // ar
        "برنامه‌های برتر", // fa
        "سرفہرست ایپس", // ur
        "אפליקציות מובילות", // he
        "शीर्ष ऐप्स", // hi
        "শীর্ষ অ্যাপ", // bn
        "상위 앱", // ko
        "En çok kullanan uygulamalar", // tr
        "App principali", // it
        "Ứng dụng dùng nhiều", // vi
        "แอปที่ใช้มากที่สุด", // th
        "Najczęstsze aplikacje", // pl
        "Топ застосунків", // uk
        "Topapps", // nl
        "Nangungunang app", // fil
    ],
    top_nets / set_top_nets: [
        "Top networks", // en
        "Jaringan teratas", // id
        "Rangkaian teratas", // ms
        "Redes principales", // es
        "Principais redes", // pt
        "Réseaux principaux", // fr
        "Top-Netzwerke", // de
        "Топ сетей", // ru
        "热门网络", // zh
        "上位ネットワーク", // ja
        "أكثر الشبكات استخدامًا", // ar
        "شبکه‌های برتر", // fa
        "سرفہرست نیٹ ورکس", // ur
        "רשתות מובילות", // he
        "शीर्ष नेटवर्क", // hi
        "শীর্ষ নেটওয়ার্ক", // bn
        "상위 네트워크", // ko
        "En çok kullanılan ağlar", // tr
        "Reti principali", // it
        "Mạng dùng nhiều", // vi
        "เครือข่ายที่ใช้มากที่สุด", // th
        "Najczęstsze sieci", // pl
        "Топ мереж", // uk
        "Topnetwerken", // nl
        "Nangungunang network", // fil
    ],
    all_nets / set_all_nets: [
        "All networks", // en
        "Semua jaringan", // id
        "Semua rangkaian", // ms
        "Todas las redes", // es
        "Todas as redes", // pt
        "Tous les réseaux", // fr
        "Alle Netzwerke", // de
        "Все сети", // ru
        "所有网络", // zh
        "すべてのネットワーク", // ja
        "كل الشبكات", // ar
        "همه شبکه‌ها", // fa
        "تمام نیٹ ورکس", // ur
        "כל הרשתות", // he
        "सभी नेटवर्क", // hi
        "সব নেটওয়ার্ক", // bn
        "모든 네트워크", // ko
        "Tüm ağlar", // tr
        "Tutte le reti", // it
        "Tất cả mạng", // vi
        "เครือข่ายทั้งหมด", // th
        "Wszystkie sieci", // pl
        "Усі мережі", // uk
        "Alle netwerken", // nl
        "Lahat ng network", // fil
    ],
    no_data / set_no_data: [
        "No data yet", // en
        "Belum ada data", // id
        "Belum ada data", // ms
        "Aún no hay datos", // es
        "Ainda sem dados", // pt
        "Pas encore de données", // fr
        "Noch keine Daten", // de
        "Данных пока нет", // ru
        "暂无数据", // zh
        "データがまだありません", // ja
        "لا توجد بيانات بعد", // ar
        "هنوز داده‌ای نیست", // fa
        "ابھی کوئی ڈیٹا نہیں", // ur
        "אין עדיין נתונים", // he
        "अभी कोई डेटा नहीं", // hi
        "এখনও কোনো ডেটা নেই", // bn
        "아직 데이터가 없습니다", // ko
        "Henüz veri yok", // tr
        "Ancora nessun dato", // it
        "Chưa có dữ liệu", // vi
        "ยังไม่มีข้อมูล", // th
        "Brak danych", // pl
        "Даних ще немає", // uk
        "Nog geen gegevens", // nl
        "Wala pang data", // fil
    ],
    offline / set_offline: [
        "The Data Watch service is not running. Re-run the installer or: data-watch-daemon install (as admin/root).", // en
        "Layanan Data Watch tidak berjalan. Jalankan installer lagi atau: data-watch-daemon install (sebagai admin/root).", // id
        "Perkhidmatan Data Watch tidak berjalan. Jalankan semula pemasang atau: data-watch-daemon install (sebagai admin/root).", // ms
        "El servicio Data Watch no se está ejecutando. Vuelve a ejecutar el instalador o: data-watch-daemon install (como admin/root).", // es
        "O serviço Data Watch não está em execução. Execute o instalador novamente ou: data-watch-daemon install (como admin/root).", // pt
        "Le service Data Watch n'est pas lancé. Relancez l'installateur ou : data-watch-daemon install (en admin/root).", // fr
        "Der Data-Watch-Dienst läuft nicht. Installationsprogramm erneut ausführen oder: data-watch-daemon install (als Admin/root).", // de
        "Служба Data Watch не запущена. Запустите установщик снова или: data-watch-daemon install (от имени администратора/root).", // ru
        "Data Watch 服务未运行。请重新运行安装程序或执行：data-watch-daemon install（需管理员/root）。", // zh
        "Data Watch サービスが実行されていません。インストーラーを再実行するか、data-watch-daemon install（管理者/root）を実行してください。", // ja
        "خدمة Data Watch لا تعمل. أعد تشغيل المثبّت أو: data-watch-daemon install (كمسؤول/root).", // ar
        "سرویس Data Watch در حال اجرا نیست. نصب‌کننده را دوباره اجرا کنید یا: data-watch-daemon install (به‌عنوان admin/root).", // fa
        "Data Watch سروس نہیں چل رہی۔ انسٹالر دوبارہ چلائیں یا: data-watch-daemon install (بطور admin/root)۔", // ur
        "שירות Data Watch אינו פועל. הריצו שוב את המתקין או: data-watch-daemon install (כמנהל/root).", // he
        "Data Watch सेवा नहीं चल रही है। इंस्टॉलर फिर चलाएँ या: data-watch-daemon install (admin/root के रूप में)।", // hi
        "Data Watch সার্ভিস চলছে না। ইনস্টলার আবার চালান অথবা: data-watch-daemon install (admin/root হিসেবে)।", // bn
        "Data Watch 서비스가 실행 중이 아닙니다. 설치 프로그램을 다시 실행하거나 data-watch-daemon install(관리자/root)을 실행하세요.", // ko
        "Data Watch hizmeti çalışmıyor. Yükleyiciyi yeniden çalıştırın veya: data-watch-daemon install (yönetici/root olarak).", // tr
        "Il servizio Data Watch non è in esecuzione. Riesegui il programma di installazione oppure: data-watch-daemon install (come admin/root).", // it
        "Dịch vụ Data Watch không chạy. Hãy chạy lại trình cài đặt hoặc: data-watch-daemon install (với quyền admin/root).", // vi
        "บริการ Data Watch ไม่ได้ทำงาน เรียกใช้ตัวติดตั้งอีกครั้ง หรือ: data-watch-daemon install (ในฐานะ admin/root)", // th
        "Usługa Data Watch nie działa. Uruchom ponownie instalator lub: data-watch-daemon install (jako admin/root).", // pl
        "Служба Data Watch не запущена. Запустіть інсталятор знову або: data-watch-daemon install (від імені адміністратора/root).", // uk
        "De Data Watch-service draait niet. Voer het installatieprogramma opnieuw uit of: data-watch-daemon install (als admin/root).", // nl
        "Hindi tumatakbo ang serbisyo ng Data Watch. Patakbuhin muli ang installer o: data-watch-daemon install (bilang admin/root).", // fil
    ],
    not_collecting / set_not_collecting: [
        "The service cannot capture traffic: ", // en
        "Layanan tidak bisa merekam trafik: ", // id
        "Perkhidmatan tidak dapat merekod trafik: ", // ms
        "El servicio no puede capturar tráfico: ", // es
        "O serviço não consegue capturar o tráfego: ", // pt
        "Le service ne peut pas capturer le trafic : ", // fr
        "Der Dienst kann keinen Datenverkehr erfassen: ", // de
        "Служба не может перехватывать трафик: ", // ru
        "服务无法捕获流量：", // zh
        "サービスが通信を取得できません：", // ja
        "لا تستطيع الخدمة التقاط حركة البيانات: ", // ar
        "سرویس نمی‌تواند ترافیک را ثبت کند: ", // fa
        "سروس ٹریفک ریکارڈ نہیں کر سکتی: ", // ur
        "השירות אינו יכול ללכוד תעבורה: ", // he
        "सेवा ट्रैफ़िक कैप्चर नहीं कर सकती: ", // hi
        "সার্ভিস ট্রাফিক ধরতে পারছে না: ", // bn
        "서비스가 트래픽을 수집할 수 없습니다: ", // ko
        "Hizmet trafiği yakalayamıyor: ", // tr
        "Il servizio non riesce a rilevare il traffico: ", // it
        "Dịch vụ không thể ghi nhận lưu lượng: ", // vi
        "บริการไม่สามารถเก็บข้อมูลการรับส่งได้: ", // th
        "Usługa nie może przechwytywać ruchu: ", // pl
        "Служба не може перехоплювати трафік: ", // uk
        "De service kan geen verkeer vastleggen: ", // nl
        "Hindi makuha ng serbisyo ang trapiko: ", // fil
    ],
    not_connected / set_not_connected: [
        "Not connected", // en
        "Tidak terhubung", // id
        "Tidak bersambung", // ms
        "Sin conexión", // es
        "Desconectado", // pt
        "Non connecté", // fr
        "Nicht verbunden", // de
        "Нет подключения", // ru
        "未连接", // zh
        "未接続", // ja
        "غير متصل", // ar
        "متصل نیست", // fa
        "منسلک نہیں", // ur
        "לא מחובר", // he
        "कनेक्ट नहीं", // hi
        "সংযুক্ত নয়", // bn
        "연결 안 됨", // ko
        "Bağlı değil", // tr
        "Non connesso", // it
        "Chưa kết nối", // vi
        "ไม่ได้เชื่อมต่อ", // th
        "Brak połączenia", // pl
        "Не підключено", // uk
        "Niet verbonden", // nl
        "Hindi nakakonekta", // fil
    ],
    general / set_general: [
        "General", // en
        "Umum", // id
        "Umum", // ms
        "General", // es
        "Geral", // pt
        "Général", // fr
        "Allgemein", // de
        "Общие", // ru
        "常规", // zh
        "一般", // ja
        "عام", // ar
        "عمومی", // fa
        "عمومی", // ur
        "כללי", // he
        "सामान्य", // hi
        "সাধারণ", // bn
        "일반", // ko
        "Genel", // tr
        "Generale", // it
        "Chung", // vi
        "ทั่วไป", // th
        "Ogólne", // pl
        "Загальні", // uk
        "Algemeen", // nl
        "Pangkalahatan", // fil
    ],
    appearance / set_appearance: [
        "Appearance", // en
        "Tampilan", // id
        "Paparan", // ms
        "Apariencia", // es
        "Aparência", // pt
        "Apparence", // fr
        "Darstellung", // de
        "Оформление", // ru
        "外观", // zh
        "外観", // ja
        "المظهر", // ar
        "ظاهر", // fa
        "ظاہری شکل", // ur
        "מראה", // he
        "रूप", // hi
        "চেহারা", // bn
        "모양", // ko
        "Görünüm", // tr
        "Aspetto", // it
        "Giao diện", // vi
        "รูปลักษณ์", // th
        "Wygląd", // pl
        "Вигляд", // uk
        "Weergave", // nl
        "Hitsura", // fil
    ],
    language / set_language: [
        "Language", // en
        "Bahasa", // id
        "Bahasa", // ms
        "Idioma", // es
        "Idioma", // pt
        "Langue", // fr
        "Sprache", // de
        "Язык", // ru
        "语言", // zh
        "言語", // ja
        "اللغة", // ar
        "زبان", // fa
        "زبان", // ur
        "שפה", // he
        "भाषा", // hi
        "ভাষা", // bn
        "언어", // ko
        "Dil", // tr
        "Lingua", // it
        "Ngôn ngữ", // vi
        "ภาษา", // th
        "Język", // pl
        "Мова", // uk
        "Taal", // nl
        "Wika", // fil
    ],
    theme / set_theme: [
        "Theme", // en
        "Tema", // id
        "Tema", // ms
        "Tema", // es
        "Tema", // pt
        "Thème", // fr
        "Design", // de
        "Тема", // ru
        "主题", // zh
        "テーマ", // ja
        "السمة", // ar
        "پوسته", // fa
        "تھیم", // ur
        "ערכת נושא", // he
        "थीम", // hi
        "থিম", // bn
        "테마", // ko
        "Tema", // tr
        "Tema", // it
        "Chủ đề", // vi
        "ธีม", // th
        "Motyw", // pl
        "Тема", // uk
        "Thema", // nl
        "Tema", // fil
    ],
    theme_system / set_theme_system: [
        "Follow system", // en
        "Ikuti sistem", // id
        "Ikut sistem", // ms
        "Según el sistema", // es
        "Seguir o sistema", // pt
        "Suivre le système", // fr
        "Systemeinstellung", // de
        "Как в системе", // ru
        "跟随系统", // zh
        "システムに合わせる", // ja
        "حسب النظام", // ar
        "مطابق سیستم", // fa
        "سسٹم کے مطابق", // ur
        "לפי המערכת", // he
        "सिस्टम के अनुसार", // hi
        "সিস্টেম অনুযায়ী", // bn
        "시스템 설정", // ko
        "Sistemi izle", // tr
        "Come il sistema", // it
        "Theo hệ thống", // vi
        "ตามระบบ", // th
        "Jak w systemie", // pl
        "Як у системі", // uk
        "Systeem volgen", // nl
        "Sundin ang system", // fil
    ],
    theme_light / set_theme_light: [
        "Light", // en
        "Terang", // id
        "Cerah", // ms
        "Claro", // es
        "Claro", // pt
        "Clair", // fr
        "Hell", // de
        "Светлая", // ru
        "浅色", // zh
        "ライト", // ja
        "فاتح", // ar
        "روشن", // fa
        "ہلکا", // ur
        "בהיר", // he
        "हल्का", // hi
        "হালকা", // bn
        "라이트", // ko
        "Açık", // tr
        "Chiaro", // it
        "Sáng", // vi
        "สว่าง", // th
        "Jasny", // pl
        "Світла", // uk
        "Licht", // nl
        "Maliwanag", // fil
    ],
    theme_dark / set_theme_dark: [
        "Dark", // en
        "Gelap", // id
        "Gelap", // ms
        "Oscuro", // es
        "Escuro", // pt
        "Sombre", // fr
        "Dunkel", // de
        "Тёмная", // ru
        "深色", // zh
        "ダーク", // ja
        "داكن", // ar
        "تیره", // fa
        "گہرا", // ur
        "כהה", // he
        "गहरा", // hi
        "গাঢ়", // bn
        "다크", // ko
        "Koyu", // tr
        "Scuro", // it
        "Tối", // vi
        "มืด", // th
        "Ciemny", // pl
        "Темна", // uk
        "Donker", // nl
        "Madilim", // fil
    ],
    autostart / set_autostart: [
        "Start at login", // en
        "Jalankan saat login", // id
        "Mula semasa log masuk", // ms
        "Iniciar al iniciar sesión", // es
        "Iniciar com o sistema", // pt
        "Lancer à l'ouverture de session", // fr
        "Bei Anmeldung starten", // de
        "Запускать при входе", // ru
        "登录时启动", // zh
        "ログイン時に起動", // ja
        "التشغيل عند تسجيل الدخول", // ar
        "اجرا هنگام ورود", // fa
        "لاگ ان پر شروع کریں", // ur
        "הפעלה בכניסה", // he
        "लॉगिन पर शुरू करें", // hi
        "লগইনের সময় চালু করুন", // bn
        "로그인 시 시작", // ko
        "Oturum açınca başlat", // tr
        "Avvia all'accesso", // it
        "Khởi động khi đăng nhập", // vi
        "เริ่มเมื่อเข้าสู่ระบบ", // th
        "Uruchamiaj przy logowaniu", // pl
        "Запускати під час входу", // uk
        "Starten bij aanmelden", // nl
        "Simulan sa pag-login", // fil
    ],
    widget / set_widget: [
        "Desktop widget", // en
        "Widget desktop", // id
        "Widget desktop", // ms
        "Widget de escritorio", // es
        "Widget da área de trabalho", // pt
        "Widget de bureau", // fr
        "Desktop-Widget", // de
        "Виджет рабочего стола", // ru
        "桌面小组件", // zh
        "デスクトップウィジェット", // ja
        "أداة سطح المكتب", // ar
        "ویجت دسکتاپ", // fa
        "ڈیسک ٹاپ ویجٹ", // ur
        "וידג׳ט שולחן עבודה", // he
        "डेस्कटॉप विजेट", // hi
        "ডেস্কটপ উইজেট", // bn
        "바탕 화면 위젯", // ko
        "Masaüstü widget'ı", // tr
        "Widget del desktop", // it
        "Tiện ích màn hình", // vi
        "วิดเจ็ตเดสก์ท็อป", // th
        "Widżet pulpitu", // pl
        "Віджет робочого столу", // uk
        "Bureaubladwidget", // nl
        "Desktop widget", // fil
    ],
    widget_hint / set_widget_hint: [
        "Small meter on the desktop, shown only when enabled. Drag to move, double-click to open, X to close.", // en
        "Meter kecil di desktop, hanya tampil jika diaktifkan. Seret untuk memindah, klik dua kali untuk membuka, tombol X untuk menutup.", // id
        "Meter kecil di desktop, dipaparkan hanya apabila didayakan. Seret untuk alih, klik dua kali untuk buka, X untuk tutup.", // ms
        "Pequeño medidor en el escritorio, visible solo si está activado. Arrastra para mover, doble clic para abrir, X para cerrar.", // es
        "Pequeno medidor na área de trabalho, exibido apenas quando ativado. Arraste para mover, clique duas vezes para abrir, X para fechar.", // pt
        "Petit compteur sur le bureau, affiché uniquement s'il est activé. Glissez pour déplacer, double-clic pour ouvrir, X pour fermer.", // fr
        "Kleine Anzeige auf dem Desktop, nur sichtbar wenn aktiviert. Ziehen zum Verschieben, Doppelklick zum Öffnen, X zum Schließen.", // de
        "Небольшой индикатор на рабочем столе, виден только если включён. Перетащите для перемещения, двойной щелчок — открыть, X — закрыть.", // ru
        "桌面上的小型流量表，仅在启用时显示。拖动可移动，双击打开，X 关闭。", // zh
        "デスクトップ上の小さなメーター。有効時のみ表示。ドラッグで移動、ダブルクリックで開く、X で閉じる。", // ja
        "عدّاد صغير على سطح المكتب يظهر فقط عند تفعيله. اسحب للنقل، وانقر مرتين للفتح، وX للإغلاق.", // ar
        "یک شمارنده کوچک روی دسکتاپ که فقط در صورت فعال بودن نمایش داده می‌شود. برای جابه‌جایی بکشید، برای باز کردن دوبار کلیک کنید، X برای بستن.", // fa
        "ڈیسک ٹاپ پر چھوٹا میٹر، صرف فعال ہونے پر دکھائی دیتا ہے۔ منتقل کرنے کے لیے گھسیٹیں، کھولنے کے لیے ڈبل کلک، بند کرنے کے لیے X۔", // ur
        "מד קטן על שולחן העבודה, מוצג רק כשהוא מופעל. גררו כדי להזיז, לחיצה כפולה לפתיחה, X לסגירה.", // he
        "डेस्कटॉप पर छोटा मीटर, केवल चालू होने पर दिखता है। हटाने के लिए खींचें, खोलने के लिए डबल-क्लिक करें, बंद करने के लिए X।", // hi
        "ডেস্কটপে ছোট মিটার, শুধু চালু থাকলে দেখা যায়। সরাতে টেনে আনুন, খুলতে ডাবল-ক্লিক করুন, বন্ধ করতে X।", // bn
        "바탕 화면의 작은 미터로, 켜져 있을 때만 표시됩니다. 끌어서 이동하고, 두 번 클릭해 열고, X로 닫습니다.", // ko
        "Masaüstünde küçük bir gösterge; yalnızca etkinken görünür. Taşımak için sürükleyin, açmak için çift tıklayın, kapatmak için X.", // tr
        "Piccolo indicatore sul desktop, visibile solo se attivo. Trascina per spostarlo, doppio clic per aprire, X per chiudere.", // it
        "Đồng hồ nhỏ trên màn hình, chỉ hiện khi được bật. Kéo để di chuyển, nhấp đúp để mở, X để đóng.", // vi
        "มาตรวัดขนาดเล็กบนเดสก์ท็อป แสดงเฉพาะเมื่อเปิดใช้ ลากเพื่อย้าย ดับเบิลคลิกเพื่อเปิด กด X เพื่อปิด", // th
        "Mały licznik na pulpicie, widoczny tylko po włączeniu. Przeciągnij, aby przenieść, kliknij dwukrotnie, aby otworzyć, X, aby zamknąć.", // pl
        "Невеликий індикатор на робочому столі, видно лише коли ввімкнено. Перетягніть, щоб перемістити, двічі клацніть — відкрити, X — закрити.", // uk
        "Kleine meter op het bureaublad, alleen zichtbaar als die is ingeschakeld. Sleep om te verplaatsen, dubbelklik om te openen, X om te sluiten.", // nl
        "Maliit na metro sa desktop, lumalabas lang kapag naka-on. I-drag para ilipat, i-double click para buksan, X para isara.", // fil
    ],
    rename / set_rename: [
        "Rename", // en
        "Ganti nama", // id
        "Namakan semula", // ms
        "Renombrar", // es
        "Renomear", // pt
        "Renommer", // fr
        "Umbenennen", // de
        "Переименовать", // ru
        "重命名", // zh
        "名前を変更", // ja
        "إعادة تسمية", // ar
        "تغییر نام", // fa
        "نام تبدیل کریں", // ur
        "שינוי שם", // he
        "नाम बदलें", // hi
        "নাম পরিবর্তন", // bn
        "이름 바꾸기", // ko
        "Yeniden adlandır", // tr
        "Rinomina", // it
        "Đổi tên", // vi
        "เปลี่ยนชื่อ", // th
        "Zmień nazwę", // pl
        "Перейменувати", // uk
        "Naam wijzigen", // nl
        "Palitan ang pangalan", // fil
    ],
    cancel / set_cancel: [
        "Cancel", // en
        "Batal", // id
        "Batal", // ms
        "Cancelar", // es
        "Cancelar", // pt
        "Annuler", // fr
        "Abbrechen", // de
        "Отмена", // ru
        "取消", // zh
        "キャンセル", // ja
        "إلغاء", // ar
        "لغو", // fa
        "منسوخ", // ur
        "ביטול", // he
        "रद्द करें", // hi
        "বাতিল", // bn
        "취소", // ko
        "İptal", // tr
        "Annulla", // it
        "Hủy", // vi
        "ยกเลิก", // th
        "Anuluj", // pl
        "Скасувати", // uk
        "Annuleren", // nl
        "Kanselahin", // fil
    ],
    rename_hint / set_rename_hint: [
        "New name, Enter to save (empty = original)", // en
        "Nama baru, Enter untuk simpan (kosong = asli)", // id
        "Nama baharu, Enter untuk simpan (kosong = asal)", // ms
        "Nuevo nombre, Enter para guardar (vacío = original)", // es
        "Novo nome, Enter para salvar (vazio = original)", // pt
        "Nouveau nom, Entrée pour enregistrer (vide = original)", // fr
        "Neuer Name, Enter zum Speichern (leer = Original)", // de
        "Новое имя, Enter — сохранить (пусто = исходное)", // ru
        "新名称，按 Enter 保存（留空 = 原名）", // zh
        "新しい名前、Enter で保存（空 = 元の名前）", // ja
        "اسم جديد، Enter للحفظ (فارغ = الأصلي)", // ar
        "نام جدید، Enter برای ذخیره (خالی = اصلی)", // fa
        "نیا نام، محفوظ کرنے کے لیے Enter (خالی = اصل)", // ur
        "שם חדש, Enter לשמירה (ריק = מקורי)", // he
        "नया नाम, सहेजने के लिए Enter (खाली = मूल)", // hi
        "নতুন নাম, সংরক্ষণ করতে Enter (খালি = মূল)", // bn
        "새 이름, Enter로 저장 (비우면 원래 이름)", // ko
        "Yeni ad, kaydetmek için Enter (boş = orijinal)", // tr
        "Nuovo nome, Invio per salvare (vuoto = originale)", // it
        "Tên mới, Enter để lưu (trống = tên gốc)", // vi
        "ชื่อใหม่ กด Enter เพื่อบันทึก (ว่าง = ชื่อเดิม)", // th
        "Nowa nazwa, Enter, aby zapisać (puste = oryginalna)", // pl
        "Нова назва, Enter — зберегти (порожньо = початкова)", // uk
        "Nieuwe naam, Enter om op te slaan (leeg = origineel)", // nl
        "Bagong pangalan, Enter para i-save (blangko = orihinal)", // fil
    ],
    last_seen / set_last_seen: [
        "Last seen", // en
        "Terakhir", // id
        "Kali terakhir", // ms
        "Visto por última vez", // es
        "Visto por último", // pt
        "Vu pour la dernière fois", // fr
        "Zuletzt gesehen", // de
        "Последний раз", // ru
        "上次连接", // zh
        "最終接続", // ja
        "آخر ظهور", // ar
        "آخرین بار", // fa
        "آخری بار", // ur
        "נראה לאחרונה", // he
        "अंतिम बार", // hi
        "শেষ দেখা", // bn
        "마지막 연결", // ko
        "Son görülme", // tr
        "Ultimo accesso", // it
        "Lần cuối", // vi
        "ล่าสุด", // th
        "Ostatnio", // pl
        "Востаннє", // uk
        "Laatst gezien", // nl
        "Huling nakita", // fil
    ],
    connected / set_connected: [
        "Connected", // en
        "Terhubung", // id
        "Bersambung", // ms
        "Conectado", // es
        "Conectado", // pt
        "Connecté", // fr
        "Verbunden", // de
        "Подключено", // ru
        "已连接", // zh
        "接続中", // ja
        "متصل", // ar
        "متصل", // fa
        "منسلک", // ur
        "מחובר", // he
        "कनेक्टेड", // hi
        "সংযুক্ত", // bn
        "연결됨", // ko
        "Bağlı", // tr
        "Connesso", // it
        "Đã kết nối", // vi
        "เชื่อมต่อแล้ว", // th
        "Połączono", // pl
        "Підключено", // uk
        "Verbonden", // nl
        "Nakakonekta", // fil
    ],
    open / set_open: [
        "Open Data Watch", // en
        "Buka Data Watch", // id
        "Buka Data Watch", // ms
        "Abrir Data Watch", // es
        "Abrir Data Watch", // pt
        "Ouvrir Data Watch", // fr
        "Data Watch öffnen", // de
        "Открыть Data Watch", // ru
        "打开 Data Watch", // zh
        "Data Watch を開く", // ja
        "فتح Data Watch", // ar
        "باز کردن Data Watch", // fa
        "Data Watch کھولیں", // ur
        "פתיחת Data Watch", // he
        "Data Watch खोलें", // hi
        "Data Watch খুলুন", // bn
        "Data Watch 열기", // ko
        "Data Watch'ı aç", // tr
        "Apri Data Watch", // it
        "Mở Data Watch", // vi
        "เปิด Data Watch", // th
        "Otwórz Data Watch", // pl
        "Відкрити Data Watch", // uk
        "Data Watch openen", // nl
        "Buksan ang Data Watch", // fil
    ],
    show_widget / set_show_widget: [
        "Show widget", // en
        "Tampilkan widget", // id
        "Tunjukkan widget", // ms
        "Mostrar widget", // es
        "Mostrar widget", // pt
        "Afficher le widget", // fr
        "Widget anzeigen", // de
        "Показать виджет", // ru
        "显示小组件", // zh
        "ウィジェットを表示", // ja
        "إظهار الأداة", // ar
        "نمایش ویجت", // fa
        "ویجٹ دکھائیں", // ur
        "הצגת הווידג׳ט", // he
        "विजेट दिखाएँ", // hi
        "উইজেট দেখান", // bn
        "위젯 표시", // ko
        "Widget'ı göster", // tr
        "Mostra widget", // it
        "Hiện tiện ích", // vi
        "แสดงวิดเจ็ต", // th
        "Pokaż widżet", // pl
        "Показати віджет", // uk
        "Widget tonen", // nl
        "Ipakita ang widget", // fil
    ],
    hide_widget / set_hide_widget: [
        "Hide widget", // en
        "Sembunyikan widget", // id
        "Sembunyikan widget", // ms
        "Ocultar widget", // es
        "Ocultar widget", // pt
        "Masquer le widget", // fr
        "Widget ausblenden", // de
        "Скрыть виджет", // ru
        "隐藏小组件", // zh
        "ウィジェットを非表示", // ja
        "إخفاء الأداة", // ar
        "پنهان کردن ویجت", // fa
        "ویجٹ چھپائیں", // ur
        "הסתרת הווידג׳ט", // he
        "विजेट छिपाएँ", // hi
        "উইজেট লুকান", // bn
        "위젯 숨기기", // ko
        "Widget'ı gizle", // tr
        "Nascondi widget", // it
        "Ẩn tiện ích", // vi
        "ซ่อนวิดเจ็ต", // th
        "Ukryj widżet", // pl
        "Сховати віджет", // uk
        "Widget verbergen", // nl
        "Itago ang widget", // fil
    ],
    quit / set_quit: [
        "Quit", // en
        "Keluar", // id
        "Keluar", // ms
        "Salir", // es
        "Sair", // pt
        "Quitter", // fr
        "Beenden", // de
        "Выход", // ru
        "退出", // zh
        "終了", // ja
        "خروج", // ar
        "خروج", // fa
        "باہر نکلیں", // ur
        "יציאה", // he
        "बाहर निकलें", // hi
        "প্রস্থান", // bn
        "종료", // ko
        "Çıkış", // tr
        "Esci", // it
        "Thoát", // vi
        "ออก", // th
        "Zakończ", // pl
        "Вийти", // uk
        "Afsluiten", // nl
        "Lumabas", // fil
    ],
    usage / set_usage: [
        "Usage", // en
        "Pemakaian", // id
        "Penggunaan", // ms
        "Uso", // es
        "Uso", // pt
        "Utilisation", // fr
        "Nutzung", // de
        "Использование", // ru
        "用量", // zh
        "使用量", // ja
        "الاستخدام", // ar
        "مصرف", // fa
        "استعمال", // ur
        "שימוש", // he
        "उपयोग", // hi
        "ব্যবহার", // bn
        "사용량", // ko
        "Kullanım", // tr
        "Utilizzo", // it
        "Dung lượng", // vi
        "การใช้งาน", // th
        "Zużycie", // pl
        "Використання", // uk
        "Gebruik", // nl
        "Gamit", // fil
    ],
    service / set_service: [
        "Service", // en
        "Layanan", // id
        "Perkhidmatan", // ms
        "Servicio", // es
        "Serviço", // pt
        "Service", // fr
        "Dienst", // de
        "Служба", // ru
        "服务", // zh
        "サービス", // ja
        "الخدمة", // ar
        "سرویس", // fa
        "سروس", // ur
        "שירות", // he
        "सेवा", // hi
        "সার্ভিস", // bn
        "서비스", // ko
        "Hizmet", // tr
        "Servizio", // it
        "Dịch vụ", // vi
        "บริการ", // th
        "Usługa", // pl
        "Служба", // uk
        "Service", // nl
        "Serbisyo", // fil
    ],
    about / set_about: [
        "About", // en
        "Tentang", // id
        "Perihal", // ms
        "Acerca de", // es
        "Sobre", // pt
        "À propos", // fr
        "Über", // de
        "О программе", // ru
        "关于", // zh
        "情報", // ja
        "حول", // ar
        "درباره", // fa
        "تعارف", // ur
        "אודות", // he
        "परिचय", // hi
        "সম্পর্কে", // bn
        "정보", // ko
        "Hakkında", // tr
        "Informazioni", // it
        "Giới thiệu", // vi
        "เกี่ยวกับ", // th
        "O programie", // pl
        "Про програму", // uk
        "Over", // nl
        "Tungkol", // fil
    ],
    apps_hint / set_apps_hint: [
        "Background = data used while the app was not the focused window.", // en
        "Latar belakang = data yang dipakai saat aplikasi tidak sedang aktif di depan.", // id
        "Latar belakang = data digunakan semasa aplikasi tidak berada di hadapan.", // ms
        "Segundo plano = datos usados mientras la app no era la ventana activa.", // es
        "Segundo plano = dados usados enquanto o app não era a janela ativa.", // pt
        "Arrière-plan = données utilisées quand l'app n'était pas la fenêtre active.", // fr
        "Hintergrund = Daten, während die App nicht im Vordergrund war.", // de
        "Фон = данные, использованные, пока приложение не было активным окном.", // ru
        "后台 = 应用不在前台窗口时使用的数据。", // zh
        "バックグラウンド = アプリが前面にないときに使用したデータ。", // ja
        "الخلفية = البيانات المستخدمة عندما لم يكن التطبيق هو النافذة النشطة.", // ar
        "پس‌زمینه = داده‌ای که وقتی برنامه پنجره فعال نبود مصرف شد.", // fa
        "پس منظر = وہ ڈیٹا جو ایپ کے فعال ونڈو نہ ہونے پر استعمال ہوا۔", // ur
        "רקע = נתונים שנצרכו כשהאפליקציה לא הייתה החלון הפעיל.", // he
        "बैकग्राउंड = वह डेटा जो ऐप के सक्रिय विंडो न होने पर इस्तेमाल हुआ।", // hi
        "ব্যাকগ্রাউন্ড = অ্যাপটি সামনের উইন্ডো না থাকার সময় ব্যবহৃত ডেটা।", // bn
        "백그라운드 = 앱이 활성 창이 아닐 때 사용한 데이터.", // ko
        "Arka plan = uygulama etkin pencere değilken kullanılan veri.", // tr
        "In background = dati usati mentre l'app non era la finestra attiva.", // it
        "Nền = dữ liệu dùng khi ứng dụng không phải cửa sổ đang hoạt động.", // vi
        "เบื้องหลัง = ข้อมูลที่ใช้ขณะแอปไม่ได้เป็นหน้าต่างที่ใช้งานอยู่", // th
        "W tle = dane użyte, gdy aplikacja nie była aktywnym oknem.", // pl
        "Фон = дані, використані, коли застосунок не був активним вікном.", // uk
        "Achtergrond = data gebruikt terwijl de app niet het actieve venster was.", // nl
        "Background = data na nagamit habang hindi aktibong window ang app.", // fil
    ],
    show_all / set_show_all: [
        "Show all", // en
        "Lihat semua", // id
        "Lihat semua", // ms
        "Ver todo", // es
        "Ver tudo", // pt
        "Tout afficher", // fr
        "Alle anzeigen", // de
        "Показать все", // ru
        "查看全部", // zh
        "すべて表示", // ja
        "عرض الكل", // ar
        "نمایش همه", // fa
        "سب دیکھیں", // ur
        "הצג הכול", // he
        "सभी देखें", // hi
        "সব দেখুন", // bn
        "모두 보기", // ko
        "Tümünü göster", // tr
        "Mostra tutto", // it
        "Xem tất cả", // vi
        "แสดงทั้งหมด", // th
        "Pokaż wszystko", // pl
        "Показати все", // uk
        "Alles tonen", // nl
        "Ipakita lahat", // fil
    ],
    show_less / set_show_less: [
        "Show less", // en
        "Tampilkan lebih sedikit", // id
        "Tunjuk kurang", // ms
        "Ver menos", // es
        "Ver menos", // pt
        "Afficher moins", // fr
        "Weniger anzeigen", // de
        "Свернуть", // ru
        "收起", // zh
        "折りたたむ", // ja
        "عرض أقل", // ar
        "نمایش کمتر", // fa
        "کم دیکھیں", // ur
        "הצג פחות", // he
        "कम देखें", // hi
        "কম দেখুন", // bn
        "간단히 보기", // ko
        "Daha az göster", // tr
        "Mostra meno", // it
        "Thu gọn", // vi
        "แสดงน้อยลง", // th
        "Pokaż mniej", // pl
        "Згорнути", // uk
        "Minder tonen", // nl
        "Ipakita nang kaunti", // fil
    ],
    average / set_average: [
        "Average", // en
        "Rata-rata", // id
        "Purata", // ms
        "Promedio", // es
        "Média", // pt
        "Moyenne", // fr
        "Durchschnitt", // de
        "Среднее", // ru
        "平均", // zh
        "平均", // ja
        "المتوسط", // ar
        "میانگین", // fa
        "اوسط", // ur
        "ממוצע", // he
        "औसत", // hi
        "গড়", // bn
        "평균", // ko
        "Ortalama", // tr
        "Media", // it
        "Trung bình", // vi
        "เฉลี่ย", // th
        "Średnia", // pl
        "Середнє", // uk
        "Gemiddeld", // nl
        "Karaniwan", // fil
    ],
    autostart_notice / set_autostart_notice: [
        "Data Watch now starts automatically when you sign in, so no usage is missed. You can change this anytime in Settings.", // en
        "Data Watch sekarang berjalan otomatis saat Anda masuk, agar tidak ada pemakaian yang terlewat. Anda bisa mengubahnya kapan saja di Pengaturan.", // id
        "Data Watch kini bermula secara automatik apabila anda log masuk supaya tiada penggunaan terlepas. Anda boleh mengubahnya bila-bila masa dalam Tetapan.", // ms
        "Data Watch ahora se inicia automáticamente al iniciar sesión para no perder ningún uso. Puedes cambiarlo cuando quieras en Ajustes.", // es
        "O Data Watch agora inicia automaticamente quando você entra, para não perder nenhum uso. Você pode mudar isso a qualquer momento em Configurações.", // pt
        "Data Watch démarre désormais automatiquement à l'ouverture de session pour ne rien manquer. Vous pouvez modifier cela à tout moment dans Paramètres.", // fr
        "Data Watch startet jetzt automatisch bei der Anmeldung, damit keine Nutzung verloren geht. Du kannst das jederzeit in den Einstellungen ändern.", // de
        "Data Watch теперь запускается автоматически при входе, чтобы не пропустить трафик. Это можно изменить в любой момент в настройках.", // ru
        "Data Watch 现在会在登录时自动启动，以免遗漏任何用量。你可以随时在设置中更改。", // zh
        "Data Watch はサインイン時に自動で起動するようになり、使用量の記録漏れを防ぎます。設定でいつでも変更できます。", // ja
        "يبدأ Data Watch الآن تلقائيًا عند تسجيل الدخول حتى لا يفوته أي استخدام. يمكنك تغيير ذلك في أي وقت من الإعدادات.", // ar
        "Data Watch اکنون هنگام ورود به‌طور خودکار اجرا می‌شود تا هیچ مصرفی از دست نرود. هر زمان بخواهید می‌توانید آن را در تنظیمات تغییر دهید.", // fa
        "Data Watch اب سائن اِن پر خود بخود شروع ہوتا ہے تاکہ کوئی استعمال رہ نہ جائے۔ آپ اسے کسی بھی وقت ترتیبات میں بدل سکتے ہیں۔", // ur
        "Data Watch מופעל כעת אוטומטית בכניסה כדי שלא יוחמץ שום שימוש. אפשר לשנות זאת בכל עת בהגדרות.", // he
        "Data Watch अब साइन इन करते ही अपने आप शुरू होता है ताकि कोई उपयोग छूटे नहीं। आप इसे कभी भी सेटिंग्स में बदल सकते हैं।", // hi
        "Data Watch এখন সাইন ইন করলেই নিজে থেকে চালু হয়, যাতে কোনো ব্যবহার বাদ না পড়ে। সেটিংসে যেকোনো সময় এটি বদলাতে পারেন।", // bn
        "이제 Data Watch가 로그인할 때 자동으로 시작되어 사용량을 놓치지 않습니다. 설정에서 언제든지 변경할 수 있습니다.", // ko
        "Data Watch artık oturum açtığınızda otomatik başlar, böylece hiçbir kullanım kaçmaz. Bunu istediğiniz zaman Ayarlar'dan değiştirebilirsiniz.", // tr
        "Data Watch ora si avvia automaticamente all'accesso, così nessun consumo va perso. Puoi cambiarlo quando vuoi nelle Impostazioni.", // it
        "Data Watch giờ tự khởi động khi bạn đăng nhập để không bỏ sót dữ liệu nào. Bạn có thể thay đổi bất cứ lúc nào trong Cài đặt.", // vi
        "Data Watch จะเริ่มทำงานอัตโนมัติเมื่อคุณลงชื่อเข้าใช้ เพื่อไม่ให้พลาดการใช้งาน คุณเปลี่ยนได้ทุกเมื่อในการตั้งค่า", // th
        "Data Watch uruchamia się teraz automatycznie po zalogowaniu, aby nie pominąć żadnego użycia. Możesz to zmienić w każdej chwili w Ustawieniach.", // pl
        "Data Watch тепер запускається автоматично під час входу, щоб не пропустити трафік. Це можна змінити будь-коли в налаштуваннях.", // uk
        "Data Watch start nu automatisch wanneer je inlogt, zodat er geen gebruik wordt gemist. Je kunt dit altijd wijzigen in Instellingen.", // nl
        "Awtomatikong nagsisimula na ang Data Watch pag nag-sign in ka para walang makaligtaang paggamit. Mababago mo ito anumang oras sa Mga Setting.", // fil
    ],
    got_it / set_got_it: [
        "Got it", // en
        "Mengerti", // id
        "Faham", // ms
        "Entendido", // es
        "Entendi", // pt
        "Compris", // fr
        "Verstanden", // de
        "Понятно", // ru
        "知道了", // zh
        "了解", // ja
        "حسنًا", // ar
        "متوجه شدم", // fa
        "ٹھیک ہے", // ur
        "הבנתי", // he
        "समझ गया", // hi
        "বুঝেছি", // bn
        "확인", // ko
        "Anladım", // tr
        "Ho capito", // it
        "Đã hiểu", // vi
        "เข้าใจแล้ว", // th
        "Rozumiem", // pl
        "Зрозуміло", // uk
        "Begrepen", // nl
        "Sige", // fil
    ],
    turn_off / set_turn_off: [
        "Turn off", // en
        "Matikan", // id
        "Matikan", // ms
        "Desactivar", // es
        "Desativar", // pt
        "Désactiver", // fr
        "Ausschalten", // de
        "Отключить", // ru
        "关闭", // zh
        "オフにする", // ja
        "إيقاف", // ar
        "خاموش کردن", // fa
        "بند کریں", // ur
        "כבה", // he
        "बंद करें", // hi
        "বন্ধ করুন", // bn
        "끄기", // ko
        "Kapat", // tr
        "Disattiva", // it
        "Tắt", // vi
        "ปิด", // th
        "Wyłącz", // pl
        "Вимкнути", // uk
        "Uitschakelen", // nl
        "I-off", // fil
    ],
    bg_unsupported / set_bg_unsupported: [
        "This desktop session does not report the focused window, so background usage cannot be separated (supported: Windows, macOS, X11, Hyprland, Sway, KDE with kdotool).", // en
        "Sesi desktop ini tidak memberi tahu jendela yang aktif, jadi pemakaian latar belakang tidak bisa dipisahkan (didukung: Windows, macOS, X11, Hyprland, Sway, KDE dengan kdotool).", // id
        "Sesi desktop ini tidak melaporkan tetingkap aktif, jadi penggunaan latar belakang tidak dapat diasingkan (disokong: Windows, macOS, X11, Hyprland, Sway, KDE dengan kdotool).", // ms
        "Esta sesión de escritorio no informa la ventana activa, así que el uso en segundo plano no se puede separar (compatible: Windows, macOS, X11, Hyprland, Sway, KDE con kdotool).", // es
        "Esta sessão de desktop não informa a janela ativa, então o uso em segundo plano não pode ser separado (suportado: Windows, macOS, X11, Hyprland, Sway, KDE com kdotool).", // pt
        "Cette session de bureau n'indique pas la fenêtre active : l'usage en arrière-plan ne peut pas être séparé (pris en charge : Windows, macOS, X11, Hyprland, Sway, KDE avec kdotool).", // fr
        "Diese Desktop-Sitzung meldet das aktive Fenster nicht, daher kann die Hintergrundnutzung nicht getrennt werden (unterstützt: Windows, macOS, X11, Hyprland, Sway, KDE mit kdotool).", // de
        "Этот сеанс рабочего стола не сообщает активное окно, поэтому фоновый трафик нельзя выделить (поддерживаются: Windows, macOS, X11, Hyprland, Sway, KDE с kdotool).", // ru
        "当前桌面会话不提供活动窗口信息，因此无法区分后台用量（支持：Windows、macOS、X11、Hyprland、Sway、带 kdotool 的 KDE）。", // zh
        "このデスクトップセッションはアクティブなウィンドウを通知しないため、バックグラウンドの使用量を区別できません（対応：Windows、macOS、X11、Hyprland、Sway、kdotool 導入の KDE）。", // ja
        "جلسة سطح المكتب هذه لا تُبلغ عن النافذة النشطة، لذا لا يمكن فصل استخدام الخلفية (المدعوم: Windows وmacOS وX11 وHyprland وSway وKDE مع kdotool).", // ar
        "این نشست دسکتاپ پنجره فعال را گزارش نمی‌کند، پس مصرف پس‌زمینه جدا نمی‌شود (پشتیبانی: Windows، macOS، X11، Hyprland، Sway، KDE با kdotool).", // fa
        "یہ ڈیسک ٹاپ سیشن فعال ونڈو نہیں بتاتا، اس لیے پس منظر کا استعمال الگ نہیں ہو سکتا (معاونت: Windows، macOS، X11، Hyprland، Sway، KDE مع kdotool)۔", // ur
        "הפעלת שולחן העבודה הזו לא מדווחת על החלון הפעיל, ולכן אי אפשר להפריד שימוש ברקע (נתמך: Windows,‏ macOS,‏ X11,‏ Hyprland,‏ Sway,‏ KDE עם kdotool).", // he
        "यह डेस्कटॉप सत्र सक्रिय विंडो नहीं बताता, इसलिए बैकग्राउंड उपयोग अलग नहीं किया जा सकता (समर्थित: Windows, macOS, X11, Hyprland, Sway, kdotool के साथ KDE)।", // hi
        "এই ডেস্কটপ সেশন সক্রিয় উইন্ডো জানায় না, তাই ব্যাকগ্রাউন্ড ব্যবহার আলাদা করা যায় না (সমর্থিত: Windows, macOS, X11, Hyprland, Sway, kdotool সহ KDE)।", // bn
        "이 데스크톱 세션은 활성 창을 알려 주지 않아 백그라운드 사용량을 구분할 수 없습니다(지원: Windows, macOS, X11, Hyprland, Sway, kdotool이 있는 KDE).", // ko
        "Bu masaüstü oturumu etkin pencereyi bildirmediği için arka plan kullanımı ayrılamaz (desteklenen: Windows, macOS, X11, Hyprland, Sway, kdotool ile KDE).", // tr
        "Questa sessione desktop non indica la finestra attiva, quindi l'uso in background non può essere separato (supportati: Windows, macOS, X11, Hyprland, Sway, KDE con kdotool).", // it
        "Phiên màn hình này không cho biết cửa sổ đang hoạt động nên không thể tách dữ liệu nền (hỗ trợ: Windows, macOS, X11, Hyprland, Sway, KDE có kdotool).", // vi
        "เซสชันเดสก์ท็อปนี้ไม่แจ้งหน้าต่างที่ใช้งานอยู่ จึงแยกการใช้งานเบื้องหลังไม่ได้ (รองรับ: Windows, macOS, X11, Hyprland, Sway, KDE ที่มี kdotool)", // th
        "Ta sesja pulpitu nie podaje aktywnego okna, więc nie można wyodrębnić użycia w tle (obsługiwane: Windows, macOS, X11, Hyprland, Sway, KDE z kdotool).", // pl
        "Цей сеанс робочого столу не повідомляє активне вікно, тож фоновий трафік не можна відокремити (підтримуються: Windows, macOS, X11, Hyprland, Sway, KDE з kdotool).", // uk
        "Deze bureaubladsessie meldt het actieve venster niet, dus achtergrondgebruik kan niet worden gescheiden (ondersteund: Windows, macOS, X11, Hyprland, Sway, KDE met kdotool).", // nl
        "Hindi iniuulat ng desktop session na ito ang aktibong window, kaya hindi maihihiwalay ang background na paggamit (suportado: Windows, macOS, X11, Hyprland, Sway, KDE na may kdotool).", // fil
    ],
    }
    rust {
    yesterday: [
        "Yesterday", // en
        "Kemarin", // id
        "Semalam", // ms
        "Ayer", // es
        "Ontem", // pt
        "Hier", // fr
        "Gestern", // de
        "Вчера", // ru
        "昨天", // zh
        "昨日", // ja
        "أمس", // ar
        "دیروز", // fa
        "کل", // ur
        "אתמול", // he
        "कल", // hi
        "গতকাল", // bn
        "어제", // ko
        "Dün", // tr
        "Ieri", // it
        "Hôm qua", // vi
        "เมื่อวาน", // th
        "Wczoraj", // pl
        "Учора", // uk
        "Gisteren", // nl
        "Kahapon", // fil
    ],
    background: [
        "background", // en
        "latar belakang", // id
        "latar belakang", // ms
        "segundo plano", // es
        "segundo plano", // pt
        "arrière-plan", // fr
        "Hintergrund", // de
        "фон", // ru
        "后台", // zh
        "バックグラウンド", // ja
        "الخلفية", // ar
        "پس‌زمینه", // fa
        "پس منظر", // ur
        "רקע", // he
        "बैकग्राउंड", // hi
        "ব্যাকগ্রাউন্ড", // bn
        "백그라운드", // ko
        "arka plan", // tr
        "in background", // it
        "nền", // vi
        "เบื้องหลัง", // th
        "w tle", // pl
        "фон", // uk
        "achtergrond", // nl
        "background", // fil
    ],
    cellular: [
        "Tethering/Cellular", // en
        "Tethering/Seluler", // id
        "Tethering/Selular", // ms
        "Anclaje/Móvil", // es
        "Ancoragem/Celular", // pt
        "Partage/Cellulaire", // fr
        "Tethering/Mobilfunk", // de
        "Модем/Мобильная", // ru
        "网络共享/蜂窝", // zh
        "テザリング/モバイル", // ja
        "ربط/خلوي", // ar
        "اشتراک‌گذاری/سلولی", // fa
        "ٹیتھرنگ/سیلولر", // ur
        "שיתוף/סלולרי", // he
        "टेदरिंग/सेलुलर", // hi
        "টিথারিং/সেলুলার", // bn
        "테더링/모바일", // ko
        "Paylaşım/Hücresel", // tr
        "Tethering/Cellulare", // it
        "Chia sẻ/Di động", // vi
        "แชร์เน็ต/มือถือ", // th
        "Tethering/Komórkowa", // pl
        "Модем/Мобільна", // uk
        "Tethering/Mobiel", // nl
        "Tethering/Cellular", // fil
    ],
    hotspot: [
        "Hotspot", // en
        "Hotspot", // id
        "Hotspot", // ms
        "Punto de acceso", // es
        "Ponto de acesso", // pt
        "Point d'accès", // fr
        "Hotspot", // de
        "Точка доступа", // ru
        "热点", // zh
        "ホットスポット", // ja
        "نقطة اتصال", // ar
        "هات‌اسپات", // fa
        "ہاٹ اسپاٹ", // ur
        "נקודה חמה", // he
        "हॉटस्पॉट", // hi
        "হটস্পট", // bn
        "핫스팟", // ko
        "Erişim noktası", // tr
        "Hotspot", // it
        "Điểm phát", // vi
        "ฮอตสปอต", // th
        "Hotspot", // pl
        "Точка доступу", // uk
        "Hotspot", // nl
        "Hotspot", // fil
    ],
    other: [
        "Other", // en
        "Lainnya", // id
        "Lain-lain", // ms
        "Otra", // es
        "Outra", // pt
        "Autre", // fr
        "Andere", // de
        "Другое", // ru
        "其他", // zh
        "その他", // ja
        "أخرى", // ar
        "سایر", // fa
        "دیگر", // ur
        "אחר", // he
        "अन्य", // hi
        "অন্যান্য", // bn
        "기타", // ko
        "Diğer", // tr
        "Altro", // it
        "Khác", // vi
        "อื่น ๆ", // th
        "Inne", // pl
        "Інше", // uk
        "Overig", // nl
        "Iba pa", // fil
    ],
    app_system: [
        "System", // en
        "Sistem", // id
        "Sistem", // ms
        "Sistema", // es
        "Sistema", // pt
        "Système", // fr
        "System", // de
        "Система", // ru
        "系统", // zh
        "システム", // ja
        "النظام", // ar
        "سیستم", // fa
        "سسٹم", // ur
        "מערכת", // he
        "सिस्टम", // hi
        "সিস্টেম", // bn
        "시스템", // ko
        "Sistem", // tr
        "Sistema", // it
        "Hệ thống", // vi
        "ระบบ", // th
        "System", // pl
        "Система", // uk
        "Systeem", // nl
        "System", // fil
    ],
    app_other: [
        "Other (UDP & system)", // en
        "Lainnya (UDP & sistem)", // id
        "Lain-lain (UDP & sistem)", // ms
        "Otros (UDP y sistema)", // es
        "Outros (UDP e sistema)", // pt
        "Autres (UDP et système)", // fr
        "Sonstiges (UDP & System)", // de
        "Прочее (UDP и система)", // ru
        "其他（UDP 和系统）", // zh
        "その他（UDP とシステム）", // ja
        "أخرى (UDP والنظام)", // ar
        "سایر (UDP و سیستم)", // fa
        "دیگر (UDP اور سسٹم)", // ur
        "אחר (UDP ומערכת)", // he
        "अन्य (UDP और सिस्टम)", // hi
        "অন্যান্য (UDP ও সিস্টেম)", // bn
        "기타(UDP 및 시스템)", // ko
        "Diğer (UDP ve sistem)", // tr
        "Altro (UDP e sistema)", // it
        "Khác (UDP và hệ thống)", // vi
        "อื่น ๆ (UDP และระบบ)", // th
        "Inne (UDP i system)", // pl
        "Інше (UDP і система)", // uk
        "Overig (UDP & systeem)", // nl
        "Iba pa (UDP at system)", // fil
    ],
    app_hotspot: [
        "Hotspot devices", // en
        "Perangkat hotspot", // id
        "Peranti hotspot", // ms
        "Dispositivos del punto de acceso", // es
        "Dispositivos do ponto de acesso", // pt
        "Appareils du point d'accès", // fr
        "Hotspot-Geräte", // de
        "Устройства точки доступа", // ru
        "热点设备", // zh
        "ホットスポットの端末", // ja
        "أجهزة نقطة الاتصال", // ar
        "دستگاه‌های هات‌اسپات", // fa
        "ہاٹ اسپاٹ ڈیوائسز", // ur
        "מכשירי הנקודה החמה", // he
        "हॉटस्पॉट डिवाइस", // hi
        "হটস্পট ডিভাইস", // bn
        "핫스팟 기기", // ko
        "Erişim noktası cihazları", // tr
        "Dispositivi hotspot", // it
        "Thiết bị điểm phát", // vi
        "อุปกรณ์ฮอตสปอต", // th
        "Urządzenia hotspotu", // pl
        "Пристрої точки доступу", // uk
        "Hotspotapparaten", // nl
        "Mga device sa hotspot", // fil
    ],
    weekdays: [
        "Mon Tue Wed Thu Fri Sat Sun", // en
        "Sen Sel Rab Kam Jum Sab Min", // id
        "Isn Sel Rab Kha Jum Sab Ahd", // ms
        "lun mar mié jue vie sáb dom", // es
        "seg ter qua qui sex sáb dom", // pt
        "lun. mar. mer. jeu. ven. sam. dim.", // fr
        "Mo Di Mi Do Fr Sa So", // de
        "Пн Вт Ср Чт Пт Сб Вс", // ru
        "周一 周二 周三 周四 周五 周六 周日", // zh
        "月 火 水 木 金 土 日", // ja
        "إثن ثلا أرب خمي جمع سبت أحد", // ar
        "د س چ پ ج ش ی", // fa
        "پیر منگل بدھ جمعرات جمعہ ہفتہ اتوار", // ur
        "ב׳ ג׳ ד׳ ה׳ ו׳ ש׳ א׳", // he
        "सोम मंगल बुध गुरु शुक्र शनि रवि", // hi
        "সোম মঙ্গল বুধ বৃহঃ শুক্র শনি রবি", // bn
        "월 화 수 목 금 토 일", // ko
        "Pzt Sal Çar Per Cum Cmt Paz", // tr
        "lun mar mer gio ven sab dom", // it
        "T2 T3 T4 T5 T6 T7 CN", // vi
        "จ. อ. พ. พฤ. ศ. ส. อา.", // th
        "pon. wt. śr. czw. pt. sob. niedz.", // pl
        "Пн Вт Ср Чт Пт Сб Нд", // uk
        "ma di wo do vr za zo", // nl
        "Lun Mar Miy Huw Biy Sab Lin", // fil
    ],
    service_name: [
        "Data Watch service", // en
        "Layanan Data Watch", // id
        "Perkhidmatan Data Watch", // ms
        "Servicio Data Watch", // es
        "Serviço Data Watch", // pt
        "Service Data Watch", // fr
        "Data-Watch-Dienst", // de
        "Служба Data Watch", // ru
        "Data Watch 服务", // zh
        "Data Watch サービス", // ja
        "خدمة Data Watch", // ar
        "سرویس Data Watch", // fa
        "Data Watch سروس", // ur
        "שירות Data Watch", // he
        "Data Watch सेवा", // hi
        "Data Watch সার্ভিস", // bn
        "Data Watch 서비스", // ko
        "Data Watch hizmeti", // tr
        "Servizio Data Watch", // it
        "Dịch vụ Data Watch", // vi
        "บริการ Data Watch", // th
        "Usługa Data Watch", // pl
        "Служба Data Watch", // uk
        "Data Watch-service", // nl
        "Serbisyo ng Data Watch", // fil
    ],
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
        assert_eq!(from_locale("ar-SA"), 10);
        assert_eq!(from_locale("iw_IL"), 13);
        assert_eq!(from_locale("nl-NL"), 23);
        assert_eq!(from_locale("tl-PH"), 24);
        assert_eq!(from_locale("sw-KE"), 0);
        assert_eq!(from_locale(""), 0);
    }

    #[test]
    fn rtl_languages() {
        let rtl: Vec<&str> = (0..N as i32).filter(|&l| is_rtl(l)).map(code).collect();
        assert_eq!(rtl, ["ar", "fa", "ur", "he"]);
        assert!(!is_rtl(0));
    }

    #[test]
    fn codes_are_unique() {
        let mut c: Vec<&str> = LOCALES.iter().flat_map(|l| l.iter().copied()).collect();
        let n = c.len();
        c.sort();
        c.dedup();
        assert_eq!(c.len(), n);
    }

    #[test]
    fn out_of_range_falls_back() {
        assert_eq!(tr(99).overview, tr(N as i32 - 1).overview);
        assert_eq!(tr(-1).overview, "Overview");
    }
}
