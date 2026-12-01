// SPDX-License-Identifier: MIT
// Copyright (C) 2026 Patrick Weppelmann

//! Einstellungen des Fensters.
//!
//! Bewusst wenige und nur solche, die das Fenster selbst braucht (Serveradresse,
//! Name, Farbschema, Sprache). Was den Server betrifft, gehört in dessen
//! Konfigurationsdatei — nicht in eine zweite Wahrheit.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Pfad der Einstellungsdatei (vom Fenster verwaltet).
pub struct EinstellungenPfad(pub PathBuf);

/// Ein gemerkter Server in der Favoritenliste.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Favorit {
    /// Anzeigename (frei wählbar), z. B. „Trainingsabend".
    pub name: String,
    /// Adresse, z. B. `sprechwerk.verein.example:7443`.
    pub server: String,
    /// Wann zuletzt verbunden (ms seit der Epoche); 0 = noch nie.
    ///
    /// Steht je Eintrag, nicht nur für den letzten insgesamt: wer drei Server
    /// hat, will bei jedem sehen, wann er dort war.
    pub zuletzt: i64,
}

/// Ein gemerktes **Serverpasswort**: eines je Server, nicht eines für alle.
///
/// Bis 3.1 war das Passwort ein einzelnes Feld für die zuletzt benutzte
/// Adresse. Wer zwei Vereine hat, überschrieb damit beim Verbinden das
/// Passwort des anderen — und wunderte sich beim nächsten Mal über „Passwort
/// falsch". Deshalb steht es hier an der Adresse, wie die angehefteten
/// Fingerabdrücke (`Vertrauen`) und aus demselben Grund: es gehört zu *diesem*
/// Gegenüber, nicht zum Rechner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Serverpasswort {
    /// Adresse, wie sie eingetippt wurde (`sprechwerk.verein.example:7443`).
    pub server: String,
    /// Das Passwort. Leer = keins; solche Einträge werden nicht geschrieben.
    pub passwort: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Einstellungen {
    /// Zuletzt benutzte Serveradresse.
    pub server: String,
    /// Anzeigename.
    pub name: String,
    /// Farbschema: `dark`, `light` oder `mono` (AGENTS.md §2.7).
    pub thema: String,
    /// Sprache der Oberfläche (`de`).
    pub sprache: String,
    /// Serverpasswörter, eines je Adresse (nur wenn der Nutzer sie merken will).
    pub passwoerter: Vec<Serverpasswort>,
    /// **Altes Feld** aus Fassungen bis 3.1: ein Passwort für alle Server.
    ///
    /// Wird beim Laden in `passwoerter` übernommen und nie wieder geschrieben.
    /// Es muss hier stehen, weil `deny_unknown_fields` sonst die **ganze**
    /// Einstellungsdatei verwürfe — samt Favoriten.
    #[serde(rename = "passwort", default, skip_serializing)]
    pub altes_passwort: String,
    /// Aufnahmegerät (Name des Geräts; leer = Vorgabe des Systems).
    pub mikrofon: String,
    /// Wiedergabegerät (leer = Vorgabe des Systems).
    pub lautsprecher: String,
    /// Push-to-Talk statt offenem Mikrofon.
    pub push_to_talk: bool,
    /// Taste für Push-to-Talk (Anzeigename, z. B. „Leertaste").
    pub ptt_taste: String,
    /// Sprechschwelle 0–100 (nur bei offenem Mikrofon).
    pub schwelle: u8,
    /// Vorlauf in Millisekunden: so viel Ton wird vor dem Tastendruck
    /// mitgeschickt, damit das erste Wort nicht abgeschnitten wird.
    pub vorlauf_ms: u16,
    /// Gemerkte Server (Favoriten) — die Startseite, wenn keine Verbindung steht.
    pub favoriten: Vec<Favorit>,
    /// Chat eingeklappt (schmale Schiene rechts). **Kein Schalter in den
    /// Einstellungen** — der Zustand wird nur gemerkt.
    ///
    /// `alias = "kompakt"`: ältere Einstellungsdateien hatten dort ein
    /// Feld für ein dichteres Layout; es bedeutet dasselbe („enger") und wird
    /// übernommen, statt die Datei zu verwerfen.
    #[serde(alias = "kompakt")]
    pub chat_eingeklappt: bool,
    /// Rauschunterdrückung im Aufnahmepfad (Störgeräusche, Lüfter, Tastatur).
    pub rauschunterdrueckung: bool,
    /// Noisegate: unterhalb der Sprechschwelle wird **nichts** gesendet.
    pub noisegate: bool,
    /// Selbsthören: das eigene Mikrofon auf die Wiedergabe legen.
    ///
    /// Für den Sprechtest unverzichtbar („komme ich an?“) und mit Kopfhörern
    /// auch im Gespräch üblich. Über Lautsprecher pfeift es dagegen schnell —
    /// die Echounterdrückung nimmt diesen Weg bewusst **nicht** als Referenz,
    /// sonst würde sie die eigene Stimme aus dem Sendeweg herausrechnen.
    pub selbsthoeren: bool,
    /// Echounterdrückung: die eigene Wiedergabe aus der Aufnahme rechnen.
    /// Nötig, wenn über Lautsprecher gesprochen wird (sonst pfeift es).
    pub echounterdrueckung: bool,
    /// Link-Vorschauen erzeugen (ADR 0012 §2): beim Schreiben eines Links
    /// ruft **dieses** Gerät die Seite ab — die Seite sieht also die eigene
    /// Adresse. Wer das nicht will, schaltet es ab; Links bleiben anklickbar.
    pub link_vorschau: bool,
    /// Spielnetz: Ports im Raum freigeben (ADR 0016 §3).
    ///
    /// **Vorgabe: aus.** Solange der Schalter aus ist, gibt es keine zweite
    /// Verbindung zum Server, keine Angebote zu sehen und keinen offenen
    /// lokalen Port — das Modul läuft dann gar nicht. Wer einschaltet, sagt
    /// damit zu, dass andere im selben Raum Ports auf seinem Rechner erreichen
    /// (und umgekehrt). Nicht zu verwechseln mit dem Schalter des Servers: der
    /// entscheidet, ob das Modul überhaupt angeboten wird.
    pub spielnetz: bool,
    /// Angeheftete Server-Zertifikate (TOFU, ADR 0002 §3).
    ///
    /// **Warum an der Adresse und nicht am Favoriten?** Man kann sich mit einem
    /// Server verbinden, ohne ihn zu merken; das Zertifikat muss trotzdem
    /// geprüft werden. Der Favorit ist eine Bequemlichkeit, die Anheftung eine
    /// Sicherheitszusage.
    pub vertrauen: Vec<Vertrauen>,
}

/// Ein angehefteter Fingerabdruck: „dieser Adresse glaube ich, solange sie
/// dieses Zertifikat zeigt".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub struct Vertrauen {
    /// Adresse, wie sie eingetippt wurde (`sprechwerk.verein.example:7443`).
    pub server: String,
    /// SHA-256 über das Zertifikat, hexadezimal (64 Zeichen).
    pub fingerabdruck: String,
}

impl Einstellungen {
    /// Merkt sich, wann dieser Server zuletzt benutzt wurde.
    ///
    /// Nur bei vorhandenen Einträgen: wer einen Server ohne Favorit verbindet,
    /// soll sich nicht plötzlich einen Eintrag einfangen.
    pub fn merke_verbindung(&mut self, server: &str) {
        let jetzt = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as i64)
            .unwrap_or(0);
        self.server = server.to_string();
        if let Some(f) = self.favoriten.iter_mut().find(|f| f.server == server) {
            f.zuletzt = jetzt;
        }
    }
}

impl Einstellungen {
    /// Der angeheftete Fingerabdruck dieses Servers, falls einer vorliegt.
    ///
    /// `None` heißt: **erster Kontakt**. Der Aufrufer nimmt das Zertifikat an
    /// und heftet es an — mehr sagt „trust on first use" nicht.
    pub fn vertrauen_fuer(&self, server: &str) -> Option<&str> {
        let gesucht = adresse(server);
        self.vertrauen
            .iter()
            .find(|v| adresse(&v.server) == gesucht)
            .map(|v| v.fingerabdruck.as_str())
    }

    /// Heftet einen Fingerabdruck an (ersetzt einen vorhandenen Eintrag).
    ///
    /// Ein leerer Wert wird ignoriert: ein Eintrag ohne Fingerabdruck wäre eine
    /// Zusage ohne Inhalt und würde beim nächsten Kontakt alles durchlassen.
    pub fn merke_vertrauen(&mut self, server: &str, fingerabdruck: &str) {
        let wert = sprechwerk_protocol::normalisiere(fingerabdruck);
        if wert.len() != sprechwerk_protocol::FINGERABDRUCK_LEN {
            return;
        }
        let gesucht = adresse(server);
        match self
            .vertrauen
            .iter_mut()
            .find(|v| adresse(&v.server) == gesucht)
        {
            Some(vorhanden) => vorhanden.fingerabdruck = wert,
            None => self.vertrauen.push(Vertrauen {
                server: server.trim().to_string(),
                fingerabdruck: wert,
            }),
        }
    }

    /// Das gemerkte Passwort dieses Servers, falls eins da ist.
    ///
    /// Leere Einträge zählen nicht: „Passwort" heißt, dass es eines gibt.
    pub fn passwort_fuer(&self, server: &str) -> Option<&str> {
        let gesucht = adresse(server);
        self.passwoerter
            .iter()
            .find(|p| adresse(&p.server) == gesucht)
            .map(|p| p.passwort.as_str())
            .filter(|p| !p.is_empty())
    }

    /// Das Passwort dieses Servers zum Bearbeiten.
    ///
    /// Legt den Eintrag an, wenn es noch keinen gibt — die Oberfläche schreibt
    /// in das Feld, also muss es etwas geben, hineinzuschreiben. Einträge ohne
    /// Passwort fallen beim Speichern wieder weg (`aufraeumen`).
    pub fn passwort_fuer_mut(&mut self, server: &str) -> &mut String {
        let gesucht = adresse(server);
        if let Some(stelle) = self
            .passwoerter
            .iter()
            .position(|p| adresse(&p.server) == gesucht)
        {
            return &mut self.passwoerter[stelle].passwort;
        }
        self.passwoerter.push(Serverpasswort {
            server: server.trim().to_string(),
            passwort: String::new(),
        });
        let letzte = self.passwoerter.len() - 1;
        &mut self.passwoerter[letzte].passwort
    }

    /// Merkt sich das Passwort dieses Servers. Leer heißt: vergessen.
    pub fn merke_passwort(&mut self, server: &str, passwort: &str) {
        if passwort.is_empty() {
            self.vergiss_passwort(server);
            return;
        }
        *self.passwort_fuer_mut(server) = passwort.to_string();
    }

    /// Vergisst das Passwort dieses Servers (die anderen bleiben).
    pub fn vergiss_passwort(&mut self, server: &str) -> bool {
        let gesucht = adresse(server);
        let vorher = self.passwoerter.len();
        self.passwoerter.retain(|p| adresse(&p.server) != gesucht);
        self.passwoerter.len() != vorher
    }

    /// Wirft Einträge ohne Passwort weg. Vor dem Schreiben, damit ein
    /// betretenes und wieder geleertes Feld keine Leiche hinterlässt.
    pub fn aufraeumen(&mut self) {
        self.passwoerter.retain(|p| !p.passwort.is_empty());
    }

    /// Nimmt das alte Einzelfeld (`passwort`) in die Liste auf.
    ///
    /// Nur einmal, beim Laden: danach ist das Feld leer und wird nicht mehr
    /// geschrieben. Ein bereits vorhandener Eintrag für dieselbe Adresse
    /// gewinnt — er ist die neuere Angabe.
    fn uebernehme_altes_passwort(&mut self) {
        let alt = std::mem::take(&mut self.altes_passwort);
        if alt.is_empty() {
            return;
        }
        let server = self.server.trim().to_string();
        if self.passwort_fuer(&server).is_none() {
            self.merke_passwort(&server, &alt);
        }
    }

    /// Vergisst den angehefteten Wert — der nächste Kontakt heftet neu an.
    ///
    /// Der **einzige** Weg, eine Abweichung zu übergehen, und er ist bewusst
    /// eine Handlung: ein Server, der neu aufgesetzt wurde, braucht ihn; ein
    /// Angreifer darf ihn nicht auslösen können.
    pub fn vergiss_vertrauen(&mut self, server: &str) -> bool {
        let gesucht = adresse(server);
        let vorher = self.vertrauen.len();
        self.vertrauen.retain(|v| adresse(&v.server) != gesucht);
        self.vertrauen.len() != vorher
    }
}

/// Adressen vergleichen: Groß-/Kleinschreibung und Leerzeichen am Rand zählen
/// nicht — `Verein.Example:7443` und `verein.example:7443` sind derselbe Server.
fn adresse(server: &str) -> String {
    server.trim().to_ascii_lowercase()
}

impl Default for Einstellungen {
    fn default() -> Self {
        Self {
            server: "127.0.0.1:7443".to_string(),
            name: String::new(),
            thema: "dark".to_string(),
            sprache: "de".to_string(),
            passwoerter: Vec::new(),
            altes_passwort: String::new(),
            mikrofon: String::new(),
            lautsprecher: String::new(),
            push_to_talk: false,
            ptt_taste: "Leertaste".to_string(),
            schwelle: 30,
            vorlauf_ms: 60,
            favoriten: Vec::new(),
            chat_eingeklappt: false,
            rauschunterdrueckung: true,
            noisegate: true,
            selbsthoeren: true,
            echounterdrueckung: true,
            link_vorschau: true,
            spielnetz: false,
            vertrauen: Vec::new(),
        }
    }
}

impl Einstellungen {
    /// Lädt aus der Datei; fehlt sie, gelten die Vorgaben.
    pub fn laden(pfad: &Path) -> Self {
        let mut e: Self = std::fs::read_to_string(pfad)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        e.uebernehme_altes_passwort();
        e
    }

    /// Schreibt die Datei (Verzeichnis wird angelegt).
    ///
    /// Nur für den Eigentümer lesbar: hier steht das gemerkte Serverpasswort.
    /// Mit `std::fs::write` lag es unter Linux für jeden Benutzer des Rechners
    /// lesbar (0644).
    pub fn speichern(&self, pfad: &Path) -> Result<(), String> {
        // Ohne `&mut` ist die Kopie der bequemste Weg, vor dem Schreiben
        // aufzuräumen — und sie hält die Datei frei von leeren Einträgen.
        let mut sauber = self.clone();
        sauber.aufraeumen();
        let text = serde_json::to_string_pretty(&sauber).map_err(|e| format!("JSON: {e}"))?;
        sprechwerk_adapters::geheim_schreiben(pfad, text.as_bytes())
            .map_err(|e| format!("Schreiben: {e}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vorgaben_sind_brauchbar() {
        let e = Einstellungen::default();
        assert_eq!(e.thema, "dark");
        assert_eq!(e.sprache, "de");
        assert_eq!(e.server, "127.0.0.1:7443");
        assert_eq!(
            e.vorlauf_ms, 60,
            "Vorlauf gegen abgeschnittenes erstes Wort"
        );
        assert!(!e.push_to_talk);
        assert!(e.favoriten.is_empty());
        assert!(
            !e.chat_eingeklappt,
            "der Chat ist offen, bis jemand ihn zuklappt"
        );
        assert!(
            !e.spielnetz,
            "Spielnetz ist aus, bis jemand es einschaltet (ADR 0016 §3)"
        );
    }

    #[test]
    fn alte_datei_ohne_spielnetz_schaltet_das_modul_nicht_an() {
        // P4 hat das Feld nachgerüstet; eine Datei von vorher darf weder
        // unlesbar werden noch das Modul einschalten.
        let verzeichnis =
            std::env::temp_dir().join(format!("sprechwerk-spielnetz-alt-{}", std::process::id()));
        let pfad = verzeichnis.join("einstellungen.json");
        std::fs::create_dir_all(&verzeichnis).unwrap();
        std::fs::write(
            &pfad,
            r#"{"server":"192.0.2.10:7443","name":"Ada","thema":"dark","sprache":"de","passwort":"","mikrofon":"","lautsprecher":"","push_to_talk":false,"ptt_taste":"Leertaste","schwelle":30,"vorlauf_ms":60}"#,
        )
        .unwrap();
        let geladen = Einstellungen::laden(&pfad);
        assert_eq!(geladen.name, "Ada");
        assert!(!geladen.spielnetz, "ohne Feld bleibt es aus");
        let _ = std::fs::remove_dir_all(&verzeichnis);
    }

    #[test]
    fn speichern_und_laden_ist_umkehrbar() {
        let verzeichnis =
            std::env::temp_dir().join(format!("sprechwerk-desktop-{}", std::process::id()));
        let pfad = verzeichnis.join("einstellungen.json");
        let e = Einstellungen {
            name: "Ada".into(),
            thema: "light".into(),
            ..Default::default()
        };
        e.speichern(&pfad).unwrap();
        let geladen = Einstellungen::laden(&pfad);
        assert_eq!(geladen, e);
        let _ = std::fs::remove_dir_all(&verzeichnis);
    }

    #[test]
    fn jedes_passwort_gehoert_zu_seinem_server() {
        // Der Grund für diese Liste: wer zwei Vereine hat, überschrieb mit dem
        // einen Feld bisher das Passwort des anderen.
        let mut e = Einstellungen::default();
        e.merke_passwort("verein-a.example:7443", "geheim-a");
        e.merke_passwort("verein-b.example:7443", "geheim-b");
        assert_eq!(e.passwort_fuer("verein-a.example:7443"), Some("geheim-a"));
        assert_eq!(e.passwort_fuer("verein-b.example:7443"), Some("geheim-b"));
        assert_eq!(e.passwort_fuer("verein-c.example:7443"), None);
        // Adressen werden verglichen wie beim Vertrauen: ohne Rand und
        // Groß-/Kleinschreibung.
        assert_eq!(
            e.passwort_fuer("  VEREIN-A.example:7443 "),
            Some("geheim-a")
        );
        // Vergessen trifft nur den einen.
        assert!(e.vergiss_passwort("verein-a.example:7443"));
        assert_eq!(e.passwort_fuer("verein-a.example:7443"), None);
        assert_eq!(e.passwort_fuer("verein-b.example:7443"), Some("geheim-b"));
    }

    #[test]
    fn altes_passwort_wandert_zu_seinem_server() {
        // Datei aus 3.1: ein Feld `passwort` für alle. Es darf nicht verloren
        // gehen — und danach nicht mehr als Einzelfeld auftauchen.
        let verzeichnis =
            std::env::temp_dir().join(format!("sprechwerk-passwort-alt-{}", std::process::id()));
        let pfad = verzeichnis.join("einstellungen.json");
        std::fs::create_dir_all(&verzeichnis).unwrap();
        std::fs::write(
            &pfad,
            r#"{"server":"192.0.2.10:7443","name":"Ada","passwort":"vereinsgeheim"}"#,
        )
        .unwrap();
        let geladen = Einstellungen::laden(&pfad);
        assert_eq!(
            geladen.passwort_fuer("192.0.2.10:7443"),
            Some("vereinsgeheim")
        );
        assert!(
            geladen.altes_passwort.is_empty(),
            "das Altfeld wird beim Laden geleert"
        );
        geladen.speichern(&pfad).unwrap();
        let datei = std::fs::read_to_string(&pfad).unwrap();
        // Das **Einzelfeld** darf nicht mehr auftauchen (die Liste hat ein
        // gleichnamiges Feld in ihrem Eintrag — deshalb wird geparst).
        let roh: serde_json::Value = serde_json::from_str(&datei).unwrap();
        assert!(
            roh.get("passwort").is_none(),
            "kein Einzelfeld mehr in der Datei: {datei}"
        );
        assert_eq!(
            roh["passwoerter"][0]["passwort"], "vereinsgeheim",
            "das Passwort steht in der Liste: {datei}"
        );
        let _ = std::fs::remove_dir_all(&verzeichnis);
    }

    #[test]
    fn leeres_passwort_wird_nicht_geschrieben() {
        let verzeichnis =
            std::env::temp_dir().join(format!("sprechwerk-passwort-leer-{}", std::process::id()));
        let pfad = verzeichnis.join("einstellungen.json");
        let mut e = Einstellungen::default();
        // So schreibt die Oberfläche: erst das Feld anlegen, dann tippen —
        // und hier eben nicht tippen.
        e.passwort_fuer_mut("192.0.2.10:7443");
        assert_eq!(e.passwort_fuer("192.0.2.10:7443"), None);
        e.speichern(&pfad).unwrap();
        let geladen = Einstellungen::laden(&pfad);
        assert!(geladen.passwoerter.is_empty(), "keine Leiche in der Datei");
        let _ = std::fs::remove_dir_all(&verzeichnis);
    }

    #[test]
    fn leeres_passwort_vergisst_den_eintrag() {
        let mut e = Einstellungen::default();
        e.merke_passwort("192.0.2.10:7443", "geheim");
        e.merke_passwort("192.0.2.10:7443", "");
        assert_eq!(e.passwort_fuer("192.0.2.10:7443"), None, "leer vergisst");
        assert!(e.passwoerter.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn einstellungen_mit_passwort_sind_nicht_fuer_alle_lesbar() {
        use std::os::unix::fs::PermissionsExt;
        let verzeichnis =
            std::env::temp_dir().join(format!("sprechwerk-desktop-rechte-{}", std::process::id()));
        let pfad = verzeichnis.join("einstellungen.json");
        let mut e = Einstellungen::default();
        e.merke_passwort("127.0.0.1:7443", "vereinsgeheim");
        e.speichern(&pfad).unwrap();
        let rechte = std::fs::metadata(&pfad).unwrap().permissions().mode() & 0o777;
        assert_eq!(rechte, 0o600, "einstellungen.json hat {rechte:o}");
        let _ = std::fs::remove_dir_all(&verzeichnis);
    }

    #[test]
    fn favoriten_ueberleben_das_speichern() {
        let verzeichnis =
            std::env::temp_dir().join(format!("sprechwerk-desktop3-{}", std::process::id()));
        let pfad = verzeichnis.join("einstellungen.json");
        let e = Einstellungen {
            favoriten: vec![
                Favorit {
                    name: "Trainingsabend".into(),
                    server: "192.0.2.10:7443".into(),
                    zuletzt: 1_700_000_000_000,
                },
                Favorit {
                    name: "Vorstand".into(),
                    server: "192.0.2.11:7443".into(),
                    zuletzt: 0,
                },
            ],
            ..Default::default()
        };
        e.speichern(&pfad).unwrap();
        let geladen = Einstellungen::laden(&pfad);
        assert_eq!(geladen.favoriten.len(), 2);
        assert_eq!(geladen.favoriten[0].name, "Trainingsabend");
        let _ = std::fs::remove_dir_all(&verzeichnis);
    }

    #[test]
    fn alte_datei_ohne_favoriten_bleibt_lesbar() {
        // Nachrüsten darf bestehende Einstellungen nicht unlesbar machen.
        let verzeichnis =
            std::env::temp_dir().join(format!("sprechwerk-desktop4-{}", std::process::id()));
        let pfad = verzeichnis.join("einstellungen.json");
        std::fs::create_dir_all(&verzeichnis).unwrap();
        std::fs::write(&pfad, r#"{"server":"127.0.0.1:7443","name":"Ada","thema":"dark","sprache":"de","passwort":"","mikrofon":"","lautsprecher":"","push_to_talk":false,"ptt_taste":"Leertaste","schwelle":30,"vorlauf_ms":60}"#).unwrap();
        let geladen = Einstellungen::laden(&pfad);
        assert_eq!(geladen.name, "Ada");
        assert!(geladen.favoriten.is_empty());
        let _ = std::fs::remove_dir_all(&verzeichnis);
    }

    #[test]
    fn kaputte_datei_faellt_auf_vorgaben_zurueck() {
        let verzeichnis =
            std::env::temp_dir().join(format!("sprechwerk-desktop2-{}", std::process::id()));
        let pfad = verzeichnis.join("einstellungen.json");
        std::fs::create_dir_all(&verzeichnis).unwrap();
        std::fs::write(&pfad, "{ kaputt").unwrap();
        assert_eq!(Einstellungen::laden(&pfad), Einstellungen::default());
        let _ = std::fs::remove_dir_all(&verzeichnis);
    }
    /// „Zuletzt verbunden" gilt je Eintrag — und nur für vorhandene Einträge.
    #[test]
    fn zuletzt_verbunden_je_eintrag() {
        let mut e = Einstellungen {
            favoriten: vec![
                Favorit {
                    name: "Zuhause".into(),
                    server: "192.0.2.10:7443".into(),
                    zuletzt: 0,
                },
                Favorit {
                    name: "Verein".into(),
                    server: "192.0.2.11:7443".into(),
                    zuletzt: 5_000,
                },
            ],
            ..Default::default()
        };
        e.merke_verbindung("192.0.2.10:7443");
        assert!(
            e.favoriten[0].zuletzt > 0,
            "der benutzte Server bekommt eine Zeit"
        );
        assert_eq!(e.favoriten[1].zuletzt, 5_000, "der andere bleibt unberührt");
        assert_eq!(e.server, "192.0.2.10:7443");

        // Ein Server ohne Eintrag legt keinen an.
        let vorher = e.favoriten.len();
        e.merke_verbindung("198.51.100.99:7443");
        assert_eq!(e.favoriten.len(), vorher, "kein Eintrag ohne Favorit");
        assert_eq!(e.server, "198.51.100.99:7443", "aber gemerkt wird er");
    }

    #[test]
    fn zertifikat_wird_angeheftet_und_wieder_gefunden() {
        let mut e = Einstellungen::default();
        let fp = sprechwerk_protocol::zertifikat_fingerabdruck(b"verein");
        assert!(
            e.vertrauen_fuer("Verein.Example:7443").is_none(),
            "erster Kontakt: noch nichts angeheftet"
        );
        e.merke_vertrauen("Verein.Example:7443", &fp);
        assert_eq!(
            e.vertrauen_fuer(" verein.example:7443 "),
            Some(fp.as_str()),
            "Adresse wird verglichen, nicht buchstabiert"
        );
        assert_eq!(e.vertrauen.len(), 1);

        // Denselben Server erneut anheften ersetzt, statt zu sammeln.
        let neu = sprechwerk_protocol::zertifikat_fingerabdruck(b"neu");
        e.merke_vertrauen("verein.example:7443", &neu);
        assert_eq!(e.vertrauen.len(), 1, "ein Eintrag je Adresse");
        assert_eq!(e.vertrauen_fuer("verein.example:7443"), Some(neu.as_str()));
    }

    #[test]
    fn vergessen_ist_eine_handlung_und_wirkt() {
        let mut e = Einstellungen::default();
        let fp = sprechwerk_protocol::zertifikat_fingerabdruck(b"verein");
        e.merke_vertrauen("verein.example:7443", &fp);
        assert!(e.vergiss_vertrauen("VEREIN.example:7443"));
        assert!(e.vertrauen_fuer("verein.example:7443").is_none());
        assert!(
            !e.vergiss_vertrauen("verein.example:7443"),
            "nichts zu vergessen ist keine Änderung"
        );
    }

    #[test]
    fn unbrauchbarer_fingerabdruck_wird_nicht_angeheftet() {
        let mut e = Einstellungen::default();
        e.merke_vertrauen("verein.example:7443", "");
        e.merke_vertrauen("verein.example:7443", "3ff0");
        assert!(
            e.vertrauen.is_empty(),
            "ein Eintrag ohne vollen Wert würde alles durchlassen"
        );
    }

    #[test]
    fn angeheftete_zertifikate_ueberleben_das_speichern() {
        let verzeichnis =
            std::env::temp_dir().join(format!("sprechwerk-vertrauen-{}", std::process::id()));
        let pfad = verzeichnis.join("einstellungen.json");
        let fp = sprechwerk_protocol::zertifikat_fingerabdruck(b"verein");
        let mut e = Einstellungen::default();
        e.merke_vertrauen("verein.example:7443", &fp);
        e.speichern(&pfad).unwrap();
        let geladen = Einstellungen::laden(&pfad);
        assert_eq!(
            geladen.vertrauen_fuer("verein.example:7443"),
            Some(fp.as_str()),
            "sonst wäre die Anheftung nach jedem Neustart weg"
        );
        let _ = std::fs::remove_dir_all(&verzeichnis);
    }
}
