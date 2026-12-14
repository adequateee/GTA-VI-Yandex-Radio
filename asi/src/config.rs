//! Configuration from `vi_radio.toml` next to the DLL.
//! Defaults target Yandex Music Rusted (`yamusic_rusted.exe` / `YandexMusic.Rusted`) as "Kitsune Radio",
//! while letting the user point the station at any Windows SMTC media player without recompiling.
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

pub const DEFAULT_PROCESS: &str = "yamusic_rusted.exe";
pub const DEFAULT_AUMID: &str = "YandexMusic.Rusted";
pub const DEFAULT_STATION_NAME: &str = "Kitsune Radio";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// Executable file name of the media player (e.g. `yamusic_rusted.exe` or `Spotify.exe`).
    pub process_name: String,
    /// Case-insensitive substring matched against Windows SMTC `SourceAppUserModelId`.
    pub aumid: String,
    /// Station name shown on the GTA VI radio wheel.
    pub station_name: String,
    /// Optional custom icon path (PNG/JPEG/etc. or raw 256x256 RGBA `.bin`), relative to the DLL folder if not absolute.
    pub icon: Option<String>,
    /// Transliterate Cyrillic song titles and artist names to Latin (useful if the game build's font lacks Cyrillic glyphs).
    pub transliterate: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            process_name: DEFAULT_PROCESS.to_string(),
            aumid: DEFAULT_AUMID.to_string(),
            station_name: DEFAULT_STATION_NAME.to_string(),
            icon: None,
            transliterate: false,
        }
    }
}

impl Config {
    pub fn parse(toml: &str) -> Self {
        let mut cfg = Self::default();
        if let Some(v) = toml_str(toml, "process_name").or_else(|| toml_str(toml, "process")) {
            if !v.is_empty() {
                cfg.process_name = v;
            }
        }
        if let Some(v) = toml_str(toml, "aumid") {
            if !v.is_empty() {
                cfg.aumid = v;
            }
        }
        if let Some(v) = toml_str(toml, "station_name") {
            if !v.is_empty() {
                cfg.station_name = v;
            }
        }
        if let Some(v) = toml_str(toml, "icon") {
            if !v.is_empty() {
                cfg.icon = Some(v);
            }
        }
        if let Some(b) = toml_bool(toml, "transliterate") {
            cfg.transliterate = b;
        }
        cfg
    }

    pub fn is_spotify(&self) -> bool {
        self.process_name.eq_ignore_ascii_case("Spotify.exe")
            || self.aumid.eq_ignore_ascii_case("spotify")
    }

    pub fn matches_process(&self, exe_name: &str) -> bool {
        exe_name.eq_ignore_ascii_case(&self.process_name)
    }

    pub fn matches_session(&self, session_aumid: &str) -> bool {
        if self.aumid.is_empty() {
            return false;
        }
        session_aumid.to_lowercase().contains(&self.aumid.to_lowercase())
    }

    pub fn icon_path(&self, base_dir: &Path) -> Option<PathBuf> {
        let raw = self.icon.as_deref()?;
        let p = Path::new(raw);
        Some(if p.is_absolute() { p.to_path_buf() } else { base_dir.join(p) })
    }
}

static CONFIG: OnceLock<Config> = OnceLock::new();

pub fn get() -> &'static Config {
    CONFIG.get_or_init(|| {
        let toml = std::fs::read_to_string(crate::our_dir().join("vi_radio.toml")).unwrap_or_default();
        Config::parse(&toml)
    })
}

/// Read a string value for `key = value` preserving case and inner spaces (last matching line wins).
/// Strips `#` comments outside quotes and removes one matching pair of `"..."` or `'...'`.
pub fn toml_str(toml: &str, key: &str) -> Option<String> {
    toml.lines().rev().find_map(|line| {
        let clean = strip_comment(line);
        let (k, v) = clean.split_once('=')?;
        if !k.trim().eq_ignore_ascii_case(key) {
            return None;
        }
        let v = v.trim();
        let unquoted = v
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .or_else(|| v.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')));
        Some(unquoted.unwrap_or(v).to_string())
    })
}

pub fn toml_bool(toml: &str, key: &str) -> Option<bool> {
    let v = toml_str(toml, key)?;
    match v.trim().to_ascii_lowercase().as_str() {
        "true" | "on" => Some(true),
        "false" | "off" => Some(false),
        _ => None,
    }
}

pub fn toml_num(toml: &str, key: &str) -> Option<f64> {
    toml_str(toml, key)?.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

fn strip_comment(line: &str) -> &str {
    let mut quote: Option<u8> = None;
    let bytes = line.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        match quote {
            Some(q) if b == q => quote = None,
            Some(_) => {}
            None if b == b'"' || b == b'\'' => quote = Some(b),
            None if b == b'#' => return &line[..i],
            None => {}
        }
    }
    line
}

/// Transliterate Russian/Ukrainian Cyrillic characters into readable ASCII Latin while keeping everything else untouched.
pub fn transliterate_cyrillic(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            'А' => out.push('A'),   'а' => out.push('a'),
            'Б' => out.push('B'),   'б' => out.push('b'),
            'В' => out.push('V'),   'в' => out.push('v'),
            'Г' => out.push('G'),   'г' => out.push('g'),
            'Ґ' => out.push('G'),   'ґ' => out.push('g'),
            'Д' => out.push('D'),   'д' => out.push('d'),
            'Е' => out.push('E'),   'е' => out.push('e'),
            'Ё' => out.push_str("Yo"), 'ё' => out.push_str("yo"),
            'Є' => out.push_str("Ye"), 'є' => out.push_str("ye"),
            'Ж' => out.push_str("Zh"), 'ж' => out.push_str("zh"),
            'З' => out.push('Z'),   'з' => out.push('z'),
            'И' => out.push('I'),   'и' => out.push('i'),
            'І' => out.push('I'),   'і' => out.push('i'),
            'Ї' => out.push_str("Yi"), 'ї' => out.push_str("yi"),
            'Й' => out.push('Y'),   'й' => out.push('y'),
            'К' => out.push('K'),   'к' => out.push('k'),
            'Л' => out.push('L'),   'л' => out.push('l'),
            'М' => out.push('M'),   'м' => out.push('m'),
            'Н' => out.push('N'),   'н' => out.push('n'),
            'О' => out.push('O'),   'о' => out.push('o'),
            'П' => out.push('P'),   'п' => out.push('p'),
            'Р' => out.push('R'),   'р' => out.push('r'),
            'С' => out.push('S'),   'с' => out.push('s'),
            'Т' => out.push('T'),   'т' => out.push('t'),
            'У' => out.push('U'),   'у' => out.push('u'),
            'Ф' => out.push('F'),   'ф' => out.push('f'),
            'Х' => out.push_str("Kh"), 'х' => out.push_str("kh"),
            'Ц' => out.push_str("Ts"), 'ц' => out.push_str("ts"),
            'Ч' => out.push_str("Ch"), 'ч' => out.push_str("ch"),
            'Ш' => out.push_str("Sh"), 'ш' => out.push_str("sh"),
            'Щ' => out.push_str("Shch"), 'щ' => out.push_str("shch"),
            'Ъ' | 'ъ' | 'Ь' | 'ь' => {}
            'Ы' => out.push('Y'),   'ы' => out.push('y'),
            'Э' => out.push('E'),   'э' => out.push('e'),
            'Ю' => out.push_str("Yu"), 'ю' => out.push_str("yu"),
            'Я' => out.push_str("Ya"), 'я' => out.push_str("ya"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_target_yamusic_rusted() {
        let cfg = Config::parse("");
        assert_eq!(cfg.process_name, "yamusic_rusted.exe");
        assert_eq!(cfg.aumid, "YandexMusic.Rusted");
        assert_eq!(cfg.station_name, "Kitsune Radio");
        assert_eq!(cfg.icon, None);
        assert!(!cfg.transliterate);
        assert!(!cfg.is_spotify());
        assert!(cfg.matches_process("YAMUSIC_RUSTED.EXE"));
        assert!(cfg.matches_session("YandexMusic.Rusted"));
        assert!(!cfg.matches_session("Spotify.exe"));
    }

    #[test]
    fn parses_custom_values_preserving_spaces_and_case() {
        let toml = r#"
            # station config
            station_name = "Yandex Music #1" # inline comment
            process_name = "MyPlayer.exe"
            aumid = 'My.Player.Id'
            icon = "custom/radio.png"
            transliterate = true
        "#;
        let cfg = Config::parse(toml);
        assert_eq!(cfg.station_name, "Yandex Music #1");
        assert_eq!(cfg.process_name, "MyPlayer.exe");
        assert_eq!(cfg.aumid, "My.Player.Id");
        assert_eq!(cfg.icon.as_deref(), Some("custom/radio.png"));
        assert!(cfg.transliterate);
    }

    #[test]
    fn can_switch_back_to_spotify() {
        let cfg = Config::parse("process_name = \"Spotify.exe\"\naumid = \"spotify\"\nstation_name = \"Spotify\"");
        assert!(cfg.is_spotify());
        assert!(cfg.matches_process("spotify.exe"));
        assert!(cfg.matches_session("SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify"));
    }

    #[test]
    fn transliterates_cyrillic_cleanly() {
        assert_eq!(transliterate_cyrillic("Кино - Группа крови"), "Kino - Gruppa krovi");
        assert_eq!(transliterate_cyrillic("Ёлка & Щенки (Remix)"), "Yolka & Shchenki (Remix)");
        assert_eq!(transliterate_cyrillic("Don Toliver - No Pole"), "Don Toliver - No Pole");
    }
}
