// Die Bruecke zwischen JavaScript (Programmoberflaeche) und Rust
// (Datenbank/Logik). Jede Funktion hier mit #[tauri::command(rename_all = "snake_case")] kann das
// Frontend per invoke("funktionsname", { ... }) aufrufen.

use crate::auftraege::{self, AuftragZeile, NeueAnnahme, Uebersicht};
use crate::auth::{self, Benutzer, NeueMitarbeiterin};
use crate::einstellungen::{self, Einstellungen};
use crate::mitarbeiter::{self, FormularStatus, LohnJahr};
use crate::geschaeft::{self, Auftrag, KundeBearbeiten, Kunde, NeuerAuftrag, NeuerKunde, Posten};
use crate::preisliste::{self, NeuerPreisEintrag, PreisEintrag, PreislisteImport};
use crate::quittung;
use crate::sicherung;
use crate::stunden::{self, StundenEintrag};
use crate::treuhand::{self, Ausgabe, NeueAusgabe};
use crate::AppZustand;
use tauri::State;

type Antwort<T> = Result<T, String>;

fn verbindung_sperren<'a>(zustand: &'a State<'a, AppZustand>) -> std::sync::MutexGuard<'a, rusqlite::Connection> {
    zustand.db.lock().expect("Datenbank-Sperre konnte nicht geholt werden")
}

#[tauri::command(rename_all = "snake_case")]
pub fn anmelden(zustand: State<AppZustand>, benutzername: String, passwort: String) -> Antwort<Benutzer> {
    let conn = verbindung_sperren(&zustand);
    auth::anmelden(&conn, &benutzername, &passwort).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn ist_ersteinrichtung(zustand: State<AppZustand>) -> Antwort<bool> {
    let conn = verbindung_sperren(&zustand);
    auth::ist_ersteinrichtung(&conn).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn ersteinrichtung_abschliessen(
    zustand: State<AppZustand>,
    benutzername: String,
    anzeigename: String,
    passwort: String,
) -> Antwort<Benutzer> {
    let conn = verbindung_sperren(&zustand);
    auth::ersteinrichtung_abschliessen(&conn, &benutzername, &anzeigename, &passwort).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn passwort_aendern(zustand: State<AppZustand>, benutzer_id: i64, neues_passwort: String) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    auth::passwort_aendern(&conn, benutzer_id, &neues_passwort).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn zweites_konto_anlegen(
    zustand: State<AppZustand>,
    benutzername: String,
    anzeigename: String,
    passwort: String,
) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    // Notfall-Zugang, z.B. fuer Mama - "inhaber", damit sie im Ernstfall
    // wirklich alles machen kann und nicht an kuenstlichen Grenzen haengt.
    auth::konto_anlegen(&conn, &benutzername, &anzeigename, &passwort, "inhaber").map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn mitarbeiterin_anlegen(zustand: State<AppZustand>, eingabe: NeueMitarbeiterin) -> Antwort<Benutzer> {
    let conn = verbindung_sperren(&zustand);
    // Bewusst ohne Login - Stefan braucht das nicht, er traegt ihre Stunden
    // selbst ein (ueber "Fuer wen?"). Nur ein Lohnprofil fuer die Treuhand-
    // Lohnabrechnung (treuhand.rs).
    mitarbeiter::personalien_pruefen(&eingabe.geburtsdatum, &eingabe.eintritt, &eingabe.austritt).map_err(|e| e.to_string())?;
    auth::mitarbeiterin_anlegen(&conn, &eingabe).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn mitarbeiterin_profil_aktualisieren(
    zustand: State<AppZustand>,
    benutzer_id: i64,
    anzeigename: String,
    strasse: String,
    plz_ort: String,
    ahv_nummer: String,
    stundenlohn: Option<f64>,
    // Personalien (Reiter "Mitarbeiter") - fehlen sie im Aufruf, bleiben
    // die gespeicherten Werte unveraendert.
    geburtsdatum: Option<String>,
    eintritt: Option<String>,
    austritt: Option<String>,
) -> Antwort<Benutzer> {
    let conn = verbindung_sperren(&zustand);
    if let (Some(g), Some(e), Some(a)) = (&geburtsdatum, &eintritt, &austritt) {
        mitarbeiter::personalien_pruefen(g, e, a).map_err(|e| e.to_string())?;
    }
    auth::mitarbeiterin_profil_aktualisieren(&conn, benutzer_id, &anzeigename, &strasse, &plz_ort, &ahv_nummer, stundenlohn)
        .map_err(|e| e.to_string())?;
    if let (Some(g), Some(e), Some(a)) = (geburtsdatum, eintritt, austritt) {
        mitarbeiter::personalien_setzen(&conn, benutzer_id, &g, &e, &a).map_err(|e| e.to_string())?;
    }
    auth::benutzer_holen(&conn, benutzer_id).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn kunden_suchen(zustand: State<AppZustand>, suchtext: String, archiv_zeigen: bool) -> Antwort<Vec<Kunde>> {
    let conn = verbindung_sperren(&zustand);
    geschaeft::kunden_suchen(&conn, &suchtext, archiv_zeigen).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn kunde_anlegen(zustand: State<AppZustand>, eingabe: NeuerKunde) -> Antwort<Kunde> {
    let conn = verbindung_sperren(&zustand);
    geschaeft::kunde_anlegen(&conn, eingabe).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn kunden_importieren(zustand: State<AppZustand>, eingaben: Vec<NeuerKunde>) -> Antwort<geschaeft::KundenImport> {
    let mut conn = verbindung_sperren(&zustand);
    geschaeft::kunden_importieren(&mut conn, eingaben).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn kunde_holen(zustand: State<AppZustand>, id: i64) -> Antwort<Kunde> {
    let conn = verbindung_sperren(&zustand);
    geschaeft::kunde_holen(&conn, id).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn kartensatz_setzen(zustand: State<AppZustand>, kunde_id: i64, kartensatz: Option<f64>) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    geschaeft::kartensatz_setzen(&conn, kunde_id, kartensatz).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn kunde_aktualisieren(zustand: State<AppZustand>, kunde_id: i64, eingabe: KundeBearbeiten) -> Antwort<Kunde> {
    let conn = verbindung_sperren(&zustand);
    geschaeft::kunde_aktualisieren(&conn, kunde_id, eingabe).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn kunde_loeschen(zustand: State<AppZustand>, kunde_id: i64) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    geschaeft::kunde_loeschen(&conn, kunde_id).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn auftraege_von_kunde(zustand: State<AppZustand>, kunde_id: i64) -> Antwort<Vec<Auftrag>> {
    let conn = verbindung_sperren(&zustand);
    geschaeft::auftraege_von_kunde(&conn, kunde_id).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn auftrag_anlegen(zustand: State<AppZustand>, eingabe: NeuerAuftrag) -> Antwort<Auftrag> {
    let mut conn = verbindung_sperren(&zustand);
    geschaeft::auftrag_anlegen(&mut conn, eingabe).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn monatsstatistik(zustand: State<AppZustand>, jahr: i32) -> Antwort<Vec<geschaeft::MonatsZeile>> {
    let conn = verbindung_sperren(&zustand);
    geschaeft::monatsstatistik(&conn, jahr).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn jetzt_sichern(zustand: State<AppZustand>) -> Antwort<String> {
    let conn = verbindung_sperren(&zustand);
    sicherung::jetzt_sichern(&conn).map(|p| p.display().to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn stunden_erfassen(zustand: State<AppZustand>, benutzer_id: i64, eingabe: stunden::NeuerStundenEintrag) -> Antwort<StundenEintrag> {
    let conn = verbindung_sperren(&zustand);
    stunden::stunden_erfassen(&conn, benutzer_id, &eingabe).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn stunden_importieren(
    zustand: State<AppZustand>,
    benutzer_id: i64,
    eingaben: Vec<stunden::NeuerStundenEintrag>,
) -> Antwort<stunden::StundenImport> {
    let mut conn = verbindung_sperren(&zustand);
    stunden::stunden_importieren(&mut conn, benutzer_id, eingaben).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn eigene_stunden(zustand: State<AppZustand>, benutzer_id: i64, jahr: i32, monat: u32) -> Antwort<Vec<StundenEintrag>> {
    let conn = verbindung_sperren(&zustand);
    stunden::eigene_stunden(&conn, benutzer_id, jahr, monat).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn alle_benutzer(zustand: State<AppZustand>) -> Antwort<Vec<Benutzer>> {
    let conn = verbindung_sperren(&zustand);
    auth::alle_benutzer(&conn).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn einstellungen_lesen(zustand: State<AppZustand>) -> Antwort<Einstellungen> {
    let conn = verbindung_sperren(&zustand);
    einstellungen::einstellungen_lesen(&conn).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn einstellungen_speichern(zustand: State<AppZustand>, eingabe: Einstellungen) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    einstellungen::einstellungen_speichern(&conn, &eingabe).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn datei_als_tabelle_lesen(pfad: String, alle_blaetter: Option<bool>, blattnamen: Option<bool>) -> Antwort<Vec<Vec<String>>> {
    crate::datei::datei_als_tabelle_lesen(&pfad, alle_blaetter.unwrap_or(false), blattnamen.unwrap_or(false))
}

#[tauri::command(rename_all = "snake_case")]
pub fn stunden_fuer_treuhand_exportieren(zustand: State<AppZustand>, jahr: i32, monat: u32) -> Antwort<String> {
    let conn = verbindung_sperren(&zustand);
    sicherung::stunden_fuer_treuhand_exportieren(&conn, jahr, monat).map(|p| p.display().to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn alle_stunden(zustand: State<AppZustand>, jahr: i32, monat: u32) -> Antwort<Vec<StundenEintrag>> {
    let conn = verbindung_sperren(&zustand);
    stunden::alle_stunden(&conn, jahr, monat).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn stunden_loeschen(zustand: State<AppZustand>, id: i64, benutzer_id: i64) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    stunden::stunden_loeschen(&conn, id, benutzer_id).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn ausgaben_kategorien() -> Antwort<Vec<&'static str>> {
    Ok(treuhand::AUSGABEN_KATEGORIEN.to_vec())
}

#[tauri::command(rename_all = "snake_case")]
pub fn ausgabe_erfassen(zustand: State<AppZustand>, eingabe: NeueAusgabe) -> Antwort<Ausgabe> {
    let conn = verbindung_sperren(&zustand);
    treuhand::ausgabe_erfassen(&conn, &eingabe).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn ausgaben_importieren(zustand: State<AppZustand>, eingaben: Vec<NeueAusgabe>) -> Antwort<treuhand::ImportErgebnis> {
    let mut conn = verbindung_sperren(&zustand);
    treuhand::ausgaben_importieren(&mut conn, eingaben).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn einnahmen_importieren(zustand: State<AppZustand>, eingaben: Vec<treuhand::NeueEinnahme>) -> Antwort<treuhand::ImportErgebnis> {
    let mut conn = verbindung_sperren(&zustand);
    treuhand::einnahmen_importieren(&mut conn, eingaben).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn einnahmen_extern_eines_jahres(zustand: State<AppZustand>, jahr: i32) -> Antwort<Vec<treuhand::Einnahme>> {
    let conn = verbindung_sperren(&zustand);
    treuhand::einnahmen_extern_eines_jahres(&conn, jahr).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn einnahme_extern_loeschen(zustand: State<AppZustand>, id: i64) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    treuhand::einnahme_extern_loeschen(&conn, id).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn treuhand_uebersicht(zustand: State<AppZustand>, jahr: i32) -> Antwort<treuhand::TreuhandUebersicht> {
    let conn = verbindung_sperren(&zustand);
    treuhand::treuhand_uebersicht(&conn, jahr).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn ausgaben_eines_jahres(zustand: State<AppZustand>, jahr: i32) -> Antwort<Vec<Ausgabe>> {
    let conn = verbindung_sperren(&zustand);
    treuhand::ausgaben_eines_jahres(&conn, jahr).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn ausgabe_loeschen(zustand: State<AppZustand>, id: i64) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    treuhand::ausgabe_loeschen(&conn, id).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn beleg_oeffnen(pfad: String) -> Antwort<()> {
    sicherung::mit_standardprogramm_oeffnen(std::path::Path::new(&pfad))
}

#[tauri::command(rename_all = "snake_case")]
pub fn quittung_logo_setzen(zustand: State<AppZustand>, quelle: String) -> Antwort<String> {
    let conn = verbindung_sperren(&zustand);
    quittung::logo_setzen(&conn, &quelle)
}

#[tauri::command(rename_all = "snake_case")]
pub fn quittung_logo_entfernen(zustand: State<AppZustand>) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    quittung::logo_entfernen(&conn)
}

#[tauri::command(rename_all = "snake_case")]
pub fn treuhand_bericht_exportieren(zustand: State<AppZustand>, jahr: i32) -> Antwort<String> {
    let conn = verbindung_sperren(&zustand);
    treuhand::treuhand_bericht_exportieren(&conn, jahr).map(|p| p.display().to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn lohnabrechnung_exportieren(zustand: State<AppZustand>, benutzer_id: i64, jahr: i32, monat: u32) -> Antwort<String> {
    let conn = verbindung_sperren(&zustand);
    treuhand::lohnabrechnung_exportieren(&conn, benutzer_id, jahr, monat).map(|p| p.display().to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn lohn_jahresuebersicht(zustand: State<AppZustand>, benutzer_id: i64, jahr: i32) -> Antwort<LohnJahr> {
    let conn = verbindung_sperren(&zustand);
    mitarbeiter::lohn_jahresuebersicht(&conn, benutzer_id, jahr).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn lohn_jahresuebersicht_exportieren(zustand: State<AppZustand>, benutzer_id: i64, jahr: i32) -> Antwort<String> {
    let conn = verbindung_sperren(&zustand);
    mitarbeiter::lohn_jahresuebersicht_exportieren(&conn, benutzer_id, jahr)
        .map(|p| p.display().to_string())
        .map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn formulare_lesen(zustand: State<AppZustand>, benutzer_id: i64) -> Antwort<Vec<FormularStatus>> {
    let conn = verbindung_sperren(&zustand);
    mitarbeiter::formulare_lesen(&conn, benutzer_id).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn formular_setzen(zustand: State<AppZustand>, benutzer_id: i64, formular: String, erledigt: bool) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    mitarbeiter::formular_setzen(&conn, benutzer_id, &formular, erledigt).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn quittung_als_pdf_oeffnen(zustand: State<AppZustand>, auftrag: Auftrag, kunde: Kunde) -> Antwort<String> {
    let conn = verbindung_sperren(&zustand);
    let einstellungen = einstellungen::einstellungen_lesen(&conn).map_err(|e| e.to_string())?;
    let pfad = quittung::quittung_pdf_erzeugen(&auftrag, &kunde, &einstellungen)?;
    sicherung::mit_standardprogramm_oeffnen(&pfad)?;
    Ok(pfad.display().to_string())
}

// ---------- Auftraege (Annahme -> Abrechnen) und Uebersicht ----------

#[tauri::command(rename_all = "snake_case")]
pub fn kunde_nach_nummer(zustand: State<AppZustand>, nummer: i64) -> Antwort<Kunde> {
    let conn = verbindung_sperren(&zustand);
    geschaeft::kunde_nach_nummer(&conn, nummer).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn auftrag_annehmen(zustand: State<AppZustand>, eingabe: NeueAnnahme) -> Antwort<Auftrag> {
    let mut conn = verbindung_sperren(&zustand);
    auftraege::auftrag_annehmen(&mut conn, eingabe).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn auftrag_abrechnen(zustand: State<AppZustand>, auftrag_id: i64, zahlart: String, posten: Vec<Posten>) -> Antwort<Auftrag> {
    let mut conn = verbindung_sperren(&zustand);
    auftraege::auftrag_abrechnen(&mut conn, auftrag_id, &zahlart, posten).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn auftrag_status_setzen(zustand: State<AppZustand>, auftrag_id: i64, status: String) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    auftraege::auftrag_status_setzen(&conn, auftrag_id, &status).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn auftrag_bezahlt_markieren(zustand: State<AppZustand>, auftrag_id: i64) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    auftraege::auftrag_bezahlt_markieren(&conn, auftrag_id).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn auftraege_liste(zustand: State<AppZustand>, filter: String) -> Antwort<Vec<AuftragZeile>> {
    let conn = verbindung_sperren(&zustand);
    auftraege::auftraege_liste(&conn, &filter).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn uebersicht(zustand: State<AppZustand>) -> Antwort<Uebersicht> {
    let conn = verbindung_sperren(&zustand);
    auftraege::uebersicht(&conn).map_err(|e| e.to_string())
}

// ---------- Preisliste ----------

#[tauri::command(rename_all = "snake_case")]
pub fn preisliste_lesen(zustand: State<AppZustand>, inaktive_zeigen: bool) -> Antwort<Vec<PreisEintrag>> {
    let conn = verbindung_sperren(&zustand);
    preisliste::preisliste_lesen(&conn, inaktive_zeigen).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn preis_eintrag_speichern(zustand: State<AppZustand>, id: Option<i64>, eingabe: NeuerPreisEintrag) -> Antwort<PreisEintrag> {
    let conn = verbindung_sperren(&zustand);
    preisliste::preis_eintrag_speichern(&conn, id, &eingabe).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn preis_eintrag_aktiv_setzen(zustand: State<AppZustand>, id: i64, aktiv: bool) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    preisliste::preis_eintrag_aktiv_setzen(&conn, id, aktiv).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn preisliste_importieren(zustand: State<AppZustand>, eingaben: Vec<NeuerPreisEintrag>) -> Antwort<PreislisteImport> {
    let mut conn = verbindung_sperren(&zustand);
    preisliste::preisliste_importieren(&mut conn, eingaben).map_err(|e| e.to_string())
}

/// "Beleg-Design -> Muster ansehen": Beispiel-Beleg mit den (noch nicht
/// gespeicherten) Einstellungen aus dem Formular erzeugen und oeffnen.
#[tauri::command(rename_all = "snake_case")]
pub fn beleg_muster_oeffnen(eingabe: Einstellungen) -> Antwort<String> {
    let pfad = quittung::muster_pdf_erzeugen(&eingabe)?;
    sicherung::mit_standardprogramm_oeffnen(&pfad)?;
    Ok(pfad.display().to_string())
}

/// Sucht auf der Release-Seite nach einer neueren Version (update.rs) -
/// im Hintergrund, damit die Oberflaeche beim Warten aufs Netz nicht haengt.
#[tauri::command(rename_all = "snake_case")]
pub async fn update_pruefen() -> Antwort<crate::update::UpdateInfo> {
    tauri::async_runtime::spawn_blocking(crate::update::update_pruefen)
        .await
        .map_err(|e| e.to_string())?
}

/// Laedt die neue Version herunter, startet den Installer und beendet das
/// Programm, damit er die Dateien ersetzen kann. "/P" = ohne Rueckfragen
/// mit Fortschrittsbalken, "/R" = Programm danach wieder starten
/// (Schalter des Tauri-Installers; unbekannte ignoriert er).
#[tauri::command(rename_all = "snake_case")]
pub async fn update_installieren(app: tauri::AppHandle) -> Antwort<()> {
    let pfad = tauri::async_runtime::spawn_blocking(crate::update::update_herunterladen)
        .await
        .map_err(|e| e.to_string())??;
    std::process::Command::new(&pfad)
        .args(["/P", "/R"])
        .spawn()
        .map_err(|e| format!("Der Installer konnte nicht gestartet werden ({e})."))?;
    app.exit(0);
    Ok(())
}

/// Daten-Paket fuer einen anderen PC (uebergabe.rs) - zeigt es danach im
/// Explorer, zum Kopieren auf einen USB-Stick.
#[tauri::command(rename_all = "snake_case")]
pub fn datenpaket_erstellen(zustand: State<AppZustand>) -> Antwort<String> {
    let conn = verbindung_sperren(&zustand);
    let pfad = crate::uebergabe::datenpaket_erstellen(&conn)?;
    crate::uebergabe::im_explorer_zeigen(&pfad);
    Ok(pfad.display().to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn datenpaket_pruefen(pfad: String) -> Antwort<crate::uebergabe::PaketInfo> {
    crate::uebergabe::datenpaket_pruefen(std::path::Path::new(&pfad))
}

/// Ersetzt die Daten dieses PCs durch das Paket. Sind schon Daten da, wird
/// vorher automatisch gesichert (Sicherungs-Ordner) - nichts geht verloren.
#[tauri::command(rename_all = "snake_case")]
pub fn datenpaket_einspielen(zustand: State<AppZustand>, pfad: String) -> Antwort<()> {
    let mut conn = verbindung_sperren(&zustand);
    let hat_daten: bool = conn
        .query_row("SELECT (SELECT COUNT(*) FROM benutzer) + (SELECT COUNT(*) FROM kunden) > 0", [], |z| z.get(0))
        .unwrap_or(true);
    if hat_daten {
        sicherung::jetzt_sichern(&conn)?;
    }
    crate::uebergabe::datenpaket_einspielen(&mut conn, std::path::Path::new(&pfad))
}

// ---- Kundenordner einlesen (kundenordner.rs) ----
// Das Lesen hunderter Excel-Dateien dauert einige Sekunden - darum im
// Hintergrund, mit einer eigenen Datenbankverbindung, damit die
// Oberflaeche nicht haengt.

#[tauri::command(rename_all = "snake_case")]
pub async fn kundenordner_vorschau(pfad: String) -> Antwort<Vec<crate::kundenordner::OrdnerVorschau>> {
    tauri::async_runtime::spawn_blocking(move || {
        let conn = crate::db::verbinden().map_err(|e| e.to_string())?;
        crate::kundenordner::vorschau(&conn, std::path::Path::new(&pfad))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command(rename_all = "snake_case")]
pub async fn kundenordner_importieren(pfad: String) -> Antwort<crate::kundenordner::OrdnerImport> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut conn = crate::db::verbinden().map_err(|e| e.to_string())?;
        conn.busy_timeout(std::time::Duration::from_secs(30)).map_err(|e| e.to_string())?;
        crate::kundenordner::importieren(&mut conn, std::path::Path::new(&pfad))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command(rename_all = "snake_case")]
pub fn alte_rechnungen_von_kunde(zustand: State<AppZustand>, kunde_id: i64) -> Antwort<Vec<crate::kundenordner::AlteRechnung>> {
    let conn = verbindung_sperren(&zustand);
    crate::kundenordner::alte_rechnungen_von_kunde(&conn, kunde_id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn kunden_dateien_von_kunde(zustand: State<AppZustand>, kunde_id: i64) -> Antwort<Vec<crate::kundenordner::KundenDatei>> {
    let conn = verbindung_sperren(&zustand);
    crate::kundenordner::dateien_von_kunde(&conn, kunde_id)
}

/// Oeffnet eine aus dem Kundenordner uebernommene Datei (z.B. die alte
/// Excel-Rechnung) mit dem Standardprogramm.
#[tauri::command(rename_all = "snake_case")]
pub fn kunden_datei_oeffnen(zustand: State<AppZustand>, id: i64) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    let pfad = crate::kundenordner::datei_auspacken(&conn, id)?;
    sicherung::mit_standardprogramm_oeffnen(&pfad)
}

#[tauri::command(rename_all = "snake_case")]
pub fn auftraege_monatsumsatz(zustand: State<AppZustand>, jahr: i32) -> Antwort<Vec<treuhand::MonatsUmsatz>> {
    let conn = verbindung_sperren(&zustand);
    treuhand::auftraege_monatsumsatz(&conn, jahr).map_err(|e| e.to_string())
}

// ---------------------------------------------------------------------------
// Nachtraeglich korrigieren: alles, was importiert oder erfasst wurde, laesst
// sich im Programm selbst richtigstellen - ohne Hilfe von aussen.
// ---------------------------------------------------------------------------

#[tauri::command(rename_all = "snake_case")]
pub fn ausgabe_aendern(zustand: State<AppZustand>, id: i64, eingabe: NeueAusgabe) -> Antwort<Ausgabe> {
    let conn = verbindung_sperren(&zustand);
    treuhand::ausgabe_aendern(&conn, id, &eingabe).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn einnahme_extern_aendern(zustand: State<AppZustand>, id: i64, eingabe: treuhand::NeueEinnahme) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    treuhand::einnahme_extern_aendern(&conn, id, &eingabe).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn alte_rechnung_aendern(
    zustand: State<AppZustand>,
    id: i64,
    datum: String,
    summe: f64,
    zahlart: String,
    posten: String,
) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    crate::kundenordner::alte_rechnung_aendern(&conn, id, &datum, summe, &zahlart, &posten)
}

#[tauri::command(rename_all = "snake_case")]
pub fn alte_rechnung_loeschen(zustand: State<AppZustand>, id: i64) -> Antwort<()> {
    let mut conn = verbindung_sperren(&zustand);
    crate::kundenordner::alte_rechnung_loeschen(&mut conn, id)
}

#[tauri::command(rename_all = "snake_case")]
pub fn stunden_aendern(
    zustand: State<AppZustand>,
    id: i64,
    benutzer_id: i64,
    eingabe: stunden::NeuerStundenEintrag,
) -> Antwort<StundenEintrag> {
    let conn = verbindung_sperren(&zustand);
    stunden::stunden_aendern(&conn, id, benutzer_id, &eingabe).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn auftrag_korrigieren(
    zustand: State<AppZustand>,
    auftrag_id: i64,
    zahlart: String,
    posten: Vec<Posten>,
    datum: String,
) -> Antwort<Auftrag> {
    let mut conn = verbindung_sperren(&zustand);
    auftraege::auftrag_korrigieren(&mut conn, auftrag_id, &zahlart, posten, &datum).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn auftrag_stornieren(zustand: State<AppZustand>, auftrag_id: i64) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    auftraege::auftrag_stornieren(&conn, auftrag_id).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn auftrag_storno_aufheben(zustand: State<AppZustand>, auftrag_id: i64) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    auftraege::auftrag_storno_aufheben(&conn, auftrag_id).map_err(|e| e.to_string())
}

// Einfuehrung beim ersten Anmelden (siehe einstellungen.rs).
#[tauri::command(rename_all = "snake_case")]
pub fn einfuehrung_gesehen(zustand: State<AppZustand>, benutzer_id: i64) -> Antwort<bool> {
    let conn = verbindung_sperren(&zustand);
    einstellungen::einfuehrung_gesehen(&conn, benutzer_id).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn einfuehrung_merken(zustand: State<AppZustand>, benutzer_id: i64, gesehen: bool) -> Antwort<()> {
    let conn = verbindung_sperren(&zustand);
    einstellungen::einfuehrung_merken(&conn, benutzer_id, gesehen).map_err(|e| e.to_string())
}

#[tauri::command(rename_all = "snake_case")]
pub fn erste_schritte(zustand: State<AppZustand>) -> Antwort<einstellungen::ErsteSchritte> {
    let conn = verbindung_sperren(&zustand);
    einstellungen::erste_schritte(&conn).map_err(|e| e.to_string())
}

// Passwort vergessen (siehe auth.rs): Code in "Dokumente \ Atelierbuch Straub"
// schreiben und die Datei im Explorer zeigen; danach Code + neues Passwort.
fn reset_ordner() -> std::path::PathBuf {
    let s = sicherung::sicherungs_ordner();
    s.parent().map(std::path::Path::to_path_buf).unwrap_or(s)
}

#[tauri::command(rename_all = "snake_case")]
pub fn passwort_reset_starten(zustand: State<AppZustand>) -> Antwort<auth::ResetStart> {
    let conn = verbindung_sperren(&zustand);
    let start = auth::passwort_reset_starten(&conn, &reset_ordner(), chrono::Utc::now().timestamp())?;
    crate::uebergabe::im_explorer_zeigen(std::path::Path::new(&start.datei));
    Ok(start)
}

#[tauri::command(rename_all = "snake_case")]
pub fn passwort_reset_abschliessen(
    zustand: State<AppZustand>,
    code: String,
    benutzername: String,
    neues_passwort: String,
) -> Antwort<Benutzer> {
    let conn = verbindung_sperren(&zustand);
    let benutzer = auth::passwort_reset_abschliessen(&conn, &code, &benutzername, &neues_passwort, chrono::Utc::now().timestamp())?;
    let _ = std::fs::remove_file(reset_ordner().join(auth::RESET_DATEINAME));
    Ok(benutzer)
}
