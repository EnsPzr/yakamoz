//! UI strings. Yakamoz follows the operating system's language and falls back to English.
//!
//! Every language here is written in a script the bundled Inter font covers (Latin, Greek,
//! Cyrillic); a test checks that each string renders. Set `YAKAMOZ_LANG=de` (any code below)
//! to try another language without changing the OS setting.
//!
//! Adding a language: append one `lang(...)` entry to [`LANGUAGES`] and run `cargo test`.

/// How a language writes a percentage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Percent {
    /// `%45` (Turkish)
    Prefix,
    /// `45%`
    Suffix,
    /// `45 %` with a narrow no-break space (French, German, Nordic, most Slavic languages)
    Spaced,
}

pub struct Strings {
    /// BCP 47 language code, e.g. `pt` or `sr-Latn`.
    pub code: &'static str,
    /// The language's own name, e.g. `Deutsch`.
    pub name: &'static str,
    pub tooltip: &'static str,
    pub all_displays: &'static str,
    pub built_in: &'static str,
    pub unavailable: &'static str,
    pub no_displays: &'static str,
    pub searching: &'static str,
    pub open_panel: &'static str,
    pub refresh: &'static str,
    pub start_at_login: &'static str,
    pub source_code: &'static str,
    pub quit: &'static str,
    percent: Percent,
}

impl Strings {
    pub fn percent(&self, value: u8) -> String {
        match self.percent {
            Percent::Prefix => format!("%{value}"),
            Percent::Suffix => format!("{value}%"),
            Percent::Spaced => format!("{value}\u{202F}%"),
        }
    }

    #[cfg(test)]
    fn all(&self) -> [&'static str; 12] {
        [
            self.name,
            self.tooltip,
            self.all_displays,
            self.built_in,
            self.unavailable,
            self.no_displays,
            self.searching,
            self.open_panel,
            self.refresh,
            self.start_at_login,
            self.source_code,
            self.quit,
        ]
    }
}

/// `t`: tooltip, all displays, built-in display, unavailable, no displays found,
/// searching, brightness panel, refresh, start at login, source code, quit.
const fn lang(
    code: &'static str,
    name: &'static str,
    percent: Percent,
    t: [&'static str; 11],
) -> Strings {
    Strings {
        code,
        name,
        tooltip: t[0],
        all_displays: t[1],
        built_in: t[2],
        unavailable: t[3],
        no_displays: t[4],
        searching: t[5],
        open_panel: t[6],
        refresh: t[7],
        start_at_login: t[8],
        source_code: t[9],
        quit: t[10],
        percent,
    }
}

use Percent::{Prefix, Spaced, Suffix};

/// English first: it is the fallback.
pub static LANGUAGES: &[Strings] = &[
    lang(
        "en",
        "English",
        Suffix,
        [
            "Yakamoz — display brightness",
            "All displays",
            "Built-in display",
            "unavailable",
            "No controllable displays found",
            "Looking for displays…",
            "Brightness panel",
            "Refresh displays",
            "Start at login",
            "Source code (GitHub)",
            "Quit",
        ],
    ),
    lang(
        "tr",
        "Türkçe",
        Prefix,
        [
            "Yakamoz — ekran parlaklığı",
            "Tüm ekranlar",
            "Dahili ekran",
            "okunamadı",
            "Kontrol edilebilen ekran bulunamadı",
            "Ekranlar aranıyor…",
            "Parlaklık paneli",
            "Ekranları yenile",
            "Oturum açılışında başlat",
            "Kaynak kodu (GitHub)",
            "Çıkış",
        ],
    ),
    lang(
        "az",
        "Azərbaycan dili",
        Suffix,
        [
            "Yakamoz — ekran parlaqlığı",
            "Bütün ekranlar",
            "Daxili ekran",
            "əlçatan deyil",
            "İdarə edilə bilən ekran tapılmadı",
            "Ekranlar axtarılır…",
            "Parlaqlıq paneli",
            "Ekranları yenilə",
            "Girişdə başlat",
            "Mənbə kodu (GitHub)",
            "Çıxış",
        ],
    ),
    lang(
        "de",
        "Deutsch",
        Spaced,
        [
            "Yakamoz — Bildschirmhelligkeit",
            "Alle Bildschirme",
            "Integrierter Bildschirm",
            "nicht verfügbar",
            "Keine steuerbaren Bildschirme gefunden",
            "Suche nach Bildschirmen…",
            "Helligkeitsregler",
            "Bildschirme aktualisieren",
            "Beim Anmelden starten",
            "Quellcode (GitHub)",
            "Beenden",
        ],
    ),
    lang(
        "fr",
        "Français",
        Spaced,
        [
            "Yakamoz — luminosité de l’écran",
            "Tous les écrans",
            "Écran intégré",
            "indisponible",
            "Aucun écran réglable trouvé",
            "Recherche des écrans…",
            "Panneau de luminosité",
            "Actualiser les écrans",
            "Lancer à l’ouverture de session",
            "Code source (GitHub)",
            "Quitter",
        ],
    ),
    lang(
        "es",
        "Español",
        Suffix,
        [
            "Yakamoz — brillo de pantalla",
            "Todas las pantallas",
            "Pantalla integrada",
            "no disponible",
            "No se encontraron pantallas controlables",
            "Buscando pantallas…",
            "Panel de brillo",
            "Actualizar pantallas",
            "Abrir al iniciar sesión",
            "Código fuente (GitHub)",
            "Salir",
        ],
    ),
    lang(
        "pt",
        "Português",
        Suffix,
        [
            "Yakamoz — brilho da tela",
            "Todas as telas",
            "Tela integrada",
            "indisponível",
            "Nenhuma tela controlável encontrada",
            "Procurando telas…",
            "Painel de brilho",
            "Atualizar telas",
            "Abrir ao iniciar sessão",
            "Código-fonte (GitHub)",
            "Sair",
        ],
    ),
    lang(
        "it",
        "Italiano",
        Suffix,
        [
            "Yakamoz — luminosità dello schermo",
            "Tutti gli schermi",
            "Schermo integrato",
            "non disponibile",
            "Nessuno schermo regolabile trovato",
            "Ricerca degli schermi…",
            "Pannello luminosità",
            "Aggiorna schermi",
            "Avvia all’accesso",
            "Codice sorgente (GitHub)",
            "Esci",
        ],
    ),
    lang(
        "ca",
        "Català",
        Spaced,
        [
            "Yakamoz — brillantor de la pantalla",
            "Totes les pantalles",
            "Pantalla integrada",
            "no disponible",
            "No s’han trobat pantalles controlables",
            "S’estan cercant pantalles…",
            "Tauler de brillantor",
            "Actualitza les pantalles",
            "Obre en iniciar la sessió",
            "Codi font (GitHub)",
            "Surt",
        ],
    ),
    lang(
        "ro",
        "Română",
        Spaced,
        [
            "Yakamoz — luminozitatea ecranului",
            "Toate ecranele",
            "Ecran integrat",
            "indisponibil",
            "Nu s-au găsit ecrane controlabile",
            "Se caută ecrane…",
            "Panou de luminozitate",
            "Reîmprospătează ecranele",
            "Pornește la autentificare",
            "Cod sursă (GitHub)",
            "Ieșire",
        ],
    ),
    lang(
        "nl",
        "Nederlands",
        Suffix,
        [
            "Yakamoz — schermhelderheid",
            "Alle schermen",
            "Ingebouwd scherm",
            "niet beschikbaar",
            "Geen bedienbare schermen gevonden",
            "Schermen zoeken…",
            "Helderheidspaneel",
            "Schermen vernieuwen",
            "Starten bij inloggen",
            "Broncode (GitHub)",
            "Afsluiten",
        ],
    ),
    lang(
        "sv",
        "Svenska",
        Spaced,
        [
            "Yakamoz — skärmens ljusstyrka",
            "Alla skärmar",
            "Inbyggd skärm",
            "inte tillgänglig",
            "Inga styrbara skärmar hittades",
            "Letar efter skärmar…",
            "Ljusstyrkepanel",
            "Uppdatera skärmar",
            "Starta vid inloggning",
            "Källkod (GitHub)",
            "Avsluta",
        ],
    ),
    lang(
        "da",
        "Dansk",
        Spaced,
        [
            "Yakamoz — skærmens lysstyrke",
            "Alle skærme",
            "Indbygget skærm",
            "ikke tilgængelig",
            "Ingen styrbare skærme fundet",
            "Leder efter skærme…",
            "Lysstyrkepanel",
            "Opdater skærme",
            "Start ved login",
            "Kildekode (GitHub)",
            "Afslut",
        ],
    ),
    lang(
        "nb",
        "Norsk bokmål",
        Spaced,
        [
            "Yakamoz — skjermens lysstyrke",
            "Alle skjermer",
            "Innebygd skjerm",
            "ikke tilgjengelig",
            "Fant ingen styrbare skjermer",
            "Ser etter skjermer…",
            "Lysstyrkepanel",
            "Oppdater skjermer",
            "Start ved pålogging",
            "Kildekode (GitHub)",
            "Avslutt",
        ],
    ),
    lang(
        "fi",
        "Suomi",
        Spaced,
        [
            "Yakamoz — näytön kirkkaus",
            "Kaikki näytöt",
            "Sisäänrakennettu näyttö",
            "ei käytettävissä",
            "Ohjattavia näyttöjä ei löytynyt",
            "Etsitään näyttöjä…",
            "Kirkkauspaneeli",
            "Päivitä näytöt",
            "Käynnistä kirjautuessa",
            "Lähdekoodi (GitHub)",
            "Lopeta",
        ],
    ),
    lang(
        "et",
        "Eesti",
        Spaced,
        [
            "Yakamoz — ekraani heledus",
            "Kõik ekraanid",
            "Sisseehitatud ekraan",
            "pole saadaval",
            "Juhitavaid ekraane ei leitud",
            "Ekraanide otsimine…",
            "Heleduse paneel",
            "Värskenda ekraane",
            "Käivita sisselogimisel",
            "Lähtekood (GitHub)",
            "Välju",
        ],
    ),
    lang(
        "lv",
        "Latviešu",
        Suffix,
        [
            "Yakamoz — ekrāna spilgtums",
            "Visi ekrāni",
            "Iebūvētais ekrāns",
            "nav pieejams",
            "Netika atrasti vadāmi ekrāni",
            "Meklē ekrānus…",
            "Spilgtuma panelis",
            "Atsvaidzināt ekrānus",
            "Palaist pēc pieteikšanās",
            "Pirmkods (GitHub)",
            "Iziet",
        ],
    ),
    lang(
        "lt",
        "Lietuvių",
        Spaced,
        [
            "Yakamoz — ekrano ryškumas",
            "Visi ekranai",
            "Integruotas ekranas",
            "nepasiekiamas",
            "Valdomų ekranų nerasta",
            "Ieškoma ekranų…",
            "Ryškumo skydelis",
            "Atnaujinti ekranus",
            "Paleisti prisijungus",
            "Šaltinio kodas (GitHub)",
            "Išeiti",
        ],
    ),
    lang(
        "pl",
        "Polski",
        Suffix,
        [
            "Yakamoz — jasność ekranu",
            "Wszystkie ekrany",
            "Wbudowany ekran",
            "niedostępny",
            "Nie znaleziono sterowalnych ekranów",
            "Wyszukiwanie ekranów…",
            "Panel jasności",
            "Odśwież ekrany",
            "Uruchamiaj przy logowaniu",
            "Kod źródłowy (GitHub)",
            "Zakończ",
        ],
    ),
    lang(
        "cs",
        "Čeština",
        Spaced,
        [
            "Yakamoz — jas displeje",
            "Všechny displeje",
            "Vestavěný displej",
            "nedostupné",
            "Nebyly nalezeny žádné ovladatelné displeje",
            "Hledání displejů…",
            "Panel jasu",
            "Obnovit displeje",
            "Spouštět po přihlášení",
            "Zdrojový kód (GitHub)",
            "Ukončit",
        ],
    ),
    lang(
        "sk",
        "Slovenčina",
        Spaced,
        [
            "Yakamoz — jas displeja",
            "Všetky displeje",
            "Vstavaný displej",
            "nedostupné",
            "Nenašli sa žiadne ovládateľné displeje",
            "Hľadajú sa displeje…",
            "Panel jasu",
            "Obnoviť displeje",
            "Spúšťať po prihlásení",
            "Zdrojový kód (GitHub)",
            "Ukončiť",
        ],
    ),
    lang(
        "hu",
        "Magyar",
        Suffix,
        [
            "Yakamoz — kijelző fényereje",
            "Minden kijelző",
            "Beépített kijelző",
            "nem elérhető",
            "Nem található vezérelhető kijelző",
            "Kijelzők keresése…",
            "Fényerőpanel",
            "Kijelzők frissítése",
            "Indítás bejelentkezéskor",
            "Forráskód (GitHub)",
            "Kilépés",
        ],
    ),
    lang(
        "sl",
        "Slovenščina",
        Spaced,
        [
            "Yakamoz — svetlost zaslona",
            "Vsi zasloni",
            "Vgrajeni zaslon",
            "ni na voljo",
            "Ni najdenih nastavljivih zaslonov",
            "Iskanje zaslonov…",
            "Plošča za svetlost",
            "Osveži zaslone",
            "Zaženi ob prijavi",
            "Izvorna koda (GitHub)",
            "Izhod",
        ],
    ),
    lang(
        "hr",
        "Hrvatski",
        Suffix,
        [
            "Yakamoz — svjetlina zaslona",
            "Svi zasloni",
            "Ugrađeni zaslon",
            "nedostupno",
            "Nisu pronađeni upravljivi zasloni",
            "Traženje zaslona…",
            "Ploča svjetline",
            "Osvježi zaslone",
            "Pokreni pri prijavi",
            "Izvorni kod (GitHub)",
            "Izlaz",
        ],
    ),
    lang(
        "sr-Latn",
        "Srpski (latinica)",
        Suffix,
        [
            "Yakamoz — osvetljenost ekrana",
            "Svi ekrani",
            "Ugrađeni ekran",
            "nedostupno",
            "Nisu pronađeni ekrani kojima se može upravljati",
            "Traženje ekrana…",
            "Panel osvetljenosti",
            "Osveži ekrane",
            "Pokreni pri prijavljivanju",
            "Izvorni kod (GitHub)",
            "Izađi",
        ],
    ),
    lang(
        "sr",
        "Српски",
        Suffix,
        [
            "Yakamoz — осветљеност екрана",
            "Сви екрани",
            "Уграђени екран",
            "недоступно",
            "Нису пронађени екрани којима се може управљати",
            "Тражење екрана…",
            "Панел осветљености",
            "Освежи екране",
            "Покрени при пријављивању",
            "Изворни код (GitHub)",
            "Изађи",
        ],
    ),
    lang(
        "bg",
        "Български",
        Suffix,
        [
            "Yakamoz — яркост на екрана",
            "Всички екрани",
            "Вграден екран",
            "недостъпно",
            "Не са намерени управляеми екрани",
            "Търсене на екрани…",
            "Панел за яркост",
            "Обнови екраните",
            "Стартирай при влизане",
            "Изходен код (GitHub)",
            "Изход",
        ],
    ),
    lang(
        "ru",
        "Русский",
        Spaced,
        [
            "Yakamoz — яркость экрана",
            "Все экраны",
            "Встроенный экран",
            "недоступно",
            "Управляемые экраны не найдены",
            "Поиск экранов…",
            "Панель яркости",
            "Обновить экраны",
            "Запускать при входе",
            "Исходный код (GitHub)",
            "Выход",
        ],
    ),
    lang(
        "uk",
        "Українська",
        Spaced,
        [
            "Yakamoz — яскравість екрана",
            "Усі екрани",
            "Вбудований екран",
            "недоступно",
            "Керованих екранів не знайдено",
            "Пошук екранів…",
            "Панель яскравості",
            "Оновити екрани",
            "Запускати під час входу",
            "Вихідний код (GitHub)",
            "Вийти",
        ],
    ),
    lang(
        "kk",
        "Қазақ тілі",
        Suffix,
        [
            "Yakamoz — экран жарықтығы",
            "Барлық экрандар",
            "Кірістірілген экран",
            "қолжетімсіз",
            "Басқарылатын экрандар табылмады",
            "Экрандар ізделуде…",
            "Жарықтық панелі",
            "Экрандарды жаңарту",
            "Кіргенде іске қосу",
            "Бастапқы код (GitHub)",
            "Шығу",
        ],
    ),
    lang(
        "uz",
        "Oʻzbekcha",
        Suffix,
        [
            "Yakamoz — ekran yorqinligi",
            "Barcha ekranlar",
            "Ichki ekran",
            "mavjud emas",
            "Boshqariladigan ekranlar topilmadi",
            "Ekranlar qidirilmoqda…",
            "Yorqinlik paneli",
            "Ekranlarni yangilash",
            "Kirishda ishga tushirish",
            "Manba kodi (GitHub)",
            "Chiqish",
        ],
    ),
    lang(
        "el",
        "Ελληνικά",
        Suffix,
        [
            "Yakamoz — φωτεινότητα οθόνης",
            "Όλες οι οθόνες",
            "Ενσωματωμένη οθόνη",
            "μη διαθέσιμη",
            "Δεν βρέθηκαν οθόνες που μπορούν να ελεγχθούν",
            "Αναζήτηση οθονών…",
            "Πίνακας φωτεινότητας",
            "Ανανέωση οθονών",
            "Εκκίνηση κατά τη σύνδεση",
            "Πηγαίος κώδικας (GitHub)",
            "Έξοδος",
        ],
    ),
    lang(
        "id",
        "Bahasa Indonesia",
        Suffix,
        [
            "Yakamoz — kecerahan layar",
            "Semua layar",
            "Layar bawaan",
            "tidak tersedia",
            "Tidak ada layar yang dapat dikendalikan",
            "Mencari layar…",
            "Panel kecerahan",
            "Segarkan layar",
            "Buka saat masuk",
            "Kode sumber (GitHub)",
            "Keluar",
        ],
    ),
    lang(
        "ms",
        "Bahasa Melayu",
        Suffix,
        [
            "Yakamoz — kecerahan skrin",
            "Semua skrin",
            "Skrin terbina dalam",
            "tidak tersedia",
            "Tiada skrin yang boleh dikawal ditemui",
            "Mencari skrin…",
            "Panel kecerahan",
            "Segar semula skrin",
            "Buka semasa log masuk",
            "Kod sumber (GitHub)",
            "Keluar",
        ],
    ),
    lang(
        "vi",
        "Tiếng Việt",
        Suffix,
        [
            "Yakamoz — độ sáng màn hình",
            "Tất cả màn hình",
            "Màn hình tích hợp",
            "không khả dụng",
            "Không tìm thấy màn hình có thể điều khiển",
            "Đang tìm màn hình…",
            "Bảng độ sáng",
            "Làm mới màn hình",
            "Mở khi đăng nhập",
            "Mã nguồn (GitHub)",
            "Thoát",
        ],
    ),
];

/// The strings for the current user: `YAKAMOZ_LANG`, else the OS language, else English.
pub fn strings() -> &'static Strings {
    let wanted = std::env::var("YAKAMOZ_LANG")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(sys_locale::get_locale)
        .unwrap_or_default();
    find(&wanted)
}

/// Best match for a locale such as `pt-BR`, `nb_NO`, `sr-Latn-RS` or `de`.
pub fn find(locale: &str) -> &'static Strings {
    let locale = locale.to_ascii_lowercase().replace('_', "-");
    let lang = locale.split(['-', '.', '@']).next().unwrap_or("");
    let code = match lang {
        "sr" if locale.contains("latn") => "sr-latn",
        "no" | "nn" => "nb",
        "in" => "id", // old Java/Android code for Indonesian
        other => other,
    };
    LANGUAGES
        .iter()
        .find(|s| s.code.eq_ignore_ascii_case(code))
        .unwrap_or(&LANGUAGES[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locales_resolve() {
        assert_eq!(find("tr-TR").code, "tr");
        assert_eq!(find("pt_BR.UTF-8").code, "pt");
        assert_eq!(find("nb-NO").code, "nb");
        assert_eq!(find("no").code, "nb");
        assert_eq!(find("sr-Latn-RS").code, "sr-Latn");
        assert_eq!(find("sr-RS").code, "sr");
        assert_eq!(find("zh-Hans-CN").code, "en"); // unsupported → English
        assert_eq!(find("").code, "en");
    }

    #[test]
    fn every_language_is_complete_unique_and_renderable() {
        let fonts = crate::text::Fonts::load();
        let mut codes = std::collections::HashSet::new();
        for l in LANGUAGES {
            assert!(codes.insert(l.code), "duplicate language {}", l.code);
            for s in l.all() {
                assert!(!s.trim().is_empty(), "{}: empty string", l.code);
                if let Some(c) = fonts.missing_glyph(s) {
                    panic!(
                        "{}: the bundled font has no glyph for {c:?} in {s:?}",
                        l.code
                    );
                }
            }
            assert!(fonts.missing_glyph(&l.percent(100)).is_none());
        }
    }

    #[test]
    fn percent_styles() {
        assert_eq!(find("tr").percent(45), "%45");
        assert_eq!(find("en").percent(45), "45%");
        assert_eq!(find("fr").percent(45), "45\u{202F}%");
    }
}
