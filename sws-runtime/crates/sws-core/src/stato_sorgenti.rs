//! Lo stato delle sorgenti e dei loro dispositivi (04-10-2026): risponde, non
//! risponde, mai collegato. Lo tiene il supervisore, lo scrivono i plugin
//! **ai cambi** (non a ogni giro), lo legge l'IDE per il pallino nell'albero
//! della Configurazione.
//!
//! Generico per sorgente: Modbus riempie il livello dei dispositivi con le
//! unità (`"1"`), MQTT dall'08-11-2026 coi suoi dispositivi (`presa.sandokan`).

use serde::Serialize;
use std::collections::{BTreeMap, HashMap};
use std::sync::RwLock;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Collegamento {
    #[default]
    MaiConnesso,
    Ok,
    NonRisponde,
    /// The serial bus has lent its port to the commissioning of a module
    /// (17-12-2026, plan
    /// `docs/plans/2026-12-17-moduli-modbus-setup-e-messa-in-servizio.md`,
    /// phase 5): it reads nothing until the port comes back. An IDE older
    /// than this value shows it as «responding, with errors», with the reason
    /// in `errore`: the plugin always fills it.
    InMessaInServizio,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct Stato {
    pub stato: Collegamento,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub errore: Option<String>,
    /// Da quando (ms dall'epoca) è in questo stato.
    pub da_ms: u64,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct StatoSorgente {
    #[serde(flatten)]
    pub bus: Stato,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub dispositivi: BTreeMap<String, Stato>,
    /// Vero per le sorgenti i cui dispositivi hanno un tag di disponibilità
    /// ciascuno (MQTT, 08-11-2026). Le unità Modbus non ce l'hanno.
    #[serde(skip)]
    pub tag_per_dispositivo: bool,
}

#[derive(Debug, Default)]
pub struct StatoSorgenti {
    inner: RwLock<HashMap<String, StatoSorgente>>,
}

fn adesso_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Cambia `s` se lo stato o l'errore sono diversi; vero se è cambiato.
fn aggiorna(s: &mut Stato, stato: Collegamento, errore: Option<String>) -> bool {
    if s.stato == stato && s.errore == errore {
        return false;
    }
    if s.stato != stato {
        s.da_ms = adesso_ms();
    }
    s.stato = stato;
    s.errore = errore;
    true
}

impl StatoSorgenti {
    pub fn new() -> Self {
        Self::default()
    }

    /// Una sorgente che parte: il bus e i dispositivi dichiarati, mai collegati.
    pub fn registra(&self, sorgente: &str, dispositivi: impl IntoIterator<Item = String>) {
        let da_ms = adesso_ms();
        let nuovo = Stato {
            stato: Collegamento::MaiConnesso,
            errore: None,
            da_ms,
        };
        let s = StatoSorgente {
            tag_per_dispositivo: false,
            bus: nuovo.clone(),
            dispositivi: dispositivi
                .into_iter()
                .map(|u| (u, nuovo.clone()))
                .collect(),
        };
        self.inner
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .insert(sorgente.to_string(), s);
    }

    /// Da qui in poi i dispositivi di `sorgente` hanno il loro tag
    /// `<sorgente>.<dispositivo>.disponibile`. Si chiama dopo `registra`.
    pub fn con_tag_per_dispositivo(&self, sorgente: &str) {
        let mut m = self.inner.write().unwrap_or_else(|e| e.into_inner());
        m.entry(sorgente.to_string())
            .or_default()
            .tag_per_dispositivo = true;
    }

    /// Lo stato del bus (la connessione). Vero se è cambiato.
    pub fn bus(&self, sorgente: &str, stato: Collegamento, errore: Option<String>) -> bool {
        let mut m = self.inner.write().unwrap_or_else(|e| e.into_inner());
        aggiorna(
            &mut m.entry(sorgente.to_string()).or_default().bus,
            stato,
            errore,
        )
    }

    /// Lo stato di un dispositivo del bus. Vero se è cambiato.
    pub fn dispositivo(
        &self,
        sorgente: &str,
        dispositivo: impl ToString,
        stato: Collegamento,
        errore: Option<String>,
    ) -> bool {
        let mut m = self.inner.write().unwrap_or_else(|e| e.into_inner());
        let s = m.entry(sorgente.to_string()).or_default();
        aggiorna(
            s.dispositivi.entry(dispositivo.to_string()).or_default(),
            stato,
            errore,
        )
    }

    /// Il bus caduto: lui e tutti i suoi dispositivi non rispondono.
    ///
    /// A device «in commissioning» falls too (17-12-2026): a bus that cannot
    /// open its port again after a lend does not leave its devices «in
    /// commissioning».
    pub fn caduta(&self, sorgente: &str, errore: String) {
        let mut m = self.inner.write().unwrap_or_else(|e| e.into_inner());
        let s = m.entry(sorgente.to_string()).or_default();
        aggiorna(&mut s.bus, Collegamento::NonRisponde, Some(errore.clone()));
        for d in s.dispositivi.values_mut() {
            if matches!(d.stato, Collegamento::Ok | Collegamento::InMessaInServizio) {
                aggiorna(d, Collegamento::NonRisponde, Some(errore.clone()));
            }
        }
    }

    /// The bus has lent its port (17-12-2026): it and its devices that
    /// answered are «in commissioning», with `motivo` as the reason. The next
    /// session says again who answers.
    pub fn in_messa_in_servizio(&self, sorgente: &str, motivo: String) {
        let mut m = self.inner.write().unwrap_or_else(|e| e.into_inner());
        let s = m.entry(sorgente.to_string()).or_default();
        aggiorna(
            &mut s.bus,
            Collegamento::InMessaInServizio,
            Some(motivo.clone()),
        );
        for d in s.dispositivi.values_mut() {
            if d.stato == Collegamento::Ok {
                aggiorna(d, Collegamento::InMessaInServizio, Some(motivo.clone()));
            }
        }
    }

    /// The bus has its port again after a lend (17-12-2026): the devices «in
    /// commissioning» go back to the state they had before it, `Ok`. Their
    /// next round says again who answers; a device with a long poll interval
    /// does not stay «in commissioning» until then.
    pub fn fine_messa_in_servizio(&self, sorgente: &str) {
        let mut m = self.inner.write().unwrap_or_else(|e| e.into_inner());
        let Some(s) = m.get_mut(sorgente) else {
            return;
        };
        for d in s.dispositivi.values_mut() {
            if d.stato == Collegamento::InMessaInServizio {
                aggiorna(d, Collegamento::Ok, None);
            }
        }
    }

    pub fn rimuovi(&self, sorgente: &str) {
        self.inner
            .write()
            .unwrap_or_else(|e| e.into_inner())
            .remove(sorgente);
    }

    pub fn istantanea(&self) -> BTreeMap<String, StatoSorgente> {
        self.inner
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cambia_solo_ai_cambi_e_la_caduta_spegne_i_dispositivi_vivi() {
        let s = StatoSorgenti::new();
        s.registra("linea", ["1".into(), "2".into()]);
        assert!(s.bus("linea", Collegamento::Ok, None));
        assert!(
            !s.bus("linea", Collegamento::Ok, None),
            "stesso stato: nessun cambio"
        );
        assert!(s.dispositivo("linea", 1, Collegamento::Ok, None));
        s.caduta("linea", "porta chiusa".into());
        let i = s.istantanea();
        let l = &i["linea"];
        assert_eq!(l.bus.stato, Collegamento::NonRisponde);
        assert_eq!(l.dispositivi["1"].stato, Collegamento::NonRisponde);
        assert_eq!(
            l.dispositivi["2"].stato,
            Collegamento::MaiConnesso,
            "mai collegato resta tale"
        );
        let j = serde_json::to_value(l).unwrap();
        assert_eq!(j["stato"], "non_risponde");
        assert_eq!(j["dispositivi"]["1"]["errore"], "porta chiusa");
        s.rimuovi("linea");
        assert!(s.istantanea().is_empty());
    }

    /// A lent bus (17-12-2026): it and the devices that answered are «in
    /// commissioning», with the reason an old IDE shows; a device that did
    /// not answer keeps its state. The next session says Ok again.
    #[test]
    fn a_lent_bus_says_so_with_a_reason() {
        let s = StatoSorgenti::new();
        s.registra("linea", ["1".into(), "2".into(), "3".into()]);
        s.bus("linea", Collegamento::Ok, None);
        s.dispositivo("linea", 1, Collegamento::Ok, None);
        s.dispositivo("linea", 2, Collegamento::NonRisponde, Some("muto".into()));
        s.in_messa_in_servizio("linea", "porta prestata".into());
        let i = s.istantanea();
        let l = &i["linea"];
        assert_eq!(l.bus.stato, Collegamento::InMessaInServizio);
        assert_eq!(l.dispositivi["1"].stato, Collegamento::InMessaInServizio);
        assert_eq!(l.dispositivi["2"].stato, Collegamento::NonRisponde);
        assert_eq!(l.dispositivi["3"].stato, Collegamento::MaiConnesso);
        let j = serde_json::to_value(l).unwrap();
        assert_eq!(j["stato"], "in_messa_in_servizio");
        assert_eq!(j["errore"], "porta prestata");
        assert!(s.bus("linea", Collegamento::Ok, None));
        assert_eq!(s.istantanea()["linea"].bus.errore, None);
        s.fine_messa_in_servizio("linea");
        let i = s.istantanea();
        assert_eq!(i["linea"].dispositivi["1"].stato, Collegamento::Ok);
        assert_eq!(i["linea"].dispositivi["1"].errore, None);
        assert_eq!(i["linea"].dispositivi["2"].stato, Collegamento::NonRisponde);
    }

    /// A bus that cannot open its port again after a lend: its devices «in
    /// commissioning» fall with it, they do not stay «in commissioning».
    #[test]
    fn a_fall_after_a_lend_takes_the_devices_too() {
        let s = StatoSorgenti::new();
        s.registra("linea", ["1".into()]);
        s.bus("linea", Collegamento::Ok, None);
        s.dispositivo("linea", 1, Collegamento::Ok, None);
        s.in_messa_in_servizio("linea", "porta prestata".into());
        s.caduta("linea", "apertura di /dev/ttyS1: occupata".into());
        let i = s.istantanea();
        assert_eq!(i["linea"].bus.stato, Collegamento::NonRisponde);
        assert_eq!(i["linea"].dispositivi["1"].stato, Collegamento::NonRisponde);
    }
}
