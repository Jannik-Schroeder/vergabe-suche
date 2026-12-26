//! Standalone public-source search. No account, cache, database or credentials.
use chrono::NaiveDate;
use csv::{ReaderBuilder, StringRecord};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Cursor, Read},
    time::Duration,
};
use uuid::Uuid;

pub type Result<T> = std::result::Result<T, String>;
pub const MAX_ARCHIVE: u64 = 32 * 1024 * 1024;
const MAX_FILE: u64 = 64 * 1024 * 1024;
const MAX_EXPANDED: u64 = 256 * 1024 * 1024;
const MAX_ENTRIES: usize = 128;
const MAX_ROWS: usize = 500_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub id: String,
    pub version: u32,
    pub title: String,
}

impl Hit {
    pub fn source_url(&self) -> String {
        format!(
            "https://oeffentlichevergabe.de/api/notices/{}?format=pdf",
            self.id
        )
    }
}

pub fn completed_day(day: &str, today: NaiveDate) -> Result<NaiveDate> {
    let parsed = NaiveDate::parse_from_str(day, "%Y-%m-%d")
        .map_err(|_| "Datum muss JJJJ-MM-TT sein.".to_owned())?;
    if parsed.format("%Y-%m-%d").to_string() != day || parsed >= today {
        return Err("Datum muss ein abgeschlossener Kalendertag in Deutschland sein.".into());
    }
    if parsed < NaiveDate::from_ymd_opt(1, 1, 1).unwrap() {
        return Err("Datum muss ein positives Kalenderjahr enthalten.".into());
    }
    Ok(parsed)
}

pub fn validate_phrase(phrase: &str) -> Result<()> {
    if phrase.trim().is_empty() || phrase.len() > 1024 || phrase.chars().any(char::is_control) {
        return Err("Suchphrase muss 1 bis 1024 Bytes ohne Steuerzeichen enthalten.".into());
    }
    Ok(())
}

/// No query phrase is sent: the fixed public URL contains only the validated day.
pub fn download(day: NaiveDate) -> Result<Vec<u8>> {
    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(60))
        .user_agent(concat!("vergabe-suche/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|_| "HTTP-Client konnte nicht gestartet werden.".to_owned())?;
    let response = client
        .get(format!(
            "https://oeffentlichevergabe.de/api/notice-exports?pubDay={day}&format=csv.zip"
        ))
        .send()
        .map_err(|_| "Tagesexport nicht erreichbar (Netzwerk oder Zeitlimit).".to_owned())?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Err("Für diesen Tag ist kein Tagesexport verfügbar (HTTP 404).".into());
    }
    if response.status() != reqwest::StatusCode::OK {
        return Err(format!(
            "Tagesexport nicht verfügbar (HTTP {}).",
            response.status().as_u16()
        ));
    }
    if response.content_length().is_some_and(|n| n > MAX_ARCHIVE) {
        return Err("Tagesexport überschreitet das ZIP-Größenlimit (32 MiB).".into());
    }
    read_bounded(response, MAX_ARCHIVE, "ZIP-Download")
}

fn read_bounded(reader: impl Read, cap: u64, label: &str) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader
        .take(cap + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| format!("{label} konnte nicht vollständig gelesen werden."))?;
    if bytes.is_empty() || bytes.len() as u64 > cap {
        return Err(format!(
            "{label} ist leer oder überschreitet das Größenlimit."
        ));
    }
    Ok(bytes)
}

fn column(headers: &StringRecord, name: &str) -> Result<usize> {
    let indices: Vec<_> = headers
        .iter()
        .enumerate()
        .filter_map(|(i, h)| (h == name).then_some(i))
        .collect();
    match indices.as_slice() {
        [index] => Ok(*index),
        _ => Err(format!(
            "CSV-Spalte {name} fehlt oder ist mehrfach vorhanden."
        )),
    }
}

fn identity(row: &StringRecord, id: usize, version: usize) -> Result<(String, u32)> {
    let raw = &row[id];
    let parsed = Uuid::parse_str(raw).map_err(|_| "Ungültige Bekanntmachungs-UUID.".to_owned())?;
    if raw.len() != 36 || parsed.is_nil() {
        return Err("Bekanntmachungs-ID muss eine vollständige UUID sein.".into());
    }
    let raw_version = &row[version];
    if raw_version.is_empty() || !raw_version.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Ungültige Bekanntmachungsversion.".into());
    }
    let version = raw_version
        .parse::<u32>()
        .map_err(|_| "Ungültige Bekanntmachungsversion.".to_owned())?;
    if version == 0 {
        return Err("Bekanntmachungsversion muss positiv sein.".into());
    }
    Ok((parsed.hyphenated().to_string(), version))
}

/// Remove terminal controls, bidi overrides and invisible formatting characters.
pub fn terminal_title(raw: &str) -> String {
    raw.chars()
        .map(|c| if c.is_whitespace() { ' ' } else { c })
        .filter(|c| {
            !c.is_control()
                && !matches!(*c, '\u{00ad}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Validate the entire bounded archive before returning any result to stdout.
pub fn search_archive(bytes: &[u8], day: NaiveDate, phrase: &str) -> Result<Vec<Hit>> {
    validate_phrase(phrase)?;
    if bytes.len() as u64 > MAX_ARCHIVE {
        return Err("ZIP-Größenlimit überschritten.".into());
    }
    preflight_zip(bytes)?;
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))
        .map_err(|_| "Quelle ist kein gültiges ZIP-Archiv.".to_owned())?;
    if zip.len() > MAX_ENTRIES {
        return Err("ZIP enthält zu viele Einträge.".into());
    }
    let mut expanded = 0u64;
    let mut files = BTreeMap::new();
    for i in 0..zip.len() {
        let file = zip
            .by_index(i)
            .map_err(|_| "ZIP-Eintrag kann nicht gelesen werden.".to_owned())?;
        expanded = expanded
            .checked_add(file.size())
            .filter(|n| *n <= MAX_EXPANDED)
            .ok_or("ZIP-Expansion überschreitet 256 MiB.")?;
        if file.name().len() > 4096 || file.enclosed_name().is_none() {
            return Err("Ungültiger ZIP-Dateiname.".into());
        }
        if matches!(file.name(), "notice.csv" | "purpose.csv") {
            let name = file.name().to_owned();
            if file.size() > MAX_FILE || files.contains_key(&name) {
                return Err("Benötigte CSV ist zu groß oder mehrfach vorhanden.".into());
            }
            files.insert(name, read_bounded(file, MAX_FILE, "CSV-Eintrag")?);
        }
    }
    let notices = files
        .remove("notice.csv")
        .ok_or("notice.csv fehlt im Tagesexport.")?;
    let purposes = files
        .remove("purpose.csv")
        .ok_or("purpose.csv fehlt im Tagesexport.")?;
    search_csv(&notices, &purposes, day, phrase)
}

// Bound central-directory allocations before the ZIP library reads its index.
// ZIP64/multi-volume archives are unnecessary for a <=32 MiB, <=128-file day.
fn preflight_zip(bytes: &[u8]) -> Result<()> {
    let start = bytes.len().saturating_sub(65_557);
    let footer = (start..bytes.len().saturating_sub(21))
        .rev()
        .find(|&i| {
            bytes.get(i..i + 4) == Some(b"PK\x05\x06")
                && i + 22 + u16::from_le_bytes([bytes[i + 20], bytes[i + 21]]) as usize
                    == bytes.len()
        })
        .ok_or("ZIP-Endverzeichnis fehlt oder ist ungültig.")?;
    let u16_at = |offset| u16::from_le_bytes([bytes[footer + offset], bytes[footer + offset + 1]]);
    let u32_at = |offset| {
        u32::from_le_bytes(
            bytes[footer + offset..footer + offset + 4]
                .try_into()
                .unwrap(),
        )
    };
    let count = u16_at(10);
    if u16_at(4) != 0
        || u16_at(6) != 0
        || u16_at(8) != count
        || count as usize > MAX_ENTRIES
        || u32_at(12) == u32::MAX
        || u32_at(16) == u32::MAX
        || (footer >= 20 && bytes.get(footer - 20..footer - 16) == Some(b"PK\x06\x07"))
        || (u32_at(12) as u64 + u32_at(16) as u64) > footer as u64
    {
        return Err(
            "ZIP-Verzeichnis überschreitet Grenzen oder benötigt ZIP64/mehrere Datenträger.".into(),
        );
    }
    Ok(())
}

fn csv_reader(bytes: &[u8]) -> csv::Reader<&[u8]> {
    ReaderBuilder::new().flexible(false).from_reader(bytes)
}

fn search_csv(notices: &[u8], purposes: &[u8], day: NaiveDate, phrase: &str) -> Result<Vec<Hit>> {
    let mut reader = csv_reader(notices);
    let headers = reader
        .headers()
        .map_err(|_| "notice.csv hat keinen gültigen UTF-8-Kopf.".to_owned())?
        .clone();
    let id = column(&headers, "noticeIdentifier")?;
    let version = column(&headers, "noticeVersion")?;
    let form = column(&headers, "formType")?;
    let publication = column(&headers, "publicationDate")?;
    let mut forms = BTreeMap::new();
    for (i, row) in reader.records().enumerate() {
        if i >= MAX_ROWS {
            return Err("notice.csv überschreitet das Zeilenlimit.".into());
        }
        let row = row.map_err(|_| "notice.csv ist ungültig oder unvollständig.".to_owned())?;
        let key = identity(&row, id, version)?;
        let publication_day = row[publication]
            .get(..10)
            .ok_or("Ungültiges Veröffentlichungsdatum.")?;
        if NaiveDate::parse_from_str(publication_day, "%Y-%m-%d").ok() != Some(day) {
            return Err("Tagesexport enthält ein abweichendes Veröffentlichungsdatum.".into());
        }
        let competition = &row[form] == "competition";
        if forms
            .insert(key, competition)
            .is_some_and(|old| old != competition)
        {
            return Err("Widersprüchliche Bekanntmachungsversion im Tagesexport.".into());
        }
    }
    let needle = phrase.to_lowercase();
    let mut reader = csv_reader(purposes);
    let headers = reader
        .headers()
        .map_err(|_| "purpose.csv hat keinen gültigen UTF-8-Kopf.".to_owned())?
        .clone();
    let id = column(&headers, "noticeIdentifier")?;
    let version = column(&headers, "noticeVersion")?;
    let title = column(&headers, "title")?;
    let mut matches: BTreeMap<(String, u32), BTreeSet<String>> = BTreeMap::new();
    for (i, row) in reader.records().enumerate() {
        if i >= MAX_ROWS {
            return Err("purpose.csv überschreitet das Zeilenlimit.".into());
        }
        let row = row.map_err(|_| "purpose.csv ist ungültig oder unvollständig.".to_owned())?;
        let key = identity(&row, id, version)?;
        let competition = forms.get(&key).ok_or("Verwaister Titel im Tagesexport.")?;
        if row[title].len() > 32768 {
            return Err("Titel überschreitet das Größenlimit.".into());
        }
        // Match original official text; sanitizing output must not invent a hit.
        if *competition && row[title].to_lowercase().contains(&needle) {
            let cleaned = terminal_title(&row[title]);
            if cleaned.is_empty() {
                return Err("Treffertitel ist nach Steuerzeichenbereinigung leer.".into());
            }
            matches.entry(key).or_default().insert(cleaned);
        }
    }
    Ok(matches
        .into_iter()
        .map(|((id, version), titles)| Hit {
            id,
            version,
            title: titles.into_iter().next().unwrap(),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::FileOptions;

    const A: &str = "00000000-0000-4000-8000-000000000001";
    const B: &str = "00000000-0000-4000-8000-000000000002";
    fn day() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 22).unwrap()
    }
    fn archive(notices: &str, purposes: &str) -> Vec<u8> {
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, data) in [("notice.csv", notices), ("purpose.csv", purposes)] {
            writer.start_file(name, FileOptions::default()).unwrap();
            writer.write_all(data.as_bytes()).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }
    fn notices() -> String {
        format!(
            "noticeIdentifier,noticeVersion,formType,publicationDate\n{B},1,result,2026-12-22\n{A},1,competition,2026-12-22\n{A},2,competition,2026-12-22\n"
        )
    }
    fn purposes() -> String {
        format!(
            "noticeIdentifier,noticeVersion,lotIdentifier,title,description\n{A},1,,Reinigung der Schule,\n{B},1,,Reinigung,\n{A},1,LOT-1,REINIGUNG Los,\n{A},1,LOT-2,Reinigung Los,\n{A},2,,Anderer Titel,Reinigung\n"
        )
    }
    #[test]
    fn matches_main_and_lot_titles_once_per_version_only_competition() {
        let hits = search_archive(&archive(&notices(), &purposes()), day(), "reinigung").unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!((hits[0].id.as_str(), hits[0].version), (A, 1));
        assert_eq!(hits[0].title, "REINIGUNG Los");
        assert_eq!(
            hits[0].source_url(),
            format!("https://oeffentlichevergabe.de/api/notices/{A}?format=pdf")
        );
    }
    #[test]
    fn literal_phrase_no_regex_or_description_match_and_no_limit() {
        let zip = archive(&notices(), &purposes());
        assert!(search_archive(&zip, day(), ".*").unwrap().is_empty());
        assert!(search_archive(&zip, day(), "Reinigung der").unwrap().len() == 1);
        assert_eq!(
            search_archive(&zip, day(), "Anderer").unwrap()[0].version,
            2
        );
        assert!(search_archive(&zip, day(), "fehlt").unwrap().is_empty());
        let mut n = String::from("noticeIdentifier,noticeVersion,formType,publicationDate\n");
        let mut p = String::from("noticeIdentifier,noticeVersion,title\n");
        for i in 1..=125 {
            let id = format!("00000000-0000-4000-8000-{i:012}");
            n.push_str(&format!("{id},1,competition,2026-12-22\n"));
            p.push_str(&format!("{id},1,Reinigung\n"));
        }
        assert_eq!(
            search_archive(&archive(&n, &p), day(), "Reinigung")
                .unwrap()
                .len(),
            125
        );
    }
    #[test]
    fn deterministic_sort_and_unicode_case() {
        let p = format!(
            "noticeIdentifier,noticeVersion,title\n{A},2,ÖFFENTLICHE Reinigung\n{A},1,öffentliche Schule\n"
        );
        let hits = search_archive(&archive(&notices(), &p), day(), "öffentliche").unwrap();
        assert_eq!(
            hits.iter().map(|h| h.version).collect::<Vec<_>>(),
            vec![1, 2]
        );
    }
    #[test]
    fn strips_terminal_controls_and_bidi() {
        let p = format!(
            "noticeIdentifier,noticeVersion,title\n{A},1,Reinigung\u{1b}[31m\u{202e} Schule\u{7}\n"
        );
        let hit = search_archive(&archive(&notices(), &p), day(), "Reinigung")
            .unwrap()
            .remove(0);
        assert!(!hit.title.chars().any(char::is_control));
        assert!(!hit.title.contains('\u{202e}'));
        assert_eq!(terminal_title(" A\u{2028}B \tC\n"), "A B C");
    }
    #[test]
    fn rejects_invalid_uuid_date_version_and_csv() {
        for n in [
            notices().replace(A, "not-an-id"),
            notices().replace(",1,competition", ",0,competition"),
            notices().replace("2026-12-22", "2026-12-21"),
            notices().replace("formType", "missing"),
        ] {
            assert!(search_archive(&archive(&n, &purposes()), day(), "Reinigung").is_err());
        }
        let p = purposes().replace(A, "not-an-id");
        assert!(search_archive(&archive(&notices(), &p), day(), "Reinigung").is_err());
        let p = purposes() + "bad,row\n";
        assert!(search_archive(&archive(&notices(), &p), day(), "Reinigung").is_err());
    }
    #[test]
    fn errors_not_empty_results_for_invalid_or_missing_zip_entries() {
        assert!(search_archive(b"not zip", day(), "Reinigung").is_err());
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        writer
            .start_file("notice.csv", FileOptions::default())
            .unwrap();
        writer.write_all(notices().as_bytes()).unwrap();
        let bytes = writer.finish().unwrap().into_inner();
        assert!(search_archive(&bytes, day(), "Reinigung").is_err());
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        writer
            .start_file("../purpose.csv", FileOptions::default())
            .unwrap();
        writer.write_all(purposes().as_bytes()).unwrap();
        let bytes = writer.finish().unwrap().into_inner();
        assert!(search_archive(&bytes, day(), "Reinigung").is_err());
    }
    #[test]
    fn validates_completed_strict_dates_and_nonempty_phrase() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
        assert_eq!(completed_day("2026-12-22", today).unwrap(), day());
        for invalid in [
            "2026-12-26",
            "2027-01-01",
            "2026-2-2",
            "2026-02-30",
            "x?token=bad",
            "0000-12-31",
        ] {
            assert!(completed_day(invalid, today).is_err());
        }
        for invalid in ["", "  ", "search\nterm", "\u{1b}"] {
            assert!(validate_phrase(invalid).is_err());
        }
        assert!(validate_phrase(&"x".repeat(1025)).is_err());
        assert!(validate_phrase("Reinigung der").is_ok());
    }
    #[test]
    fn bounds_actual_decompressed_read_and_rejects_duplicate_headers() {
        assert!(read_bounded(&b"12345"[..], 4, "test").is_err());
        assert!(read_bounded(&b""[..], 4, "test").is_err());
        let p = format!("noticeIdentifier,noticeVersion,title,title\n{A},1,Reinigung,Reinigung\n");
        assert!(search_archive(&archive(&notices(), &p), day(), "Reinigung").is_err());
        let mut bytes = archive(&notices(), &purposes());
        let footer = bytes.len() - 22;
        bytes[footer + 10..footer + 12].copy_from_slice(&u16::MAX.to_le_bytes());
        assert!(preflight_zip(&bytes).is_err());
        assert!(preflight_zip(b"PK\x05\x06").is_err());
    }
}
