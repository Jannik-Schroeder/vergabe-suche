# Vergabe-Suche

Welche Ausschreibungen hatten gestern „Reinigung“ im Titel? Dieses kleine Rust-Werkzeug lädt einen Tagesexport des deutschen Bekanntmachungsservice und durchsucht die Titel von Verfahren und Losen direkt auf deinem Rechner. Du brauchst weder ein Konto noch einen API-Schlüssel.

## In einer Minute ausprobieren

Du brauchst Git, eine aktuelle stabile [Rust-Installation mit Cargo](https://rustup.rs/) und einen Internetzugang. Beim ersten Start lädt Cargo die Abhängigkeiten und kompiliert das Programm.

```sh
git clone https://github.com/Jannik-Schroeder/vergabe-suche.git
cd vergabe-suche
cargo run --locked --release -- 2026-12-22 Reinigung
```

Der erste Parameter ist ein abgeschlossener Kalendertag im Format `JJJJ-MM-TT`. Der zweite ist dein Suchbegriff. Für mehrere Wörter setzt du Anführungszeichen.

```sh
cargo run --locked --release -- 2026-12-22 "Reinigung der"
cargo run --locked --release -- 2026-12-22 Schule
```

Bei unserer Gegenprobe im Export vom 22. Dezember 2026 enthielten 10 Wettbewerbsbekanntmachungen „Reinigung“ im Verfahrens- oder Lostitel. Bei „Schule“ waren es 29. Der Datenanbieter kann die Tagesexporte nachträglich korrigieren.

## Was als Treffer zählt

- Die Suche berücksichtigt die Wettbewerbsbekanntmachungen (`competition`) im gewählten Tagesexport.
- Die Zeichenfolge muss zusammenhängend im Titel vorkommen. Groß- und Kleinschreibung spielen keine Rolle. „Reinigung“ findet also auch „Gebäudereinigung“.
- Wenn mehrere Lose passen, erscheint dieselbe Bekanntmachungsversion einmal. Das Programm gibt alle Treffer dieser Suche aus.
- Der Link führt zum amtlichen Dokument. Dort kannst du Fristen, Änderungen und Teilnahmebedingungen prüfen. Die verlinkte Fassung kann inzwischen neuer sein.

Ein leerer Trefferbestand gilt nur für die gewählte Kombination aus Tagesexport und Titel. Aufträge mit anderen Bezeichnungen oder einem Treffer allein in der Leistungsbeschreibung bleiben außen vor. Ein Ausfall der Quelle wird als Fehler gemeldet.

## Daten und Datenschutz

Die [Open-Data-Schnittstelle des Bekanntmachungsservice](https://oeffentlichevergabe.de/ui/de/publicationPolicy) liefert den Tagesexport als ZIP-Datei. Das Programm liest `notice.csv` und `purpose.csv` im Arbeitsspeicher. Es lädt keine Vergabeunterlagen herunter. Der Suchbegriff bleibt lokal. Beim Datenabruf wird nur der gewählte Tag an den Anbieter übermittelt. Es gibt keine Telemetrie.

## Regelmäßig Ausschreibungen beobachten

Wenn du mehrere Zeiträume und Quellen durchsuchen, Dokumente auswerten oder neue Treffer automatisch erhalten möchtest, findest du diese Funktionen bei [Another Data](https://anotherdata.de/). Wir entwickeln auch dieses freie Werkzeug. Es läuft unabhängig von unserem Dienst.

## Entwicklung

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Der Programmcode steht unter der [MIT-Lizenz](LICENSE). Für die amtlichen Exportdaten gilt laut Anbieter CC0 1.0.
