use std::io::{self, Write};

const HELP: &str = "vergabe-suche JJJJ-MM-TT SUCHPHRASE\n\nDurchsucht die Verfahrens- und Lostitel der Wettbewerbsbekanntmachungen\nin einem öffentlichen DÖE-Tagesexport. Mehrere Wörter bitte in Anführungszeichen.\n\nBeispiel: vergabe-suche 2026-12-22 \"Reinigung der\"\n\nDatum: abgeschlossener Kalendertag in Deutschland.\nSuche: wörtliche zusammenhängende Zeichenfolge, ohne Beachtung der Großschreibung.\nDer Suchbegriff bleibt lokal. Keine Anmeldung, Telemetrie oder Speicherung.\nJede passende Bekanntmachungsversion erscheint einmal. Ein Tagesexport ist\nkeine vollständige Deutschland-Suche; amtliche Links können neuere Fassungen zeigen.\n";

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_| "Argumente müssen gültiges UTF-8 sein.".to_owned())
        })
        .collect::<Result<_, _>>()?;
    if args.as_slice() == ["--help"] {
        print!("{HELP}");
        return Ok(());
    }
    if args.len() != 2 {
        return Err("Aufruf: vergabe-suche JJJJ-MM-TT SUCHPHRASE (oder --help).".into());
    }
    let today = chrono::Utc::now()
        .with_timezone(&chrono_tz::Europe::Berlin)
        .date_naive();
    let day = vergabe_suche::completed_day(&args[0], today)?;
    vergabe_suche::validate_phrase(&args[1])?;
    let bytes = vergabe_suche::download(day)?;
    let hits = vergabe_suche::search_archive(&bytes, day, &args[1])?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{} Treffer · ein Tagesexport vom {day}", hits.len())
        .map_err(|_| "Ausgabe konnte nicht geschrieben werden.".to_owned())?;
    for hit in hits {
        writeln!(
            out,
            "{}\n{} · Version {}\n{}\n",
            hit.title,
            hit.id,
            hit.version,
            hit.source_url()
        )
        .map_err(|_| "Ausgabe konnte nicht geschrieben werden.".to_owned())?;
    }
    out.flush()
        .map_err(|_| "Ausgabe konnte nicht geschrieben werden.".to_owned())
}

fn main() {
    if let Err(message) = run() {
        eprintln!("Fehler: {message}");
        std::process::exit(1);
    }
}
