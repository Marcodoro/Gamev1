# Complications – Nachtdienst in St. Klemm

Ein spielbarer Krankenhaus-Prototyp mit Bevy 0.20.1 und bevy_rapier3d 0.37. Drei Behandlungsplätze, bis zu sechs Akten, eine Klinik mit Schulden. Die Krankenkasse arbeitet auch nachts. Leider.

## Windows-Build

Zum Weitergeben ist `St-Klemm-Complications-KlinikPC-Windows-x64.zip` vorgesehen. Die ZIP enthält das Spiel, die x64-Laufzeitdatei, eine [Kurzanleitung](Spiel/Spielanleitung.txt) und Lizenzhinweise. Die mitgelieferten Spieldaten sind vom persönlichen Speicherstand getrennt. Zur Installation die ZIP vollständig entpacken.

## Start

Unter Windows `Spiel\St-Klemm.exe` doppelklicken. Alle Grafiken, Buchstaben und Töne entstehen im Programm. Die EXE und `vcruntime140.dll` im selben beschreibbaren Ordner lassen.

Alle Menüs lassen sich direkt anklicken. Die bisherigen Zahlentasten funktionieren weiterhin als Tastenkürzel. In den Einstellungen setzt ein Klick auf den Pegel die Lautstärke direkt.

**Direkt ausprobieren** – Wähle **Spielen → Neue Karriere**, bestätige den Brief, wähle **Pflege** und öffne die gelbe Akte im Arztbüro. Im OP zeigt **H** eine animierte Anleitung zum aktuellen Werkzeug. Die Behandlung pausiert dabei. **F2** öffnet die Einstellungen für Lautstärke, Fenster oder Vollbild, den gepunkteten Zielpfad und die Vergrößerung. Die Werte werden separat in `st-klemm.cfg` gespeichert.

Für den ersten Dienst mit **F1** die Einarbeitung öffnen. Die geführte Schicht umfasst zwei Fälle mit je einem Dienst, eine Investition und die Nachtbilanz. Sie startet mit 300 $ Übungsgeld. Einzelübungen beginnen direkt am jeweiligen Werkzeug. Die echte Schicht bleibt während der Übung stehen. Mit F1 lässt sich die Einarbeitung jederzeit verlassen und erneut öffnen. Aus einer Realismus-Schicht übernimmt die Übung die präzisere Steuerung. Fehler in der Übung kosten weder Geld noch Stabilität.

## Karriere

Nach **Spielen** öffnet **6** die neue Karriere. Bei einem vorhandenen Spielstand erscheint vorher eine Rückfrage. Erst die Bestätigung des Briefs startet den ersten Dienst. Die Karriere rechnet in Euro, Arcade, Realismus und Training bleiben bei Dollar.

- Jede Nacht behandelst du drei Patienten. Nach Miete, Gehalt und Strafen werden 100 € von der Kasse und den anfänglichen 10.000 € Schulden abgezogen. Nach der letzten Rate ist die Karriere gewonnen.
- Im Büro mit **5** oder am Rechner den Klinik-PC öffnen. Unter **Kontakte** die Aufträge prüfen. Die Aufträge zeigen Foto, Name, Fallnummer, Bezahlung und Verdacht. Kassenauftrag bei der Rechnung mit **4** erledigen. Den Mafia-Auftrag vor der Untersuchung im OP mit **5** aufrufen und gesondert bestätigen. Das violette Nulllicht ist ein erfundener Spielgegenstand. Dieser Weg ersetzt Behandlung, Stationsdienst und Beleg.
- Die beiden Auftraggeber starten mit je 50 Ruf. Ein erfüllter Auftrag bringt sofort 15 Punkte bis zum Maximum von 100. Nur angenommene und unerledigte Aufträge kosten am Morgen je 5 Punkte. Du kannst die Klinik ohne Nebenaufträge führen. Bei weniger als 20 Ruf, 100 Verdacht, verlorenem Klinikruf oder unbezahlter Rate endet die Karriere. Der Polizeiruf entspricht dem Gegenwert zum Verdacht und startet bei 100. Neue Spielstände beginnen bei 0 Verdacht.
- Sekretariat I schaltet am PC die Revision für 35 € frei. Sie senkt den Verdacht einmal pro Nacht um bis zu 15. Unter **4** im Büro zeigt die Kasse die fällige Rate und die Restschuld.

## Klinik-PC und Lager

- **Rechner im Büro → Bestellungen**. Die fiktiven Artikel zeigen Preis, Haltbarkeit, Kasse nach Kauf und einen passenden Patienten. Ein Klick auf **Bestellen** liefert die Packung sofort ins Lager. Die Untersuchung selbst wird weiterhin berechnet.
- Klicke auf die linke Lagertür oder den Koffer. Wähle eine Packung und ziehe sie auf das grüne **OP-Tablett**. Alternativ anklicken und auf dem Lieferschein vorbereiten. Eine Packung ist für den nächsten passenden Fall reserviert. Unpassende Fälle lassen sie liegen.
- Eine Probe **Echo-Film** liegt bereits im Regal. Bei einem Sondenfall die Sonde links greifen und an der 1 ruhig halten. Der Film misst die 2 mit. **Frostkern** erspart beim Kühlen den Zwischenstopp im Eisfach. Bei einem Doppelpack durch Mia oder Vollbefund bleibt er erhalten.
- Rote Kreuze markieren abgelaufene Ware. Anklicken und auf dem Lieferschein entsorgen. **Klinikbau → Kühlregal** verdoppelt die Kapazität und hält neue Klinikware eine Nacht länger frisch.
- **Schwarzmarkt** liefert dieselben Artikel für 5 oder 3 statt 14 oder 10. Die Ware hält nur diese Nacht. Beim Kauf steigt der Verdacht sofort. Den genauen Wert und die Auswirkung auf die nächste Prüfung siehst du vor dem Kauf.
- **Kontakte** öffnet Mias Dienst, den Lieferanten und Nachtfalter. In der Karriere kommen Krankenkasse und Revision hinzu. **E-Mail** zeigt den aktuellen Stand von Aufnahme, Lager und Buchhaltung mit direkten Verweisen.
- **Esc** schließt erst das aktive Fenster, dann den Rechner. Ein minimiertes Fenster öffnet sich wieder per Klick auf die Taskleiste.

## Fallwahl und Nachsorge

- Im Büro mit der Akte oder **3** in die Aufnahme gehen. Mit der Maus die Karten vergleichen. Die Zahlen zeigen den Grundbetrag inklusive möglicher VIP-Zulage und die Untersuchungskosten. Ein Klick nimmt den Fall auf. **1** bleibt der kurze Weg zum nächsten OP.
- **Depot I** für 90 öffnet die Echoambulanz. Das zweite Signal wandert. Beide Stellen messen, dann an genau diesen Stellen direkt kühlen. **Werkstatt I** für 125 öffnet den Splitter-OP. Die grüne Sogablage zieht losgelassenes Glas in die Schale. Vergütet wird der erfolgreiche Eingriff.
- Die erste korrekte Behandlung mit mindestens 70 Stabilität, mindestens 70 Zufriedenheit, selbst erledigter Station und regulärer Rechnung bringt eine Nachsorgeakte für die nächste Nacht. Die Person erinnert sich an die Behandlung. Die Nachsorge hat 132 Grundhonorar und belegt einen der drei Plätze. Sie löst keine weitere Nachsorge aus.
- Mia hält das zweite Kühlpack bereit und verhindert die zusätzliche Naht beim ersten Glasverlust eines Falls. Ihr Gehalt wird am Morgen fällig.

## Nachtziele und Projekte

Der obere Schalter im Büro zeigt das aktuelle Nachtziel. Er öffnet wie der Globus das Projektbuch. Zwei passende Fälle bringen einmal pro Nacht 80 und einen Stern. Der Beleg zeigt vor der Entscheidung, ob ein Fall zählt. Je nach Nacht geht es um Zufriedenheit, selbst erledigte Stationsaufgaben, fehlerfreie Arbeit, reguläre Rechnungen oder Fallprämien.

| Projekt | Freigabe und Preis | Entscheidung |
| --- | --- | --- |
| Eillabor | 1 Stern, 150 | Sofortbefund statt Messaufgabe für 24 Aufpreis |
| Botendienst | 2 Sterne, 240 | Für 18 die Station abgeben und ihren Vorteil behalten. Die Prämie entfällt. |
| Meisterprüfung | 4 Sterne, 380 | Vor der Untersuchung zuschalten. Engere Ziele bringen 65 zusätzlich bei korrekter Zuordnung, mindestens 90 % Stabilität und höchstens 45 Sekunden. |

Sterne bleiben erhalten. Im Projektbuch zeigen die Balken die letzten sechs abgeschlossenen Nachtsalden nach allen Abzügen. Die letzte Schicht geht beim Tageswechsel in den Verlauf ein. Bei gebuchter Nachsorge öffnet **Fallwahl** im Nachtbericht die neue Liste, sonst führt **Nächster Fall** direkt in den OP. Über **Ins Büro** bleibt Zeit für Aufträge und Käufe, über **Dienstwahl** lässt sich die Rolle wechseln. In der Karriere sind Sondertilgungen in vollen Hundertern bis 500 € pro Klick möglich. Der angezeigte Betrag wird sofort bezahlt.

## Freies Spiel und Steuerung

Wer direkt einsteigen möchte, wählt Arcade und Pflege. Der Dienst beginnt im **Arztbüro**. Ein Klick auf die Akte öffnet die Fallwahl. Nach einer ausgezahlten Prämie bleibt der Fall beim Laden fest zugeordnet. Bei einem Behandlungsauftrag das markierte Gerät anklicken oder auf das markierte Kreuz ziehen. Das goldene Schild markiert das passende Gerät. Nur bei Fällen mit „Ohne Befund“ lässt sich die Untersuchung überspringen. Das freiwillige Zusatzziel bringt direkt 12 $ und bleibt nach dem Laden bezahlt.

| Eingabe | Aktion |
| --- | --- |
| Kurzer Linksklick | Objekt benutzen oder Option wählen |
| 1 bis 7 | Optionale Tastenkürzel je nach Ansicht |
| Tab | Zwischen OP und Nahansicht wechseln |
| Im Schwung loslassen | Gegriffenen Gegenstand werfen |
| Linke Maustaste halten | Werkzeug an der angeklickten Stelle greifen und ziehen |
| Q / E oder Mausrad beim Greifen | Raumgegenstand, Pinzette oder Schiene drehen |
| Rechte Maustaste oder Leertaste halten | Pinzette oder Stationsgreifer schließen, Spritze bedienen |
| H | Animierte Anleitung zum aktuellen Werkzeug oder Greifer zeigen |
| F2 | Einstellungen öffnen oder schließen |
| F1 | Tutorial starten oder verlassen |
| R | Raum aufräumen, Werkzeug ersetzen oder Stationsauftrag zurücksetzen |
| Esc | Eine Ebene zurück, laufenden Fall im Büro parken oder dort pausieren |
| M | Ton an oder aus |

## Räume und Gegenstände

Ein Klick auf die Uhr öffnet die Schichtkasse, der Stiftebecher führt zu Personal und Geräten. Das Handy führt zu einem Anruf vom Schwarzmarkt, der Koffer ins Lager und der Ausweis zur Personalentscheidung. Rechner und Tastatur öffnen den Klinik-PC. Der Schalter **Fallwahl** führt zur Aufnahme. Freie Akten und Personen anklicken oder die Akte auf dem Tresen für den nächsten Fall öffnen.

Im Büro stehen 13 lose Gegenstände, in der Lobby zehn und im OP zwölf. Das Radio spielt einen kurzen Jingle. Die Fachbücher öffnen das Tutorial. Der Ball prallt besonders stark ab. Zum Ablegen kurz über einer Fläche stillhalten und links loslassen. Ein schneller Wurf kann beim Aufprall ein Objekt zerbrechen. Jeder Bruch kostet 3 $, im Tutorial ist der Ersatz kostenlos. Im OP kehren die Geräte nach Untersuchung und Behandlung automatisch an ihre Startplätze zurück. In Büro und Lobby bleiben Gegenstände und Beschädigungen beim Raumwechsel erhalten. Mit R oder beim Wechsel zur nächsten Nacht werden die Räume wieder aufgeräumt. Fest montierte Geräte, Möbel und Figuren lassen sich nicht werfen.

## Fälle und Zufall

Zur Auswahl stehen 14 Fallprofile für Fremdkörper, Fraktur, Leuchtfieber, heiße Flecken und offene Nähte. Manche Aufträge beginnen mit einer Farbmessung. Beschwerden, Scanvarianten und Reha-Angebote folgen gewichteten Zufallswerten. Der erste Karriereplan bietet Naht, Röntgen, Spritze und einen Routinefall an. Freigeschaltete Fachbereiche ergänzen die Auswahl. Ein gespeicherter Zufallswert bestimmt die Reihenfolge, die Person pro Fall, die Geräteplätze und Zusatzziele. Arm und Bein wechseln innerhalb der Schicht. Die Zielpositionen variieren in begrenzten Bereichen. Goldene Splitter sind schwerer und lassen sich mit gleichmäßigem Zug transportieren. Die Übungen bleiben reproduzierbar.

Spielstände aus 0.4 bis 0.7 werden übernommen. Neue Spielstände verwenden KLEMM-8. Wer zuvor die Werkzeugverbesserung gekauft hatte, erhält das Kühlregal. Bereits gespeicherter Verdacht bleibt erhalten. Ältere Ausgaben werden zusammengefasst, da ihre Einzelbeträge fehlen. Spielstände aus Version 0.3 behalten bis zum nächsten Schichtwechsel die bisherige Reihenfolge. Das ältere Programm kann das neue Speicherformat nicht lesen. Für einen späteren Wechsel zurück zuerst die alte `st-klemm.sav` kopieren.

## Am Tisch

- **Spritze** – Den Spritzenkörper links halten und die Spitze zum goldenen Serumring führen. Mit Leertaste oder rechter Maustaste füllen, dann diese Taste lösen. Die Spitze auf das markierte Kreuz ziehen. Dieselbe Taste erneut halten, bis der Kolben leer ist.
- **Kühlpack** – Die Flocke auf der ersten glühenden Stelle halten, dann bei Bedarf im Eisfach oben rechts aufladen. Danach die zweite Stelle kühlen.
- **Offene Naht** – Zwei schnelle Wundstreifen oder drei Klammern für 24 extra wählen. Die Klammer mit links greifen, am oberen Ring zusätzlich rechts halten und den Riegel zum grünen Schloss ziehen. Rechts lösen und für die anderen zwei Riegel wiederholen.
- **Röntgen** – Nur bei ausgewählten Fällen. Den Schlitten am gelben Griff in Pfeilrichtung bis zum Anschlag ziehen. Das Röntgenbild erscheint hinter dem Licht. Bis Depot II kostet sie 6 $ mehr als die Sonde.

- **Sonde** – Mitte der Sonde über der Nummer ruhig halten, bis der Balken voll ist. Für einen Kurzbefund an Punkt 1 zusätzlich rechts oder die Leertaste halten. Ein Vollbefund fängt einen Stoß ab. Bei der Echoambulanz sparst du damit den Weg zum Eisfach.
- **Fremdkörper** – Die Pinzette mit links greifen und den Ring an der Spitze auf einen Splitter setzen. In Arcade kurz stillhalten, bis die Pinzette greift. Links weiter halten, langsam in die Ablage oben rechts ziehen und dort loslassen. Im Realismus-Modus zusätzlich rechts oder die Leertaste halten und diese Taste erst in der Ablage lösen.
- **Pflaster** – Nach sicherer Splitterentfernung zwei Wunden abdecken. Verlorenes Glas kann eine Klammernaht erfordern. Das weiße Polster auf eine Markierung ziehen und beim grünen Haken links loslassen. Für die zweite Wunde ein neues Pflaster aus dem Spender nehmen.
- **Fraktur** – Die Schiene in der Mitte greifen. Ihre Enden mit Q und E auf die beiden Zielkreise drehen und kurz stillhalten. Danach die runde Presse erst über einen gelben Stift führen und von oben langsam nach unten schieben. Beim zweiten Stift wiederholen.

Die umschaltbare Lupe folgt der Arbeitsstelle außer beim Röntgen. Der Zeitzähler läuft für jedes neue Werkzeug erst ab dem ersten Griff an. An den roten Stoppern können harte Stöße Stabilität kosten. Bei null übernimmt der Oberarzt. Wer zu lange braucht, verliert einen Teil des Honorars, kann den Eingriff aber beenden. Im Realismus-Modus sind die Toleranzen kleiner, die Zeit knapper und Fehler teurer.

## Nach der Behandlung

Der Dienst bestimmt deine Stationsaufgabe. In der **Pflege** bringst du die Wünsche auf den Nachttisch. In der **Verwaltung** kombinierst du Material zum verlangten Gewicht. Links halten, über dem Objekt zusätzlich rechts oder die Leertaste halten, anheben, nach rechts führen und die Zusatztaste lösen. Die Stationsprämie wird direkt beim passenden Ablegen gutgeschrieben. **1** öffnet die Rechnung mit Bonus, **2** überspringt die Aufgabe im normalen Spiel. Die Zeit am Tresen zählt nicht zur Behandlung.

**4** im Büro öffnet die Kasse mit Schichtprognose. **5** zeigt 15 Stufen für Ruheraum, Depot, Werkstatt, Station und Sekretariat samt Preis und Wirkung. Die Zufriedenheit beginnt bei 74 und hängt von Stabilität, Diagnose, Zeit, Zusatzziel, Stationsdienst und Ruheraum ab. Unter 70 Zufriedenheit oder bei einem Schein-Scan geht eine Beschwerde ein. Eine Erstattung kostet ohne Ausbau 18 $, gibt 3 Ruf zurück und senkt den Verdacht um 12. Ab zwei offenen Beschwerden fallen bei Schichtende je 25 $ an. Im freien Spiel gilt ab der Verdachtsgrenze stattdessen die höhere Prüfstrafe. Gab es in dieser Nacht einen Markenverkauf, sperrt die Polizei in diesem Fall den Handel für die nächste Nacht.

In der Pflege zählen korrekt behandelte Fälle mit mindestens 70 Prozent Stabilität. In der Verwaltung zählt die reguläre Abrechnung abgeschlossener Eingriffe. Beide Laufbahnen haben Aufstiege bei 2, 6, 12 und 24 Punkten. Die Zulage pro Fall steigt auf 4, 10, 18 und 28. Die Laufbahn lässt sich jede Nacht wechseln. Nach dem ersten Aufstieg kann die Klinik Mia beschäftigen. Mias Lohn bleibt nach einem behandelten Fall auch dann fällig, wenn sie noch in derselben Schicht entlassen wird. Im Bauprogramm gibt es ein Kühlregal für 72.

Der gedruckte Beleg zeigt beim Darüberfahren, wie sich die Rechnung auf Kasse, Ruf und Verdacht auswirkt. Reguläre Rechnungen senken den Verdacht. Reha-Provisionen, Schein-Scans und der Verkauf gefälschter Wartemarken am Telefon bringen zusätzliches Geld. Im freien Spiel folgt ab der angezeigten Verdachtsgrenze beim Abschluss eine Prüfung mit Strafe und Rufverlust. Am Schichtende werden Gehälter und Fixkosten fällig. Ohne Ruf oder bei negativem Endsaldo schließt die Klinik.

**Speicherstand** – `st-klemm.sav` liegt neben der gestarteten EXE. Das Spiel speichert die Dienstwahl, Büroentscheidungen, abgerechnete Fälle und den Schichtabschluss. Beim Laden beginnt ein unterbrochener Eingriff wieder im Büro. Bruchkosten bleiben erhalten. Die Positionen der Gegenstände werden beim Laden zurückgesetzt. „Weiter“ lädt den letzten Stand. Ein neues Spiel fragt vor dem Ersetzen nach.

## Entwicklung

```powershell
cargo build --release --locked
cargo run --offline --locked
cargo test --offline --locked
cargo run --offline --locked -- --smoke-test
```

Der lokale Build verwendet den vorhandenen Cargo-Cache. Ohne Cache beim ersten Start `--offline` weglassen. Windows nutzt standardmäßig DirectX 12. Ein gesetztes `WGPU_BACKEND` hat Vorrang. Die Entwicklungsversion unter `target\debug` hat einen eigenen Spielstand.

- `src/room.rs` simuliert Schwerkraft, Kollisionen, Bruch und Trümmer in den Räumen. `src/rooms.rs` und `src/props.rs` zeichnen die Einrichtung und bewegliche Gegenstände.
- `src/station.rs` verwendet die Raumphysik für Nachttisch und Paketwaage. Die Simulation läuft ausschließlich während der Aufgabe.
- `src/table.rs` betreibt die 3D-Simulation über die Rapier-Schnittstelle von bevy_rapier3d. In der Draufsicht gleiten Körper auf festen Höhen. Federn, Drehmomente, Kollisionsimpulse und der Widerstand der Splitter und Stifte werden in Schritten von 1/120 Sekunde berechnet.
- `src/game.rs`, `src/story.rs`, `src/progress.rs` und `src/career.rs` regeln Schicht, Entscheidungen, Folgen und Speicherung.
- `src/pc.rs` zeichnet den Klinik-PC. `src/stock.rs` verwaltet die Packungen und `src/storeroom.rs` zeichnet das Lager mit der bestehenden Raumphysik.
- `src/clinic.rs` verknüpft Akten, Preise und Wiederbesuche. `src/shift.rs` bestimmt die Fälle und die Zufallsvarianten. `src/instruments.rs` zeichnet Spritze, Röntgenschlitten und Kühlpack, `src/options.rs` die Einstellungen und animierten Anleitungen.
- `src/coach.rs` wählt den nächsten Hinweis anhand der aktuellen Werkzeugposition und derselben Toleranzen wie die Physik. `src/sound.rs` erzeugt die kurzen Klangsignale.
- `src/pixel.rs`, `src/ward.rs`, `src/theatre.rs` und `src/view.rs` zeichnen die Klinik auf ein Raster mit 640 × 360 Pixeln. Bevy skaliert das Bild und die Mauskoordinaten gemeinsam.
- `src/tests.rs` führt unter anderem ganze Schichten mit simulierten Zeigerbewegungen aus und legt Ansichten in `target/screens` ab. Der Fenstertest öffnet kurz die Anwendung, die Einstellungen, das Spritzentraining und die Hilfe, kauft Echo-Film, öffnet das Lager, bereitet die Packung vor, beginnt die erste Sondenuntersuchung und schreibt die an Bevy übergebene Bildtextur nach `target/window.png`. Er verändert den Spielstand nicht.

Der Prototyp konzentriert sich auf drei Räume, 14 Patientenprofile, fünf Behandlungsarten, zwei Laufbahnen und eine Mitarbeiterin. Alle medizinischen Abläufe sind fiktive Spielregeln.

## Nächster Spieltest

- Mit einer neuen Person die geführte Schicht durchspielen. Beobachten, ob Anheben, Ablegen und der Wechsel von Pflege zu Verwaltung ohne zusätzliche Erklärung gelingen.
- Auf der UHD 620 die Bildzeiten beim Stapeln und schnellen Loslassen prüfen. Die automatisierten Tests prüfen Bewegungen und Kollisionen, die Bildrate ist offen.
- Im Langzeittest die Zeit bis zur Entschuldung mit frühen Sondertilgungen und frühen Projektkäufen vergleichen.
