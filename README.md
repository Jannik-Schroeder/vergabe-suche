<a id="readme-top"></a>

<div align="center">
  <h1>Vergabe-Suche</h1>
  <p>Deutsche Ausschreibungen im Terminal finden.<br>Ein Tagesexport, ein Suchbegriff, direkte Links zu den amtlichen Dokumenten.</p>

  <p>
    <a href="https://github.com/Jannik-Schroeder/vergabe-suche/stargazers"><img src="https://img.shields.io/github/stars/Jannik-Schroeder/vergabe-suche?label=Stars" alt="GitHub Stars"></a>
    <a href="https://github.com/Jannik-Schroeder/vergabe-suche/issues"><img src="https://img.shields.io/github/issues/Jannik-Schroeder/vergabe-suche?label=Issues" alt="Offene Issues"></a>
    <a href="https://github.com/Jannik-Schroeder/vergabe-suche/pulls"><img src="https://img.shields.io/github/issues-pr/Jannik-Schroeder/vergabe-suche?label=Pull%20Requests" alt="Offene Pull Requests"></a>
    <br>
    <a href="https://www.rust-lang.org/de/"><img src="https://img.shields.io/badge/Rust-CLI-b7410e?logo=rust" alt="Rust CLI"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/Lizenz-MIT-227a54" alt="MIT-Lizenz"></a>
  </p>

  <h3>Ausschreibungen ohne Installation finden?</h3>
  <p>
    <strong><a href="https://anotherdata.de/">Direkt auf anotherdata.de starten »</a></strong><br>
    Deutsche und europäische Ausschreibungen über längere Zeiträume durchsuchen<br>
    Suchagenten einrichten und neue Treffer per E-Mail erhalten<br>
    Dokumente auswerten und Ergebnisse per API oder MCP abrufen
  </p>
  <p>
    <a href="https://anotherdata.de/ausschreibungen-api/">API und MCP ansehen</a> ·
    <a href="https://github.com/Jannik-Schroeder/vergabe-suche/issues/new">Fehler melden</a> ·
    <a href="https://github.com/Jannik-Schroeder/vergabe-suche/issues/new">Funktion vorschlagen</a>
  </p>
</div>

---

## Schnellstart

Die freie CLI durchsucht die Titel von Verfahren und Losen direkt auf deinem Rechner. Du brauchst weder ein Konto noch einen API-Schlüssel. Die CLI und die gehostete Plattform werden von Another Data entwickelt.

### Voraussetzungen

Du brauchst Git, eine aktuelle stabile [Rust-Installation mit Cargo](https://rustup.rs/) und einen Internetzugang. Beim ersten Start lädt Cargo die Abhängigkeiten und kompiliert das Programm.

### Installation und erste Suche

```sh
git clone https://github.com/Jannik-Schroeder/vergabe-suche.git
cd vergabe-suche
cargo run --locked --release -- 2026-12-22 Reinigung
```

### Suchbeispiele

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

Die [Open-Data-Schnittstelle des Bekanntmachungsservice](https://oeffentlichevergabe.de/ui/de/publicationPolicy) liefert den Tagesexport als ZIP-Datei. Das Programm liest `notice.csv` und `purpose.csv` im Arbeitsspeicher. Es lädt keine Vergabeunterlagen herunter. Der Suchbegriff bleibt lokal. Die Anfrage an den Anbieter enthält den gewählten Tag und das Exportformat. Es gibt keine Telemetrie.

## Entwicklung

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

Der Programmcode steht unter der [MIT-Lizenz](LICENSE). Für die amtlichen Exportdaten gilt laut Anbieter CC0 1.0.

<p align="right"><a href="#readme-top">Nach oben</a></p>
