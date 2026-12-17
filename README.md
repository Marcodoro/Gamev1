# St. Klemm – Nachtdienst

Ein spielbarer Krankenhaus-Prototyp mit Bevy 0.20.1 und bevy_rapier3d 0.37. Pro Nacht kommen drei Fälle. Der letzte hat eine Privatversicherung und eine sehr gut erreichbare Beschwerdestelle.

## Version 0.5.0 für Windows

Zum Weitergeben ist `St-Klemm-0.5.0-Windows-x64.zip` vorgesehen. Die ZIP enthält das Spiel, die x64-Laufzeitdatei, eine [Kurzanleitung](Spiel/Spielanleitung.txt) und Lizenzhinweise. Die mitgelieferten Spieldaten sind vom persönlichen Speicherstand getrennt. Zur Installation die ZIP vollständig entpacken.

## Start

Unter Windows `Spiel\St-Klemm.exe` doppelklicken. Alle Grafiken, Buchstaben und Töne entstehen im Programm. Die EXE und `vcruntime140.dll` im selben beschreibbaren Ordner lassen.

**Direkt ausprobieren** – Drücke im Titelmenü **5** für die Spritze. Im OP zeigt **H** eine animierte Anleitung zum aktuellen Werkzeug. Die Behandlung pausiert dabei. **F2** öffnet die Einstellungen für Lautstärke, Fenster oder Vollbild, den gepunkteten Zielpfad und die Vergrößerung. Die Werte werden separat in `st-klemm.cfg` gespeichert.

Für den ersten Dienst mit **F1** die Einarbeitung öffnen. Die geführte Schicht umfasst zwei Fälle mit je einem Dienst, eine Investition und die Nachtbilanz. Sie startet mit 300 $ Übungsgeld. Einzelübungen beginnen direkt am jeweiligen Werkzeug. Die echte Schicht bleibt während der Übung stehen. Mit F1 lässt sich die Einarbeitung jederzeit verlassen und erneut öffnen. Aus einer Realismus-Schicht übernimmt die Übung die präzisere Steuerung. Fehler in der Übung kosten weder Geld noch Stabilität.

Wer direkt einsteigen möchte, wählt Arcade und Pflege. Der Dienst beginnt im **Arztbüro**. Ein Klick auf die Akte bringt den nächsten Fall in den OP. Bei einem Behandlungsauftrag das markierte Gerät anklicken oder auf das markierte Kreuz ziehen. Bei offenen Diagnosen helfen Sonde oder Röntgen. Wer die Untersuchung auslässt, wählt am EKG die Diagnose anhand der Aussage des Patienten. Jede Akte hat ein freiwilliges Zusatzziel mit 12 $ Prämie bei sauberer Behandlung.

| Eingabe | Aktion |
| --- | --- |
| Kurzer Linksklick | Objekt benutzen oder Option wählen |
| 1 bis 4 | Angezeigte Aktion wählen, in der Einarbeitung 1 bis 7 |
| Tab | Zwischen OP und Nahansicht wechseln |
| Im Schwung loslassen | Gegriffenen Gegenstand werfen |
| Linke Maustaste halten | Werkzeug an der angeklickten Stelle greifen und ziehen |
| Q / E oder Mausrad beim Greifen | Raumgegenstand, Pinzette oder Schiene drehen |
| Rechte Maustaste oder Leertaste halten | Pinzette oder Stationsgreifer schließen, Spritze bedienen |
| H | Animierte Anleitung zum aktuellen Werkzeug oder Greifer zeigen |
| F2 | Einstellungen öffnen oder schließen |
| F1 | Tutorial starten oder verlassen |
| R | Raum aufräumen, Werkzeug ersetzen oder Stationsauftrag zurücksetzen |
| Esc | Pausieren, Fall abgeben oder zum Titel zurückkehren |
| M | Ton an oder aus |

## Räume und Gegenstände

Im Büro führt das Handy zu einem Anruf vom Schwarzmarkt, der Koffer zur Kalibrierung und der Ausweis zur Personalentscheidung. Rechner und Tastatur öffnen die Verwaltung. Über die dritte Taste am Schreibtisch geht es in die Lobby. Die aufgerufene Person oder die Akte führt dort in den OP.

Im Büro stehen 13 lose Gegenstände, in der Lobby zehn und im OP zwölf. Das Radio spielt einen kurzen Jingle. Die Fachbücher öffnen das Tutorial. Der Ball prallt besonders stark ab. Zum Ablegen kurz über einer Fläche stillhalten und links loslassen. Ein schneller Wurf kann beim Aufprall ein Objekt zerbrechen. Jeder Bruch kostet 3 $, im Tutorial ist der Ersatz kostenlos. Gegenstände und Beschädigungen bleiben während der Schicht beim Raumwechsel erhalten. Mit R oder beim Wechsel zur nächsten Nacht werden die Räume wieder aufgeräumt. Fest montierte Geräte, Möbel und Figuren lassen sich nicht werfen.

## Fälle und Zufall

Die vier Fallarten sind Fremdkörper, Fraktur, Leuchtfieber und heiße Flecken. In jeder Nacht gibt es drei verschiedene Fälle, darunter mindestens eine Untersuchung. Die erste Nacht einer neuen Karriere enthält immer einen Spritzentermin. Ein gespeicherter Zufallswert bestimmt die Reihenfolge, die Person pro Fall, die Geräteplätze und Zusatzziele. Arm und Bein wechseln innerhalb der Schicht. Die Zielpositionen variieren in begrenzten Bereichen. Goldene Splitter sind schwerer und lassen sich mit gleichmäßigem Zug transportieren. Die Übungen bleiben reproduzierbar.

Spielstände aus 0.4 werden übernommen. Ältere Ausgaben werden zusammengefasst, da ihre Einzelbeträge fehlen. Spielstände aus Version 0.3 behalten bis zum nächsten Schichtwechsel die bisherige Reihenfolge. Das ältere Programm kann das neue Speicherformat nicht lesen. Für einen späteren Wechsel zurück zuerst die alte `st-klemm.sav` kopieren.

## Am Tisch

- **Spritze** – Den Spritzenkörper links halten und die Spitze zum goldenen Serumring führen. Mit Leertaste oder rechter Maustaste füllen, dann diese Taste lösen. Die Spitze auf das markierte Kreuz ziehen. Dieselbe Taste erneut halten, bis der Kolben leer ist.
- **Kühlpack** – Die Flocke auf der ersten glühenden Stelle halten, dann im Eisfach oben rechts aufladen. Danach die zweite Stelle kühlen.
- **Röntgen** – Den Schlitten am gelben Griff bis zum rechten Anschlag ziehen. Das Röntgenbild erscheint hinter dem Licht. Diese Untersuchung kostet 6 $ mehr als die Sonde.

- **Sonde** – Mitte der Sonde über der Nummer ruhig halten, bis der Balken voll ist. Ein vollständiger Befund mindert den Schaden pro Stoß im Eingriff um vier Punkte.
- **Fremdkörper** – Die Pinzette mit links greifen und den Ring an der Spitze auf einen Splitter setzen. In Arcade kurz stillhalten, bis die Pinzette greift. Links weiter halten, langsam in die Ablage oben rechts ziehen und dort loslassen. Im Realismus-Modus zusätzlich rechts oder die Leertaste halten und diese Taste erst in der Ablage lösen.
- **Pflaster** – Nach der Splitterentfernung zwei Wunden abdecken. Das weiße Polster auf eine Markierung ziehen und beim grünen Haken links loslassen. Für die zweite Wunde ein neues Pflaster aus dem Spender nehmen.
- **Fraktur** – Die Schiene in der Mitte greifen. Ihre Enden mit Q und E auf die beiden Zielkreise drehen und kurz stillhalten. Danach die runde Presse erst über einen gelben Stift führen und von oben langsam nach unten schieben. Beim zweiten Stift wiederholen.

Die umschaltbare Lupe folgt der Arbeitsstelle. Der Zeitzähler läuft für jedes neue Werkzeug erst ab dem ersten Griff an. An den roten Stoppern können harte Stöße Stabilität kosten. Bei null übernimmt der Oberarzt. Wer zu lange braucht, verliert einen Teil des Honorars, kann den Eingriff aber beenden. Im Realismus-Modus sind die Toleranzen kleiner, die Zeit knapper und Fehler teurer.

## Nach der Behandlung

Der Dienst bestimmt deine Stationsaufgabe. In der **Pflege** bringst du die Wünsche auf den Nachttisch. In der **Verwaltung** kombinierst du Material zum verlangten Gewicht. Links halten, über dem Objekt zusätzlich rechts oder die Leertaste halten, anheben, nach rechts führen und die Zusatztaste lösen. Nach dem Absetzen kurz warten. **1** öffnet die Rechnung mit Bonus, **2** überspringt die Aufgabe im normalen Spiel. Die Zeit am Tresen zählt nicht zur Behandlung.

**4** im Büro öffnet die Kasse mit Schichtprognose. Der Ruheraum erhöht die Zufriedenheit dauerhaft um 8, das Depot spart 6 $ pro Untersuchung. Unter 70 Zufriedenheit oder bei einem Schein-Scan geht eine Beschwerde ein. Eine Erstattung kostet 18 $, gibt 3 Ruf zurück und senkt den Verdacht um 12. Ab zwei offenen Beschwerden fallen bei Schichtende je 25 $ an. Bei Überschreiten oder Erreichen der Verdachtsgrenze gilt stattdessen die höhere Prüfstrafe. Gab es in dieser Nacht einen Markenverkauf, sperrt die Polizei in diesem Fall den Handel für die nächste Nacht.

In der Pflege zählen korrekt behandelte Fälle mit mindestens 70 Prozent Stabilität. In der Verwaltung zählt die reguläre Abrechnung abgeschlossener Eingriffe. Beide Laufbahnen haben Aufstiege nach zwei und sechs Punkten. Die Laufbahn lässt sich jede Nacht wechseln. Nach dem ersten Aufstieg kann die Klinik Mia beschäftigen. Mias Lohn bleibt nach einem behandelten Fall auch dann fällig, wenn sie noch in derselben Schicht entlassen wird. Die Werkbank lässt sich einmalig kalibrieren.

Der gedruckte Beleg zeigt beim Darüberfahren, wie sich die Rechnung auf Kasse, Ruf und Verdacht auswirkt. Reguläre Rechnungen senken den Verdacht. Reha-Provisionen, Schein-Scans und der Verkauf gefälschter Wartemarken am Telefon bringen zusätzliches Geld. Ab der angezeigten Verdachtsgrenze folgt beim Abschluss eine Prüfung mit Strafe und Rufverlust. Am Schichtende werden Gehälter und Fixkosten fällig. Ohne Ruf oder bei negativem Endsaldo schließt die Klinik.

**Speicherstand** – `st-klemm.sav` liegt neben der gestarteten EXE. Das Spiel speichert die Dienstwahl, Büroentscheidungen, abgerechnete Fälle und den Schichtabschluss. Beim Laden beginnt ein unterbrochener Eingriff wieder im Büro. Bruchkosten bleiben erhalten. Die Positionen der Gegenstände werden beim Laden zurückgesetzt. „Weiter“ lädt den letzten Stand. Ein neues Spiel fragt vor dem Ersetzen nach.

## Entwicklung

```powershell
cargo run --offline --locked
cargo test --offline --locked
cargo run --offline --locked -- --smoke-test
```

Der lokale Build verwendet den vorhandenen Cargo-Cache. Ohne Cache beim ersten Start `--offline` weglassen. Windows nutzt standardmäßig DirectX 12. Ein gesetztes `WGPU_BACKEND` hat Vorrang. Die Entwicklungsversion unter `target\debug` hat einen eigenen Spielstand.

- `src/room.rs` simuliert Schwerkraft, Kollisionen, Bruch und Trümmer in den Räumen. `src/rooms.rs` und `src/props.rs` zeichnen die Einrichtung und bewegliche Gegenstände.
- `src/station.rs` verwendet die Raumphysik für Nachttisch und Paketwaage. Die Simulation läuft ausschließlich während der Aufgabe.
- `src/table.rs` betreibt die 3D-Simulation über die Rapier-Schnittstelle von bevy_rapier3d. In der Draufsicht gleiten Körper auf festen Höhen. Federn, Drehmomente, Kollisionsimpulse und der Widerstand der Splitter und Stifte werden in Schritten von 1/120 Sekunde berechnet.
- `src/game.rs` und `src/career.rs` regeln Schicht, Entscheidungen, Folgen und Speicherung.
- `src/shift.rs` bestimmt die Fälle und die Zufallsvarianten. `src/instruments.rs` zeichnet Spritze, Röntgenschlitten und Kühlpack, `src/options.rs` die Einstellungen und animierten Anleitungen.
- `src/coach.rs` wählt den nächsten Hinweis anhand der aktuellen Werkzeugposition und derselben Toleranzen wie die Physik. `src/sound.rs` erzeugt die kurzen Klangsignale.
- `src/pixel.rs`, `src/ward.rs`, `src/theatre.rs` und `src/view.rs` zeichnen die Klinik auf ein Raster mit 640 × 360 Pixeln. Bevy skaliert das Bild und die Mauskoordinaten gemeinsam.
- `src/tests.rs` führt unter anderem ganze Schichten mit simulierten Zeigerbewegungen aus und legt Ansichten in `target/screens` ab. Der Fenstertest öffnet kurz die Anwendung, die Einstellungen, das Spritzentraining und die Hilfe, wechselt dann zur Sonde und schreibt die an Bevy übergebene Bildtextur nach `target/window.png`. Er verändert den Spielstand nicht.

Der Prototyp konzentriert sich auf drei Räume, zehn Patienten, vier Fallarten, zwei Laufbahnen und eine Mitarbeiterin. Alle medizinischen Abläufe sind fiktive Spielregeln.

## Nächster Spieltest

- Mit einer neuen Person die geführte Schicht durchspielen. Beobachten, ob Anheben, Ablegen und der Wechsel von Pflege zu Verwaltung ohne zusätzliche Erklärung gelingen.
- Auf der UHD 620 die Bildzeiten beim Stapeln und schnellen Loslassen prüfen. Die automatisierten Tests prüfen Bewegungen und Kollisionen, die Bildrate ist offen.
- Über mehrere Nächte die Einnahmen beider Dienste und die Amortisation von Depot und Ruheraum vergleichen. Bisher sind Buchungen und Folgen automatisiert geprüft.
