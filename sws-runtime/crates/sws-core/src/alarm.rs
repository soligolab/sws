//! ISA-18.2-compliant alarm engine.
//!
//! State machine (4 states per ISA-18.2):
//!
//!   Normal ────activate───► Active-Unacked
//!                                  │ ack()
//!                                  ▼
//!   Normal ◄───normalize──── Active-Acked
//!
//!   Normal-Unacked ◄─────────── (cleared before ack)
//!      │ ack()
//!      ▼
//!   Normal
//!
//! T-10 additions:
//!   - Composite conditions: And / Or / Not
//!   - on_delay_s / off_delay_s: activation/clear hysteresis by time
//!   - inhibit_tag + inhibit_condition: suppress alarm based on another tag

use crate::tag::{TagId, TagQuality, TagState, TagValue};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};
use tokio::sync::{broadcast, RwLock};

// ── Types ─────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum AlarmSeverity {
    Info,
    #[default]
    Warning,
    Critical,
}

impl AlarmSeverity {
    /// Per `skip_serializing_if`: il valore che serde metterebbe comunque.
    pub fn e_default(&self) -> bool {
        *self == AlarmSeverity::default()
    }
}

/// ISA-18.2 alarm state — four states.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum IsaState {
    #[default]
    Normal,
    ActiveUnacked,
    ActiveAcked,
    NormalUnacked,
}

impl IsaState {
    pub fn is_active(self) -> bool {
        matches!(self, IsaState::ActiveUnacked | IsaState::ActiveAcked)
    }
    pub fn needs_ack(self) -> bool {
        matches!(self, IsaState::ActiveUnacked | IsaState::NormalUnacked)
    }
}

/// Alarm trigger condition. Atomic and composite variants.
///
/// Composite conditions (`And`, `Or`, `Not`) let you express:
///   - range alarm: `And([Above{10}, Below{100}])` → fires when 10 < value < 100
///   - out-of-range: `Or([Above{100}, Below{10}])`
///   - inverted: `Not(BoolTrue)` ≡ BoolFalse
///
/// `dead_band` only applies to atomic `Above`/`Below` conditions.
/// Composite conditions propagate the dead_band to their children.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AlarmCondition {
    Above {
        threshold: f64,
    },
    Below {
        threshold: f64,
    },
    BoolEquals {
        value: bool,
    },
    BoolTrue,
    BoolFalse,
    /// Fires when ALL child conditions are true simultaneously.
    And {
        conditions: Vec<AlarmCondition>,
    },
    /// Fires when ANY child condition is true.
    Or {
        conditions: Vec<AlarmCondition>,
    },
    /// Fires when the child condition is NOT true.
    Not {
        condition: Box<AlarmCondition>,
    },
}

impl AlarmCondition {
    fn as_f64(v: &TagValue) -> Option<f64> {
        match v {
            TagValue::Float(f) => Some(*f),
            TagValue::Int(i) => Some(*i as f64),
            TagValue::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            TagValue::Str(s) => s.trim().parse().ok(),
            // Un array o una struttura NON sono un numero (Fase 1b): un
            // allarme si mette su una foglia, non su una radice. `None` =
            // la condizione non scatta, come per una stringa non numerica.
            TagValue::Array(_) | TagValue::Struct(_) => None,
        }
    }

    pub fn evaluate(&self, value: &TagValue) -> bool {
        match self {
            Self::Above { threshold } => Self::as_f64(value).is_some_and(|v| v > *threshold),
            Self::Below { threshold } => Self::as_f64(value).is_some_and(|v| v < *threshold),
            Self::BoolEquals { value: want } => matches!(value, TagValue::Bool(b) if b == want),
            Self::BoolTrue => matches!(value, TagValue::Bool(true)),
            Self::BoolFalse => matches!(value, TagValue::Bool(false)),
            Self::And { conditions } => conditions.iter().all(|c| c.evaluate(value)),
            Self::Or { conditions } => conditions.iter().any(|c| c.evaluate(value)),
            Self::Not { condition } => !condition.evaluate(value),
        }
    }

    /// Returns true when the alarm should CLEAR (leave active state).
    /// For `Above`/`Below`, applies dead_band hysteresis.
    /// For composites, dead_band is propagated to atomic children.
    pub fn evaluate_clear(&self, value: &TagValue, dead_band: f64) -> bool {
        match self {
            Self::Above { threshold } => {
                Self::as_f64(value).is_none_or(|v| v < threshold - dead_band)
            }
            Self::Below { threshold } => {
                Self::as_f64(value).is_none_or(|v| v > threshold + dead_band)
            }
            Self::BoolEquals { value: want } => !matches!(value, TagValue::Bool(b) if b == want),
            Self::BoolTrue => !matches!(value, TagValue::Bool(true)),
            Self::BoolFalse => !matches!(value, TagValue::Bool(false)),
            // And fires when ALL true → clears when ANY clears
            Self::And { conditions } => conditions
                .iter()
                .any(|c| c.evaluate_clear(value, dead_band)),
            // Or fires when ANY true → clears when ALL clear
            Self::Or { conditions } => conditions
                .iter()
                .all(|c| c.evaluate_clear(value, dead_band)),
            // Not fires when child is false → clears when child fires
            Self::Not { condition } => condition.evaluate(value),
        }
    }
}

/// Un livello di un allarme: quando scatta, quanto è grave, cosa dice.
///
/// Un tag si aggancia a **un solo** allarme, e i livelli sono le soglie dentro
/// quell'allarme (decisione del maintainer, 23-09-2026). Prima si
/// dichiaravano N allarmi distinti sullo stesso tag e scattavano **tutti
/// insieme**: con soglie 60/70/80 e il valore a 85 il runtime ne teneva tre
/// attivi per un solo fenomeno, l'operatore vedeva tre righe e la notifica
/// partiva tre volte.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AlarmLevel {
    pub condition: AlarmCondition,
    #[serde(default)]
    pub severity: AlarmSeverity,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub message: String,
    /// Isteresi di **questo** livello; assente = quella dell'allarme.
    ///
    /// Serve davvero: nel template `homeassistant-pro` «batteria sotto 15%» ha
    /// banda morta 3 e «sotto 5%» ha banda morta 1, perché una soglia di
    /// guardia e una di emergenza non oscillano allo stesso modo. Tenendola
    /// solo sull'allarme, unire i due livelli ne avrebbe persa una.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dead_band: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlarmDef {
    pub id: String,
    pub tag: TagId,
    /// I livelli, dal 23-09-2026. Vuoto = questo allarme è nel **formato
    /// vecchio** (`condition`/`severity`/`message` qui sotto): si legge, per
    /// poter aprire e correggere un progetto scritto prima, ma il validatore
    /// **rifiuta il salvataggio** finché qualcuno non lo converte a mano. Non
    /// c'è migrazione automatica: decisione del maintainer, «sono progetti di
    /// test/prova, basta correggere i template e non permettermi di salvare un
    /// progetto riaperto se non correggo io gli allarmi».
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub levels: Vec<AlarmLevel>,
    /// Formato vecchio: una condizione sola. Si deserializza ancora; nessuno
    /// la scrive più.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<AlarmCondition>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub message: String,
    /// Severità del formato vecchio. Nel formato nuovo sta nei livelli e
    /// questo campo non significa niente: non si riscrive quando vale il
    /// default, per non lasciare nel file una riga che sembra decidere
    /// qualcosa e non decide niente.
    #[serde(default, skip_serializing_if = "AlarmSeverity::e_default")]
    pub severity: AlarmSeverity,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dead_band: Option<f64>,
    /// Seconds the condition must be continuously true before the alarm activates.
    /// 0 or absent → immediate activation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_delay_s: Option<f64>,
    /// Seconds the condition must be continuously false before the alarm clears.
    /// 0 or absent → immediate clear.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub off_delay_s: Option<f64>,
    /// Tag that, when its value matches `inhibit_condition` (default: BoolTrue),
    /// suppresses this alarm (prevents activation while inhibited).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inhibit_tag: Option<TagId>,
    /// Condition on `inhibit_tag` that means "alarm is inhibited".
    /// Defaults to `BoolTrue` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inhibit_condition: Option<AlarmCondition>,
    /// I destinatari **propri** di questo allarme, per `AlarmEmailMode::Propri`.
    /// Fino al 29-09-2026 erano semplici indirizzi, e i progetti di allora si
    /// leggono ancora (vedi [`Destinatario`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify_email: Option<Vec<Destinatario>>,
    /// Dove va l'email di questo allarme. **Assente** vuol dire: i suoi
    /// destinatari se ne ha (è ciò che facevano i progetti scritti prima del
    /// campo), altrimenti quelli di progetto — vedi [`AlarmDef::modo_email`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email_mode: Option<AlarmEmailMode>,
    /// Seconds after activation before escalating (if alarm not ACKed).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escalate_after_s: Option<f64>,
    /// I destinatari dell'escalation (per allarme, decisione del 29-09-2026).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub escalate_to: Option<Vec<Destinatario>>,
    /// Where this alarm's Telegram message goes. **Absent means `Global`**, so
    /// projects written before this field existed keep notifying every chat —
    /// which is what they did, and silently changing that would lose alarms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telegram_mode: Option<AlarmTelegramMode>,
    /// Chats for `AlarmTelegramMode::Chats`. Ignored in the other two modes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telegram_chat_ids: Option<Vec<String>>,
}

impl AlarmDef {
    /// Il modo email effettivo. Un allarme senza `email_mode` scritto prima del
    /// 29-09-2026 mandava solo ai suoi `notify_email`: se li ha, resta così;
    /// se non li ha, prende quelli di progetto — che nei progetti vecchi non ci
    /// sono, quindi niente cambia finché qualcuno non li aggiunge.
    pub fn modo_email(&self) -> AlarmEmailMode {
        match self.email_mode {
            Some(m) => m,
            None if self.notify_email.as_ref().is_some_and(|v| !v.is_empty()) => {
                AlarmEmailMode::Propri
            }
            None => AlarmEmailMode::Progetto,
        }
    }

    /// I livelli effettivi: quelli dichiarati, o il formato vecchio letto come
    /// un livello solo. Il motore passa **sempre** di qui, così un progetto
    /// non ancora convertito continua a proteggere l'impianto mentre qualcuno
    /// lo sistema.
    pub fn livelli(&self) -> Vec<AlarmLevel> {
        if !self.levels.is_empty() {
            return self.levels.clone();
        }
        match &self.condition {
            Some(c) => vec![AlarmLevel {
                condition: c.clone(),
                severity: self.severity,
                message: self.message.clone(),
                dead_band: None,
            }],
            None => Vec::new(),
        }
    }

    /// Scritto prima del 23-09-2026: una condizione sola, fuori dai livelli.
    /// Il validatore lo rifiuta al salvataggio.
    pub fn formato_vecchio(&self) -> bool {
        self.levels.is_empty() && self.condition.is_some()
    }

    /// Il livello che vince fra quelli veri, e il suo indice.
    ///
    /// **La severità più alta**, qualunque sia l'ordine in cui le condizioni
    /// sono scritte (decisione del maintainer, 23-09-2026). Con soglie
    /// 60/70/80 e il valore a 85 l'allarme è Critical, che è quello che uno si
    /// aspetta guardando il pannello — con l'ordine di dichiarazione sarebbe
    /// stato Info, cioè il contrario.
    ///
    /// **A parità di severità vince l'ultima dichiarata fra quelle vere**
    /// (decisione del maintainer, 24-09-2026; prima vinceva la prima). I
    /// livelli si scrivono in scala crescente — così li ordina anche la
    /// conversione dal formato vecchio — quindi l'ultima vera è la soglia più
    /// alta raggiunta. Con la regola di prima, due Critical a 70 e a 80
    /// facevano comparire sempre quello a 70: **il secondo non sarebbe
    /// comparso mai, per nessun valore**, e il difetto si è visto su un
    /// progetto vero. Il validatore ora avvisa quando due livelli condividono
    /// la severità, perché di solito è un refuso.
    pub fn livello_vincente(&self, value: &TagValue) -> Option<(usize, AlarmLevel)> {
        self.livelli()
            .into_iter()
            .enumerate()
            .filter(|(_, l)| l.condition.evaluate(value))
            .max_by_key(|(i, l)| (l.severity, *i))
    }
}

/// Un destinatario email: l'indirizzo e, se diversa da quella del canale, la
/// lingua in cui scrivergli (decisione del 29-09-2026: «`{indirizzo, lingua}`
/// subito», una migrazione sola invece di due).
///
/// Si legge **anche la stringa nuda** dei progetti scritti prima, così un
/// progetto vecchio si apre com'era; si scrive sempre nella forma nuova.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "DestinatarioLetto")]
pub struct Destinatario {
    pub indirizzo: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lingua: Option<String>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum DestinatarioLetto {
    Nudo(String),
    Pieno {
        indirizzo: String,
        #[serde(default)]
        lingua: Option<String>,
    },
}

impl From<DestinatarioLetto> for Destinatario {
    fn from(d: DestinatarioLetto) -> Self {
        match d {
            DestinatarioLetto::Nudo(indirizzo) => Destinatario {
                indirizzo,
                lingua: None,
            },
            DestinatarioLetto::Pieno { indirizzo, lingua } => Destinatario {
                indirizzo,
                // Una lingua vuota è «come il canale», non una lingua.
                lingua: lingua.filter(|l| !l.trim().is_empty()),
            },
        }
    }
}

/// Dove va l'email di un allarme — lo stesso schema di [`AlarmTelegramMode`]
/// (scelta del maintainer, 29-09-2026).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlarmEmailMode {
    /// I destinatari di progetto (Configurazione → Notifiche).
    Progetto,
    /// Solo i destinatari propri dell'allarme (`notify_email`).
    Propri,
    /// Nessuna email per questo allarme.
    Off,
}

/// Per-alarm Telegram routing.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum AlarmTelegramMode {
    /// The chats configured in Configuration → Notifications. The default.
    #[default]
    Global,
    /// Only the chats listed in `telegram_chat_ids`.
    Chats,
    /// No Telegram message for this alarm.
    Off,
}

/// Resolved routing for one alarm — what the notification supervisor acts on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TelegramRouting {
    /// Don't send.
    Skip,
    /// Send to the globally configured chats.
    GlobalChats,
    /// Send only to these chats. May be **empty**, which the caller reports as a
    /// misconfiguration rather than quietly falling back to the global chats:
    /// "specific chats" with none listed is an unfinished setting, and falling
    /// back would broadcast an alarm the user was trying to narrow.
    Chats(Vec<String>),
}

impl AlarmDef {
    /// Where this alarm's Telegram message should go.
    pub fn telegram_routing(&self) -> TelegramRouting {
        match self.telegram_mode.unwrap_or_default() {
            AlarmTelegramMode::Global => TelegramRouting::GlobalChats,
            AlarmTelegramMode::Off => TelegramRouting::Skip,
            AlarmTelegramMode::Chats => {
                TelegramRouting::Chats(self.telegram_chat_ids.clone().unwrap_or_default())
            }
        }
    }
}

/// Live alarm state — serialized in WS/REST snapshots.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlarmState {
    pub def: AlarmDef,
    pub isa_state: IsaState,
    pub active: bool,
    pub acknowledged: bool,
    pub activated_at_ms: Option<u64>,
    pub ack_at_ms: Option<u64>,
    pub normalized_at_ms: Option<u64>,
    pub last_value: Option<TagValue>,
    /// La severità del **livello che sta scattando adesso** (23-09-2026).
    /// Con più livelli in un allarme, `def.severity` non basta più: dice
    /// quella del formato vecchio, non quella in vigore. Chi mostra o notifica
    /// deve leggere questa.
    #[serde(default)]
    pub severity: AlarmSeverity,
    /// Il messaggio del livello che sta scattando adesso, stessa ragione.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub message: String,
    /// L'indice del livello in vigore, per chi deve dire *quale* soglia è.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<usize>,
}

fn def_severity_iniziale(d: &AlarmDef) -> AlarmSeverity {
    d.livelli()
        .first()
        .map(|l| l.severity)
        .unwrap_or(d.severity)
}

fn def_message_iniziale(d: &AlarmDef) -> String {
    d.livelli()
        .first()
        .map(|l| l.message.clone())
        .unwrap_or_else(|| d.message.clone())
}

impl AlarmState {
    fn from_def(def: AlarmDef) -> Self {
        Self {
            isa_state: IsaState::Normal,
            active: false,
            acknowledged: false,
            activated_at_ms: None,
            ack_at_ms: None,
            normalized_at_ms: None,
            last_value: None,
            // A riposo vale il primo livello: è quello che l'elenco mostra
            // quando l'allarme non sta scattando.
            severity: def_severity_iniziale(&def),
            message: def_message_iniziale(&def),
            level: None,
            def,
        }
    }

    fn sync_compat(&mut self) {
        self.active = self.isa_state.is_active();
        self.acknowledged = !self.isa_state.needs_ack() && self.isa_state != IsaState::Normal
            || self.isa_state == IsaState::ActiveAcked;
    }
}

/// Una riga dello storico allarmi: **uno scatto** di un allarme, dalla sua
/// attivazione al rientro e alla conferma. La chiave è
/// `(alarm_id, ts_activated_ms)`.
///
/// Dal 25-09-2026 la riga **nasce allo scatto** e si riscrive a ogni
/// transizione (piano `2026-09-25-storico-allarmi-dallo-scatto.md`). Prima
/// nasceva solo a evento completo, cioè dopo la conferma: un allarme che
/// scattava, notificava su Telegram e rientrava senza che nessuno lo
/// confermasse non entrava mai nello storico.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AlarmEvent {
    pub alarm_id: String,
    /// Messaggio del livello **più grave raggiunto** durante lo scatto.
    pub alarm_message: String,
    /// Severità del livello più grave raggiunto.
    pub severity: AlarmSeverity,
    pub ts_activated_ms: u64,
    pub ts_acked_ms: Option<u64>,
    pub ts_normalized_ms: Option<u64>,
    /// Dallo scatto al rientro; vuota finché l'allarme è attivo.
    pub duration_s: Option<f64>,
    pub acked_by: Option<String>,
    /// La riga è stata chiusa senza che l'allarme finisse il suo giro: il
    /// runtime si è spento o è caduto, o gli allarmi sono stati ricaricati
    /// (anche una modifica dall'IDE). Se l'allarme era ancora vero, riscatta
    /// e apre una riga nuova.
    #[serde(default)]
    pub interrotto: bool,
}

/// Quante righe tiene lo storico in memoria (il ripiego quando il progetto
/// non ha un datastore SQLite). Prima non aveva tetto.
const RIGHE_IN_MEMORIA: usize = 1000;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShelvedAlarm {
    pub alarm_id: String,
    pub reason: String,
    pub until_ms: u64,
    pub shelved_by: String,
    pub shelved_at_ms: u64,
}

// ── Internal state ────────────────────────────────────────────────────────────

/// Per-alarm pending timer state for on_delay / off_delay.
#[derive(Debug, Default)]
struct AlarmTimer {
    /// Epoch ms when the condition first became true (for on_delay).
    /// None if condition is currently false or delay already elapsed.
    condition_true_since_ms: Option<u64>,
    /// Epoch ms when the condition first became false (for off_delay).
    condition_false_since_ms: Option<u64>,
}

// ── AlarmDb ───────────────────────────────────────────────────────────────────

/// Callback opzionale chiamata a ogni evento (il giornale degli allarmi).
type JournalCb = Arc<RwLock<Option<Box<dyn Fn(AlarmEvent) + Send + Sync + 'static>>>>;

pub struct AlarmDb {
    states: Arc<RwLock<HashMap<String, AlarmState>>>,
    by_tag: Arc<RwLock<HashMap<TagId, Vec<String>>>>,
    /// Alarms that re-evaluate when their inhibit_tag changes.
    by_inhibit_tag: Arc<RwLock<HashMap<TagId, Vec<String>>>>,
    /// Last known value of each inhibit tag (updated on evaluate()).
    inhibit_values: Arc<RwLock<HashMap<TagId, TagValue>>>,
    timers: Arc<RwLock<HashMap<String, AlarmTimer>>>,
    shelved: Arc<RwLock<HashMap<String, ShelvedAlarm>>>,
    /// La riga di ogni allarme che non ha ancora finito il suo giro (rientro
    /// **e** conferma). È la stessa riga dello storico, tenuta qui per
    /// aggiornarla alla transizione successiva.
    open_events: Arc<RwLock<HashMap<String, AlarmEvent>>>,
    journal: Arc<RwLock<Vec<AlarmEvent>>>,
    tx: broadcast::Sender<AlarmState>,
    journal_cb: JournalCb,
    /// Il progetto a cui appartengono gli allarmi caricati (vedi `carica`).
    progetto: Arc<RwLock<Option<std::path::PathBuf>>>,
    /// Lo stato messo da parte alla chiusura, per riprenderlo se lo stesso
    /// progetto si riapre (vedi `chiudi`).
    memoria: Arc<RwLock<Option<MemoriaAllarmi>>>,
}

/// Lo stato degli allarmi di un progetto, tenuto fra una chiusura e la
/// riapertura dello stesso progetto.
struct MemoriaAllarmi {
    progetto: std::path::PathBuf,
    stati: HashMap<String, AlarmState>,
    sospesi: HashMap<String, ShelvedAlarm>,
    aperte: HashMap<String, AlarmEvent>,
    timer: HashMap<String, AlarmTimer>,
    giornale: Vec<AlarmEvent>,
}

impl AlarmDb {
    pub fn new(channel_capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(channel_capacity);
        Self {
            states: Arc::new(RwLock::new(HashMap::new())),
            by_tag: Arc::new(RwLock::new(HashMap::new())),
            by_inhibit_tag: Arc::new(RwLock::new(HashMap::new())),
            inhibit_values: Arc::new(RwLock::new(HashMap::new())),
            timers: Arc::new(RwLock::new(HashMap::new())),
            shelved: Arc::new(RwLock::new(HashMap::new())),
            open_events: Arc::new(RwLock::new(HashMap::new())),
            journal: Arc::new(RwLock::new(Vec::new())),
            tx,
            journal_cb: Arc::new(RwLock::new(None)),
            progetto: Arc::new(RwLock::new(None)),
            memoria: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn set_journal_callback<F>(&self, cb: F)
    where
        F: Fn(AlarmEvent) + Send + Sync + 'static,
    {
        *self.journal_cb.write().await = Some(Box::new(cb));
    }

    /// Stacca il callback: il progetto nuovo non ha dove scrivere lo storico.
    /// Prima restava quello del progetto precedente, che continuava a
    /// riceverne le righe.
    pub async fn clear_journal_callback(&self) {
        *self.journal_cb.write().await = None;
    }

    /// Ricarica gli allarmi **dello stesso progetto** (salvataggio della scheda
    /// Allarmi, ricarica a caldo): come `carica` con il progetto corrente.
    pub async fn load(&self, defs: Vec<AlarmDef>) {
        let progetto = self.progetto.read().await.clone();
        self.carica(defs, progetto).await;
    }

    /// Chiude il progetto: lo stato degli allarmi si **mette da parte**, legato
    /// alla cartella, invece di buttarlo via. Se lo stesso progetto si riapre
    /// (un deploy sul dispositivo fa chiudi → sostituisci i file → riapri),
    /// `carica` lo riprende; se se ne apre un altro, le righe rimaste aperte si
    /// chiudono lì come interrotte. Senza progetto aperto non fa niente — così
    /// una seconda chiusura non cancella la prima memoria.
    pub async fn chiudi(&self) {
        let Some(dir) = self.progetto.write().await.take() else {
            return;
        };
        let memoria = MemoriaAllarmi {
            progetto: dir,
            stati: std::mem::take(&mut *self.states.write().await),
            sospesi: std::mem::take(&mut *self.shelved.write().await),
            aperte: std::mem::take(&mut *self.open_events.write().await),
            timer: std::mem::take(&mut *self.timers.write().await),
            giornale: std::mem::take(&mut *self.journal.write().await),
        };
        self.by_tag.write().await.clear();
        self.by_inhibit_tag.write().await.clear();
        self.inhibit_values.write().await.clear();
        *self.memoria.write().await = Some(memoria);
    }

    /// Carica gli allarmi del progetto `progetto` (26-09-2026).
    ///
    /// Un allarme che c'era già **nello stesso progetto** con la **stessa
    /// definizione** tiene il suo stato: attivo o rientrato, riconosciuto o
    /// no, sospeso, la sua riga di storico aperta, i timer di ritardo. Prima
    /// ogni ricarica azzerava tutto: un allarme attivo e già riconosciuto
    /// «scattava» di nuovo al primo aggiornamento del tag, e a ogni deploy — a
    /// ogni «Invia ora» — partiva un Telegram per ogni allarme in corso, con
    /// una riga «interrotta» e una nuova nello storico. Gli allarmi nuovi o
    /// cambiati ripartono da zero; quelli spariti chiudono la loro riga come
    /// interrotta. Con un progetto diverso non si eredita niente: due progetti
    /// possono avere un allarme con lo stesso id.
    pub async fn carica(&self, defs: Vec<AlarmDef>, progetto: Option<std::path::PathBuf>) {
        // Da dove si può riprendere: lo stato vivo se è lo stesso progetto,
        // altrimenti quello messo da parte alla chiusura se è di questo progetto.
        let corrente = self.progetto.read().await.clone();
        let memoria = self.memoria.write().await.take();
        let (mut vecchi, altra_memoria) = match (&progetto, &corrente) {
            (Some(p), Some(c)) if p == c => (Some(self.stato_vivo().await), memoria),
            _ => match memoria {
                Some(m) if progetto.as_ref() == Some(&m.progetto) => {
                    let vivo = self.stato_vivo().await;
                    (Some(m), Some(vivo))
                }
                altro => (None, altro),
            },
        };
        // Le righe aperte che non si riprendono si chiudono come interrotte:
        // quelle di un'altra memoria o dello stato vivo di un altro progetto,
        // e quelle degli allarmi spariti o cambiati.
        let mut interrotte: Vec<AlarmEvent> = Vec::new();
        if let Some(m) = altra_memoria {
            interrotte.extend(m.aperte.into_values());
        }
        if vecchi.is_none() {
            interrotte.extend(self.open_events.write().await.drain().map(|(_, ev)| ev));
        }
        let firma = |d: &AlarmDef| serde_json::to_string(d).unwrap_or_default();
        let tenuti: HashSet<String> = match &vecchi {
            Some(v) => defs
                .iter()
                .filter(|d| {
                    v.stati
                        .get(&d.id)
                        .is_some_and(|st| firma(&st.def) == firma(d))
                })
                .map(|d| d.id.clone())
                .collect(),
            None => HashSet::new(),
        };
        if let Some(v) = vecchi.as_mut() {
            let via: Vec<String> = v
                .aperte
                .keys()
                .filter(|id| !tenuti.contains(*id))
                .cloned()
                .collect();
            for id in via {
                if let Some(ev) = v.aperte.remove(&id) {
                    interrotte.push(ev);
                }
            }
        }
        let now = now_ms();
        for ev in interrotte.iter_mut() {
            ev.interrotto = true;
            if ev.ts_normalized_ms.is_none() {
                ev.ts_normalized_ms = Some(now);
                ev.duration_s = Some(durata_s(ev.ts_activated_ms, now));
            }
        }
        self.registra(interrotte).await;

        let mut states = self.states.write().await;
        let mut by_tag = self.by_tag.write().await;
        let mut by_inhibit_tag = self.by_inhibit_tag.write().await;
        let mut timers = self.timers.write().await;
        let mut shelved = self.shelved.write().await;
        let mut open_events = self.open_events.write().await;
        states.clear();
        by_tag.clear();
        by_inhibit_tag.clear();
        timers.clear();
        shelved.clear();
        open_events.clear();
        self.inhibit_values.write().await.clear();
        match vecchi.as_mut() {
            // Stesso progetto: il giornale in memoria resta (è la sua storia).
            Some(v) => *self.journal.write().await = std::mem::take(&mut v.giornale),
            None => self.journal.write().await.clear(),
        }
        for def in defs {
            by_tag
                .entry(def.tag.clone())
                .or_default()
                .push(def.id.clone());
            if let Some(itag) = &def.inhibit_tag {
                by_inhibit_tag
                    .entry(itag.clone())
                    .or_default()
                    .push(def.id.clone());
            }
            let ripreso = tenuti
                .contains(&def.id)
                .then_some(vecchi.as_mut())
                .flatten();
            match ripreso {
                Some(v) => {
                    let id = def.id.clone();
                    if let Some(st) = v.stati.remove(&id) {
                        states.insert(id.clone(), st);
                    }
                    timers.insert(id.clone(), v.timer.remove(&id).unwrap_or_default());
                    if let Some(sh) = v.sospesi.remove(&id) {
                        shelved.insert(id.clone(), sh);
                    }
                    if let Some(ev) = v.aperte.remove(&id) {
                        open_events.insert(id, ev);
                    }
                }
                None => {
                    timers.insert(def.id.clone(), AlarmTimer::default());
                    states.insert(def.id.clone(), AlarmState::from_def(def));
                }
            }
        }
        drop((states, by_tag, by_inhibit_tag, timers, shelved, open_events));
        *self.progetto.write().await = progetto;
    }

    /// The project folder moved (a rename, also the one a deploy does before
    /// it replaces the files): the state kept by `chiudi`, and the open
    /// project, follow it (30-11-2026). Before this, the deploy of 30-11 on
    /// the TC620 renamed `CasaDomotica (TC620_Verticale)` to `CasaDomotica`
    /// between the close and the reopen, `carica` did not find the memory, and
    /// an alarm active for weeks sent a new Critical notification.
    pub async fn project_moved(&self, old: &std::path::Path, new: &std::path::Path) {
        if let Some(m) = self.memoria.write().await.as_mut() {
            if m.progetto == old {
                m.progetto = new.to_path_buf();
            }
        }
        let mut open = self.progetto.write().await;
        if open.as_deref() == Some(old) {
            *open = Some(new.to_path_buf());
        }
    }

    /// Resumes the rows the alarm history left open from the previous run of
    /// the runtime (30-11-2026, plan
    /// `docs/plans/2026-11-30-allarmi-che-sopravvivono-al-riavvio.md`;
    /// maintainer's choice: «resumes in silence», as ISA-18.2 asks — no flood
    /// of alarms at start-up).
    ///
    /// The state of the alarms lives in memory: before this, every restart
    /// closed the open rows as interrupted, and the first good value of a
    /// condition still true made the alarm fire again, with a new row and a
    /// new notification. On the TC620 of CasaDomotica: a Critical «pump OFF»
    /// at every restart, with the pump off for weeks.
    ///
    /// A row is resumed when its alarm still exists, is at rest with no open
    /// row (so `carica` did not resume it from memory), and still has the level
    /// of the row (severity and message). The alarm takes the state of the
    /// row: active (acknowledged or not), or back to normal and waiting for
    /// the acknowledgement; same activation time. **Nothing is broadcast**:
    /// the notifications do not see a new activation. The first good value
    /// decides as usual: still true, nothing changes; false, the normal return.
    ///
    /// Returns the (alarm id, activation time) of the resumed rows.
    pub async fn resume_from_journal(&self, rows: Vec<AlarmEvent>) -> Vec<(String, u64)> {
        let mut states = self.states.write().await;
        let mut open = self.open_events.write().await;
        let mut resumed = Vec::new();
        for ev in rows {
            let Some(s) = states.get_mut(&ev.alarm_id) else {
                continue;
            };
            if s.isa_state != IsaState::Normal || open.contains_key(&ev.alarm_id) {
                continue;
            }
            let Some((idx, level)) = s
                .def
                .livelli()
                .into_iter()
                .enumerate()
                .find(|(_, l)| l.severity == ev.severity && l.message == ev.alarm_message)
            else {
                continue;
            };
            s.isa_state = match (ev.ts_normalized_ms, ev.ts_acked_ms) {
                (None, None) => IsaState::ActiveUnacked,
                (None, Some(_)) => IsaState::ActiveAcked,
                (Some(_), None) => IsaState::NormalUnacked,
                (Some(_), Some(_)) => continue,
            };
            s.activated_at_ms = Some(ev.ts_activated_ms);
            s.ack_at_ms = ev.ts_acked_ms;
            s.normalized_at_ms = ev.ts_normalized_ms;
            s.severity = level.severity;
            s.message = level.message;
            s.level = Some(idx);
            s.sync_compat();
            resumed.push((ev.alarm_id.clone(), ev.ts_activated_ms));
            open.insert(ev.alarm_id.clone(), ev);
        }
        resumed
    }

    /// Lo stato vivo, tolto dalle mappe (che `carica` riempie subito dopo).
    async fn stato_vivo(&self) -> MemoriaAllarmi {
        MemoriaAllarmi {
            progetto: self.progetto.read().await.clone().unwrap_or_default(),
            stati: std::mem::take(&mut *self.states.write().await),
            sospesi: std::mem::take(&mut *self.shelved.write().await),
            aperte: std::mem::take(&mut *self.open_events.write().await),
            timer: std::mem::take(&mut *self.timers.write().await),
            giornale: std::mem::take(&mut *self.journal.write().await),
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<AlarmState> {
        self.tx.subscribe()
    }

    pub async fn snapshot(&self) -> Vec<AlarmState> {
        let mut v: Vec<AlarmState> = self.states.read().await.values().cloned().collect();
        v.sort_by(|a, b| a.def.id.cmp(&b.def.id));
        v
    }

    /// Gli scatti con la riga di storico ancora aperta (id, istante di
    /// scatto): dopo una ricarica sono quelli ripresi dal giro prima, e chi
    /// chiude le righe rimaste aperte non li deve toccare.
    pub async fn eventi_aperti(&self) -> Vec<(String, u64)> {
        self.open_events
            .read()
            .await
            .values()
            .map(|ev| (ev.alarm_id.clone(), ev.ts_activated_ms))
            .collect()
    }

    pub async fn journal_snapshot(&self, limit: usize) -> Vec<AlarmEvent> {
        self.journal_filtrato(None, None, None, limit).await
    }

    /// Lo storico in memoria con gli stessi filtri della query SQLite
    /// (`alarm_id`, attivazione fra `from_ms` e `to_ms`), dal più recente. Il
    /// ripiego di `/api/alarms/history` prima ignorava i filtri.
    pub async fn journal_filtrato(
        &self,
        alarm_id: Option<&str>,
        from_ms: Option<u64>,
        to_ms: Option<u64>,
        limit: usize,
    ) -> Vec<AlarmEvent> {
        let j = self.journal.read().await;
        let mut v: Vec<AlarmEvent> = j
            .iter()
            .filter(|e| alarm_id.is_none_or(|a| e.alarm_id == a))
            .filter(|e| from_ms.is_none_or(|f| e.ts_activated_ms >= f))
            .filter(|e| to_ms.is_none_or(|t| e.ts_activated_ms <= t))
            .cloned()
            .collect();
        v.sort_by(|a, b| b.ts_activated_ms.cmp(&a.ts_activated_ms));
        v.truncate(limit);
        v
    }

    /// Scrive le righe toccate: al callback (SQLite) e al giornale in memoria,
    /// sostituendo la riga con la stessa chiave o aggiungendola. Fuori dai lock
    /// degli stati, come prima.
    async fn registra(&self, righe: Vec<AlarmEvent>) {
        if righe.is_empty() {
            return;
        }
        let cb = self.journal_cb.read().await;
        let mut journal = self.journal.write().await;
        for ev in righe {
            if let Some(f) = cb.as_ref() {
                f(ev.clone());
            }
            match journal
                .iter()
                .rposition(|e| e.alarm_id == ev.alarm_id && e.ts_activated_ms == ev.ts_activated_ms)
            {
                Some(i) => journal[i] = ev,
                None => {
                    journal.push(ev);
                    if journal.len() > RIGHE_IN_MEMORIA {
                        journal.remove(0);
                    }
                }
            }
        }
    }

    pub async fn evaluate(&self, tag_id: &str, tag_state: &TagState) {
        // **Un dato inattendibile non decide niente.**
        //
        // Fino al 16-09-2026 qui si guardava solo `tag_state.value`, e la
        // qualità non veniva consultata mai — `quality` compariva in questo
        // file soltanto dentro i test. Intanto un plugin che perdeva la
        // sorgente scriveva `Float(0.0)` con qualità `Bad` per dire «non so
        // più»: un valore inventato da noi, che qui veniva creduto.
        //
        // Effetto misurato su un impianto vero: un allarme «potenza sotto
        // 0.1 W» scattava a **ogni riconnessione fallita** e mandava la
        // notifica Telegram — anche con la pompa che girava, anche alle tre di
        // notte quando il broker si riavviava. Il maintainer lo vedeva a ogni
        // accensione del pannello e a ogni apertura dell'IDE.
        //
        // Né scatta né rientra: l'allarme **resta com'è**. Un allarme attivo non
        // si spegne perché è caduta la sorgente — sarebbe il verso pericoloso
        // dello stesso errore, e metterebbe a tacere una cosa che sta ancora
        // suonando.
        if tag_state.quality != TagQuality::Good {
            return;
        }
        let now = now_ms();

        // Auto-expire shelved entries.
        {
            self.shelved
                .write()
                .await
                .retain(|_, sh| sh.until_ms == 0 || sh.until_ms > now);
        }
        let shelved_ids: HashSet<String> = self.shelved.read().await.keys().cloned().collect();

        // Collect affected alarm IDs.
        // use_cached=true → re-evaluate using alarm's last_value (inhibit-tag path)
        // use_cached=false → evaluate using tag_state.value (primary-tag path)
        let inhibit_ids: Vec<String> = self
            .by_inhibit_tag
            .read()
            .await
            .get(tag_id)
            .cloned()
            .unwrap_or_default();
        let primary_ids: Vec<String> = self
            .by_tag
            .read()
            .await
            .get(tag_id)
            .cloned()
            .unwrap_or_default();

        if inhibit_ids.is_empty() && primary_ids.is_empty() {
            return;
        }

        // Update inhibit cache before taking other write locks.
        if !inhibit_ids.is_empty() {
            self.inhibit_values
                .write()
                .await
                .insert(tag_id.to_string(), tag_state.value.clone());
        }

        // Snapshot inhibit values for use inside the lock.
        let inhibit_values: HashMap<TagId, TagValue> = self.inhibit_values.read().await.clone();

        let mut to_emit: Vec<AlarmState> = Vec::new();
        let mut completed_events: Vec<AlarmEvent> = Vec::new();

        {
            let mut states = self.states.write().await;
            let mut timers = self.timers.write().await;
            let mut open_events = self.open_events.write().await;

            // Inhibit-tag path: re-evaluate using each alarm's cached last_value.
            for id in &inhibit_ids {
                if shelved_ids.contains(id) {
                    continue;
                }
                let cached_val = match states.get(id).and_then(|s| s.last_value.clone()) {
                    Some(v) => v,
                    None => continue, // alarm never evaluated — nothing to re-check
                };
                eval_one(
                    id,
                    &cached_val,
                    now,
                    false, /* don't update last_value */
                    &mut states,
                    &mut timers,
                    &mut open_events,
                    &inhibit_values,
                    &shelved_ids,
                    &mut to_emit,
                    &mut completed_events,
                );
            }

            // Primary-tag path.
            for id in &primary_ids {
                if shelved_ids.contains(id) {
                    continue;
                }
                eval_one(
                    id,
                    &tag_state.value,
                    now,
                    true,
                    &mut states,
                    &mut timers,
                    &mut open_events,
                    &inhibit_values,
                    &shelved_ids,
                    &mut to_emit,
                    &mut completed_events,
                );
            }
        }

        // Le righe toccate, fuori dal lock degli stati.
        self.registra(completed_events).await;
        for st in to_emit {
            let _ = self.tx.send(st);
        }
    }

    /// I ritardi che scadono senza che il tag cambi (08-11-2026). `evaluate`
    /// gira solo quando arriva un valore: un `on_delay_s` di 60 s su un tag che
    /// diventa falso **una volta** e poi tace — il tag di disponibilità di una
    /// presa staccata, scritto solo ai cambi — non scattava mai, perché nessuno
    /// lo ricontrollava al sessantesimo secondo. Trovato collaudando la presa
    /// del laboratorio su CasaDomotica: falsa da dieci minuti, nessun allarme.
    ///
    /// Si chiama a intervalli (ogni secondo dal runtime) e rivaluta **solo** gli
    /// allarmi con un ritardo in corso, col loro ultimo valore, come il ramo
    /// dell'inibizione: niente valore nuovo, niente `last_value` da aggiornare.
    pub async fn scadenze(&self) {
        let pendenti: Vec<String> = {
            let timers = self.timers.read().await;
            timers
                .iter()
                .filter(|(_, t)| {
                    t.condition_true_since_ms.is_some() || t.condition_false_since_ms.is_some()
                })
                .map(|(id, _)| id.clone())
                .collect()
        };
        if pendenti.is_empty() {
            return;
        }
        let now = now_ms();
        let shelved_ids: HashSet<String> = self.shelved.read().await.keys().cloned().collect();
        let inhibit_values: HashMap<TagId, TagValue> = self.inhibit_values.read().await.clone();
        let mut to_emit: Vec<AlarmState> = Vec::new();
        let mut completed_events: Vec<AlarmEvent> = Vec::new();
        {
            let mut states = self.states.write().await;
            let mut timers = self.timers.write().await;
            let mut open_events = self.open_events.write().await;
            for id in &pendenti {
                if shelved_ids.contains(id) {
                    continue;
                }
                let Some(valore) = states.get(id).and_then(|s| s.last_value.clone()) else {
                    continue;
                };
                eval_one(
                    id,
                    &valore,
                    now,
                    false,
                    &mut states,
                    &mut timers,
                    &mut open_events,
                    &inhibit_values,
                    &shelved_ids,
                    &mut to_emit,
                    &mut completed_events,
                );
            }
        }
        self.registra(completed_events).await;
        for st in to_emit {
            let _ = self.tx.send(st);
        }
    }

    pub async fn ack(&self, id: &str, by: Option<String>) -> bool {
        let mut states = self.states.write().await;
        let Some(s) = states.get_mut(id) else {
            return false;
        };

        let transition = match s.isa_state {
            IsaState::ActiveUnacked => Some(IsaState::ActiveAcked),
            IsaState::NormalUnacked => Some(IsaState::Normal),
            _ => None,
        };
        let Some(next) = transition else { return true };

        let now = now_ms();
        s.isa_state = next;
        s.ack_at_ms = Some(now);
        s.sync_compat();

        let mut open_events = self.open_events.write().await;
        let mut completed_events: Vec<AlarmEvent> = Vec::new();

        if let Some(ev) = open_events.get_mut(id) {
            ev.ts_acked_ms = Some(now);
            ev.acked_by = by.clone();
            completed_events.push(ev.clone());
            // Rientrato e confermato: il giro è finito, la riga esce dalla
            // memoria (resta nello storico). La durata l'ha già fissata il
            // rientro: prima qui si contava fino alla conferma.
            if next == IsaState::Normal {
                open_events.remove(id);
            }
        }

        let snap = s.clone();
        drop(states);
        drop(open_events);

        self.registra(completed_events).await;

        let _ = self.tx.send(snap);
        true
    }

    pub async fn shelve(
        &self,
        id: &str,
        reason: String,
        duration_ms: u64,
        shelved_by: String,
    ) -> bool {
        if !self.states.read().await.contains_key(id) {
            return false;
        }
        let now = now_ms();
        let until_ms = if duration_ms == 0 {
            0
        } else {
            now + duration_ms
        };
        self.shelved.write().await.insert(
            id.to_string(),
            ShelvedAlarm {
                alarm_id: id.to_string(),
                reason,
                until_ms,
                shelved_by,
                shelved_at_ms: now,
            },
        );
        true
    }

    pub async fn unshelve(&self, id: &str) {
        self.shelved.write().await.remove(id);
    }

    pub async fn shelved_snapshot(&self) -> Vec<ShelvedAlarm> {
        let now = now_ms();
        self.shelved
            .read()
            .await
            .values()
            .filter(|sh| sh.until_ms == 0 || sh.until_ms > now)
            .cloned()
            .collect()
    }
}

// ── Core evaluation helper (sync — called inside async lock blocks) ────────────

#[allow(clippy::too_many_arguments)]
fn eval_one(
    id: &str,
    tag_value: &TagValue,
    now: u64,
    update_last_val: bool,
    states: &mut HashMap<String, AlarmState>,
    timers: &mut HashMap<String, AlarmTimer>,
    open_events: &mut HashMap<String, AlarmEvent>,
    inhibit_values: &HashMap<TagId, TagValue>,
    shelved_ids: &HashSet<String>,
    to_emit: &mut Vec<AlarmState>,
    completed_events: &mut Vec<AlarmEvent>,
) {
    if shelved_ids.contains(id) {
        return;
    }
    let Some(s) = states.get_mut(id) else { return };

    // Cache last_value before inhibit check so inhibit-clear re-evaluation has
    // a value to work with even if the alarm was suppressed during this call.
    if update_last_val {
        s.last_value = Some(tag_value.clone());
    }

    // ── Inhibit check ──────────────────────────────────────────────────────────
    if let Some(itag) = &s.def.inhibit_tag.clone() {
        if let Some(ival) = inhibit_values.get(itag) {
            let inhibited = s
                .def
                .inhibit_condition
                .as_ref()
                .map(|cond| cond.evaluate(ival))
                .unwrap_or_else(|| matches!(ival, TagValue::Bool(true)));
            if inhibited {
                return;
            }
        }
    }

    // ── Quale livello sta scattando ────────────────────────────────────────────
    // La severità più alta fra le condizioni vere (23-09-2026). L'allarme è uno
    // solo: i livelli sono le sue soglie, non tre allarmi diversi.
    let vincente = s.def.livello_vincente(tag_value);
    let raw_fired = vincente.is_some();

    // ── Apply on_delay / off_delay ─────────────────────────────────────────────
    let timer = timers.entry(id.to_string()).or_default();
    let fired = if raw_fired {
        // Condition is currently true.
        timer.condition_false_since_ms = None;
        if let Some(delay_s) = s.def.on_delay_s.filter(|&d| d > 0.0) {
            let delay_ms = (delay_s * 1000.0) as u64;
            if timer.condition_true_since_ms.is_none() {
                timer.condition_true_since_ms = Some(now);
            }
            now >= timer.condition_true_since_ms.unwrap() + delay_ms
        } else {
            timer.condition_true_since_ms = None;
            true
        }
    } else {
        // Condition is currently false.
        timer.condition_true_since_ms = None;
        if let Some(delay_s) = s.def.off_delay_s.filter(|&d| d > 0.0) {
            let delay_ms = (delay_s * 1000.0) as u64;
            if timer.condition_false_since_ms.is_none() {
                timer.condition_false_since_ms = Some(now);
            }
            // Still within off-delay → keep alarm active.
            now < timer.condition_false_since_ms.unwrap() + delay_ms
        } else {
            timer.condition_false_since_ms = None;
            false
        }
    };

    let dead_band = s.def.dead_band.unwrap_or(0.0);
    let prev = s.isa_state;
    // Con più livelli «rientrato» vuol dire **nessuno** più vero, isteresi
    // compresa: basta una soglia ancora superata e l'allarme resta.
    let tutti_rientrati = s.def.livelli().iter().all(|l| {
        l.condition
            .evaluate_clear(tag_value, l.dead_band.unwrap_or(dead_band))
    });

    // Il peggioramento su un allarme già confermato lo rimette da confermare
    // (decisione del maintainer, 23-09-2026): chi ha messo a tacere un Warning
    // deve accorgersi di essere finito in Critical. Un miglioramento no: il
    // livello scende e la conferma resta valida.
    if let Some((idx, liv)) = &vincente {
        if fired && liv.severity > s.severity && s.isa_state != IsaState::Normal {
            let era_confermato = s.isa_state == IsaState::ActiveAcked;
            if era_confermato {
                s.isa_state = IsaState::ActiveUnacked;
                s.ack_at_ms = None;
            }
            // La riga tiene il livello **più grave raggiunto** (decisione del
            // maintainer, 25-09-2026), e perde la conferma come il pannello.
            if let Some(ev) = open_events.get_mut(id) {
                if liv.severity > ev.severity {
                    ev.severity = liv.severity;
                    ev.alarm_message = liv.message.clone();
                }
                if era_confermato {
                    ev.ts_acked_ms = None;
                    ev.acked_by = None;
                }
                completed_events.push(ev.clone());
            }
            s.severity = liv.severity;
            s.message = liv.message.clone();
            s.level = Some(*idx);
            s.sync_compat();
            to_emit.push(s.clone());
        } else if fired {
            s.severity = liv.severity;
            s.message = liv.message.clone();
            s.level = Some(*idx);
        }
    }

    match (prev, fired) {
        // Normal → ActiveUnacked
        (IsaState::Normal, true) => {
            s.isa_state = IsaState::ActiveUnacked;
            s.activated_at_ms = Some(now);
            s.ack_at_ms = None;
            s.normalized_at_ms = None;
            // La riga nasce **qui**, allo scatto — come la notifica. Messaggio
            // e severità sono quelli del livello vincente (`s`, aggiornato
            // sopra): `s.def` negli allarmi a livelli li ha vuoti, e fino al
            // 25-09-2026 ogni riga usciva con messaggio vuoto e «Warning».
            let ev = AlarmEvent {
                alarm_id: id.to_string(),
                alarm_message: s.message.clone(),
                severity: s.severity,
                ts_activated_ms: now,
                ts_acked_ms: None,
                ts_normalized_ms: None,
                duration_s: None,
                acked_by: None,
                interrotto: false,
            };
            completed_events.push(ev.clone());
            open_events.insert(id.to_string(), ev);
            s.sync_compat();
            to_emit.push(s.clone());
        }
        // NormalUnacked → ActiveUnacked (re-activate before ack)
        (IsaState::NormalUnacked, true) => {
            s.isa_state = IsaState::ActiveUnacked;
            s.activated_at_ms = Some(now);
            // Stesso scatto, non ancora confermato: la riga torna attiva.
            if let Some(ev) = open_events.get_mut(id) {
                ev.ts_normalized_ms = None;
                ev.duration_s = None;
                completed_events.push(ev.clone());
            }
            s.sync_compat();
            to_emit.push(s.clone());
        }
        // ActiveUnacked cleared → NormalUnacked
        (IsaState::ActiveUnacked, false) => {
            let cleared = tutti_rientrati;
            if cleared {
                s.isa_state = IsaState::NormalUnacked;
                s.normalized_at_ms = Some(now);
                // Il caso che prima si perdeva: rientra senza conferma. La
                // riga registra il rientro e resta in attesa della conferma.
                if let Some(ev) = open_events.get_mut(id) {
                    ev.ts_normalized_ms = Some(now);
                    ev.duration_s = Some(durata_s(ev.ts_activated_ms, now));
                    completed_events.push(ev.clone());
                }
                s.sync_compat();
                to_emit.push(s.clone());
            }
        }
        // ActiveAcked cleared → Normal
        (IsaState::ActiveAcked, false) => {
            let cleared = tutti_rientrati;
            if cleared {
                s.isa_state = IsaState::Normal;
                s.normalized_at_ms = Some(now);
                if let Some(mut ev) = open_events.remove(id) {
                    ev.ts_normalized_ms = Some(now);
                    ev.duration_s = Some(durata_s(ev.ts_activated_ms, now));
                    completed_events.push(ev);
                }
                s.sync_compat();
                to_emit.push(s.clone());
            }
        }
        _ => {}
    }
}

/// Secondi fra due istanti in millisecondi (zero se l'orologio è tornato
/// indietro, invece di un panico per sottrazione).
fn durata_s(da_ms: u64, a_ms: u64) -> f64 {
    a_ms.saturating_sub(da_ms) as f64 / 1000.0
}

/// Adesso, in millisecondi dall'epoca Unix.
///
/// Vive qui perché è il minimo comune di tutto il workspace: fino al
/// 2026-09-09 la stessa funzione era scritta **nove volte** in sette crate
/// (con due nomi diversi). Un orologio solo è anche l'unico modo di poterlo
/// un giorno sostituire — per i test, o per un tempo monotono — in un punto.
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tag::TagQuality;

    /// Un allarme a un livello solo, nel formato nuovo. I test che c'erano
    /// prima descrivono la stessa cosa: una soglia, una severità.
    fn def(id: &str, tag: &str, cond: AlarmCondition) -> AlarmDef {
        livelli(
            id,
            tag,
            vec![AlarmLevel {
                condition: cond,
                severity: AlarmSeverity::Warning,
                message: format!("{id} fired"),
                dead_band: None,
            }],
        )
    }

    /// Un allarme con i livelli che gli si danno.
    fn livelli(id: &str, tag: &str, levels: Vec<AlarmLevel>) -> AlarmDef {
        AlarmDef {
            id: id.into(),
            tag: tag.into(),
            levels,
            condition: None,
            message: String::new(),
            severity: AlarmSeverity::Warning,
            notify_url: None,
            dead_band: None,
            on_delay_s: None,
            off_delay_s: None,
            inhibit_tag: None,
            inhibit_condition: None,
            notify_email: None,
            email_mode: None,
            escalate_after_s: None,
            escalate_to: None,
            telegram_mode: None,
            telegram_chat_ids: None,
        }
    }

    fn ts(value: TagValue) -> TagState {
        TagState {
            value,
            quality: TagQuality::Good,
            timestamp_ms: 0,
        }
    }

    // ── lo stato sopravvive a ricarica e deploy (26-09-2026) ───────────────

    fn soglia() -> AlarmDef {
        def("t", "tag", AlarmCondition::Above { threshold: 80.0 })
    }
    fn dir(n: &str) -> Option<std::path::PathBuf> {
        Some(std::path::PathBuf::from(format!("/progetti/{n}")))
    }
    /// Un allarme attivo e riconosciuto, nel progetto `a`.
    async fn attivo_riconosciuto() -> AlarmDb {
        let db = AlarmDb::new(64);
        db.carica(vec![soglia()], dir("a")).await;
        db.evaluate("tag", &ts(TagValue::Float(90.0))).await;
        assert!(db.ack("t", Some("op".into())).await);
        db
    }

    #[tokio::test]
    async fn ricaricare_lo_stesso_progetto_non_fa_riscattare() {
        let db = attivo_riconosciuto().await;
        let mut rx = db.subscribe();
        db.load(vec![soglia()]).await; // salvataggio della scheda Allarmi
        db.evaluate("tag", &ts(TagValue::Float(91.0))).await;
        let st = &db.snapshot().await[0];
        assert!(st.active && st.acknowledged, "resta attivo e riconosciuto");
        assert!(
            rx.try_recv().is_err(),
            "nessuna transizione: nessuna notifica"
        );
        assert!(
            db.journal_snapshot(10).await.iter().all(|e| !e.interrotto),
            "nessuna riga interrotta"
        );
    }

    /// The open row of the pump alarm, as the history left it.
    fn open_row(id: &str, message: &str, acked: Option<u64>) -> AlarmEvent {
        AlarmEvent {
            alarm_id: id.into(),
            alarm_message: message.into(),
            severity: AlarmSeverity::Warning,
            ts_activated_ms: 1_000,
            ts_acked_ms: acked,
            ts_normalized_ms: None,
            duration_s: None,
            acked_by: acked.map(|_| "op".into()),
            interrotto: false,
        }
    }

    /// 30-11-2026, the Sandokan pump of CasaDomotica: after a restart the
    /// alarm resumes its row in silence; the first value still true sends
    /// nothing, the first false one is the normal return.
    #[tokio::test]
    async fn a_restart_resumes_the_open_row_in_silence() {
        let db = AlarmDb::new(64);
        db.carica(vec![soglia()], dir("a")).await;
        let mut rx = db.subscribe();
        let resumed = db
            .resume_from_journal(vec![open_row("t", "t fired", None)])
            .await;
        assert_eq!(resumed, vec![("t".to_string(), 1_000)]);
        assert_eq!(db.eventi_aperti().await, vec![("t".to_string(), 1_000)]);
        let st = &db.snapshot().await[0];
        assert!(st.active && !st.acknowledged);
        assert_eq!(st.activated_at_ms, Some(1_000));
        assert!(rx.try_recv().is_err(), "resuming broadcasts nothing");

        db.evaluate("tag", &ts(TagValue::Float(90.0))).await;
        assert!(rx.try_recv().is_err(), "still true: no new activation");
        assert_eq!(db.snapshot().await[0].activated_at_ms, Some(1_000));

        db.evaluate("tag", &ts(TagValue::Float(10.0))).await;
        let back = rx.try_recv().expect("the return to normal is broadcast");
        assert_eq!(back.isa_state, IsaState::NormalUnacked);
    }

    /// An acknowledged row stays acknowledged; a row whose level is no longer
    /// in the definition, or of an alarm that no longer exists, is not
    /// resumed; an alarm already resumed from memory keeps that state.
    #[tokio::test]
    async fn what_resumes_and_what_does_not() {
        let db = AlarmDb::new(64);
        db.carica(vec![soglia()], dir("a")).await;
        db.resume_from_journal(vec![open_row("t", "t fired", Some(2_000))])
            .await;
        let st = &db.snapshot().await[0];
        assert!(st.active && st.acknowledged);
        assert_eq!(st.ack_at_ms, Some(2_000));

        let db = AlarmDb::new(64);
        db.carica(vec![soglia()], dir("a")).await;
        let resumed = db
            .resume_from_journal(vec![
                open_row("t", "an old message", None),
                open_row("gone", "gone fired", None),
            ])
            .await;
        assert!(resumed.is_empty());
        assert!(!db.snapshot().await[0].active);

        let db = attivo_riconosciuto().await;
        let before = db.snapshot().await[0].activated_at_ms;
        db.resume_from_journal(vec![open_row("t", "t fired", None)])
            .await;
        assert_eq!(db.snapshot().await[0].activated_at_ms, before);
    }

    /// The deploy of 30-11 renamed the folder between close and reopen: the
    /// state follows the folder.
    #[tokio::test]
    async fn the_state_follows_a_renamed_folder() {
        let db = attivo_riconosciuto().await;
        let mut rx = db.subscribe();
        db.chiudi().await;
        db.project_moved(
            std::path::Path::new("/progetti/a"),
            std::path::Path::new("/progetti/b"),
        )
        .await;
        db.carica(vec![soglia()], dir("b")).await;
        let st = &db.snapshot().await[0];
        assert!(st.active && st.acknowledged, "the state is resumed");
        db.evaluate("tag", &ts(TagValue::Float(91.0))).await;
        assert!(rx.try_recv().is_err(), "no new activation");

        // Renaming the open project: a later reload keeps the state too.
        let db = attivo_riconosciuto().await;
        db.project_moved(
            std::path::Path::new("/progetti/a"),
            std::path::Path::new("/progetti/c"),
        )
        .await;
        db.carica(vec![soglia()], dir("c")).await;
        assert!(db.snapshot().await[0].active);
    }

    #[tokio::test]
    async fn un_deploy_chiudi_e_riapri_riprende_lo_stato() {
        let db = attivo_riconosciuto().await;
        db.shelve("t", "manutenzione".into(), 3_600_000, "op".into())
            .await;
        db.chiudi().await;
        db.chiudi().await; // la seconda chiusura non cancella la memoria
        db.carica(vec![soglia()], dir("a")).await;
        let st = &db.snapshot().await[0];
        assert!(st.active && st.acknowledged);
        assert_eq!(db.shelved_snapshot().await.len(), 1, "la sospensione resta");
    }

    #[tokio::test]
    async fn un_altro_progetto_o_un_allarme_cambiato_ripartono_da_zero() {
        let db = attivo_riconosciuto().await;
        // Le righe vanno al callback (SQLite): il giornale in memoria di «b»
        // giustamente non ha quelle di «a».
        let scritte = Arc::new(std::sync::Mutex::new(Vec::<AlarmEvent>::new()));
        let s2 = scritte.clone();
        db.set_journal_callback(move |ev| s2.lock().unwrap().push(ev))
            .await;
        db.chiudi().await;
        db.carica(vec![soglia()], dir("b")).await;
        assert!(
            !db.snapshot().await[0].active,
            "progetto diverso: niente eredità"
        );
        assert!(
            scritte.lock().unwrap().iter().any(|e| e.interrotto),
            "la riga di «a» chiusa come interrotta"
        );

        let db = attivo_riconosciuto().await;
        db.load(vec![def(
            "t",
            "tag",
            AlarmCondition::Above { threshold: 50.0 },
        )])
        .await;
        assert!(
            !db.snapshot().await[0].active,
            "soglia cambiata: si rivaluta da zero"
        );
    }

    #[tokio::test]
    async fn four_state_isa182_cycle() {
        let db = AlarmDb::new(8);
        db.load(vec![def(
            "t",
            "tag",
            AlarmCondition::Above { threshold: 80.0 },
        )])
        .await;

        db.evaluate("tag", &ts(TagValue::Float(90.0))).await;
        let snap = db.snapshot().await;
        assert_eq!(snap[0].isa_state, IsaState::ActiveUnacked);
        assert!(snap[0].active);
        assert!(!snap[0].acknowledged);

        db.ack("t", None).await;
        let snap = db.snapshot().await;
        assert_eq!(snap[0].isa_state, IsaState::ActiveAcked);

        db.evaluate("tag", &ts(TagValue::Float(70.0))).await;
        let snap = db.snapshot().await;
        assert_eq!(snap[0].isa_state, IsaState::Normal);

        let events = db.journal_snapshot(10).await;
        assert_eq!(events.len(), 1);
        assert!(events[0].ts_acked_ms.is_some());
        assert!(events[0].ts_normalized_ms.is_some());
    }

    #[tokio::test]
    async fn normalize_before_ack_gives_normal_unacked() {
        let db = AlarmDb::new(8);
        db.load(vec![def(
            "t",
            "tag",
            AlarmCondition::Above { threshold: 80.0 },
        )])
        .await;

        db.evaluate("tag", &ts(TagValue::Float(90.0))).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::ActiveUnacked);

        db.evaluate("tag", &ts(TagValue::Float(70.0))).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::NormalUnacked);

        db.ack("t", None).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::Normal);
        assert_eq!(db.journal_snapshot(10).await.len(), 1);
    }

    #[tokio::test]
    async fn dead_band_prevents_premature_clear() {
        let db = AlarmDb::new(8);
        let mut alarm = def("t", "tag", AlarmCondition::Above { threshold: 80.0 });
        alarm.dead_band = Some(2.0);
        db.load(vec![alarm]).await;
        db.ack("t", None).await;

        db.evaluate("tag", &ts(TagValue::Float(85.0))).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::ActiveUnacked);

        db.evaluate("tag", &ts(TagValue::Float(79.5))).await;
        assert_eq!(
            db.snapshot().await[0].isa_state,
            IsaState::ActiveUnacked,
            "above dead_band floor 78"
        );

        db.evaluate("tag", &ts(TagValue::Float(77.0))).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::NormalUnacked);
    }

    #[tokio::test]
    async fn bool_condition_cycle() {
        let db = AlarmDb::new(8);
        db.load(vec![def("f", "pump.fault", AlarmCondition::BoolTrue)])
            .await;
        db.evaluate("pump.fault", &ts(TagValue::Bool(true))).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::ActiveUnacked);
        db.evaluate("pump.fault", &ts(TagValue::Bool(false))).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::NormalUnacked);
    }

    #[tokio::test]
    async fn and_condition_fires_only_when_all_true() {
        let db = AlarmDb::new(8);
        // Fires when 10 < value < 100 (range alarm)
        db.load(vec![def(
            "r",
            "sensor",
            AlarmCondition::And {
                conditions: vec![
                    AlarmCondition::Above { threshold: 10.0 },
                    AlarmCondition::Below { threshold: 100.0 },
                ],
            },
        )])
        .await;

        // Below lower bound → Normal
        db.evaluate("sensor", &ts(TagValue::Float(5.0))).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::Normal);

        // In range → Active
        db.evaluate("sensor", &ts(TagValue::Float(50.0))).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::ActiveUnacked);

        // Above upper bound → clears (And clears when ANY child clears)
        db.evaluate("sensor", &ts(TagValue::Float(200.0))).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::NormalUnacked);
    }

    #[tokio::test]
    async fn or_condition_fires_when_any_true() {
        let db = AlarmDb::new(8);
        // Out-of-range: fires when < 10 OR > 100
        db.load(vec![def(
            "r",
            "sensor",
            AlarmCondition::Or {
                conditions: vec![
                    AlarmCondition::Below { threshold: 10.0 },
                    AlarmCondition::Above { threshold: 100.0 },
                ],
            },
        )])
        .await;

        db.evaluate("sensor", &ts(TagValue::Float(50.0))).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::Normal);

        db.evaluate("sensor", &ts(TagValue::Float(5.0))).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::ActiveUnacked);

        db.evaluate("sensor", &ts(TagValue::Float(50.0))).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::NormalUnacked);
    }

    #[tokio::test]
    async fn not_condition() {
        let db = AlarmDb::new(8);
        // Fires when pump is NOT running
        db.load(vec![def(
            "p",
            "pump.running",
            AlarmCondition::Not {
                condition: Box::new(AlarmCondition::BoolTrue),
            },
        )])
        .await;

        // Pump off → alarm
        db.evaluate("pump.running", &ts(TagValue::Bool(false)))
            .await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::ActiveUnacked);

        // Pump on → clear
        db.evaluate("pump.running", &ts(TagValue::Bool(true))).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::NormalUnacked);
    }

    /// La presa del laboratorio staccata (08-11-2026): il tag di disponibilità
    /// diventa falso una volta e poi non cambia più. L'allarme con ritardo
    /// deve scattare lo stesso, quando il ritardo scade — e nemmeno un istante
    /// prima.
    #[tokio::test]
    async fn il_ritardo_scade_anche_se_il_tag_tace() {
        let db = AlarmDb::new(8);
        let mut alarm = def("d", "presa.disponibile", AlarmCondition::BoolFalse);
        alarm.on_delay_s = Some(0.05);
        db.load(vec![alarm]).await;
        db.evaluate("presa.disponibile", &ts(TagValue::Bool(false)))
            .await;
        db.scadenze().await;
        assert_eq!(
            db.snapshot().await[0].isa_state,
            IsaState::Normal,
            "ritardo non ancora scaduto"
        );
        tokio::time::sleep(std::time::Duration::from_millis(80)).await;
        db.scadenze().await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::ActiveUnacked);
    }

    #[tokio::test]
    async fn on_delay_delays_activation() {
        let db = AlarmDb::new(8);
        // 60s on_delay — won't fire on first evaluate in test (time doesn't advance)
        let mut alarm = def("t", "temp", AlarmCondition::Above { threshold: 80.0 });
        alarm.on_delay_s = Some(60.0);
        db.load(vec![alarm]).await;

        // Condition true, but delay not elapsed → still Normal
        db.evaluate("temp", &ts(TagValue::Float(90.0))).await;
        assert_eq!(
            db.snapshot().await[0].isa_state,
            IsaState::Normal,
            "on_delay not elapsed"
        );

        // Condition clears → timer resets, still Normal
        db.evaluate("temp", &ts(TagValue::Float(70.0))).await;
        assert_eq!(db.snapshot().await[0].isa_state, IsaState::Normal);
    }

    #[tokio::test]
    async fn inhibit_tag_suppresses_alarm() {
        let db = AlarmDb::new(8);
        let mut alarm = def("t", "temp", AlarmCondition::Above { threshold: 80.0 });
        alarm.inhibit_tag = Some("maintenance".into());
        // inhibit_condition defaults to BoolTrue
        db.load(vec![alarm]).await;

        // Inhibit active → condition fires but alarm stays Normal
        db.evaluate("maintenance", &ts(TagValue::Bool(true))).await;
        db.evaluate("temp", &ts(TagValue::Float(90.0))).await;
        assert_eq!(
            db.snapshot().await[0].isa_state,
            IsaState::Normal,
            "inhibited"
        );

        // Inhibit clears → alarm re-evaluates using cached value, activates
        db.evaluate("maintenance", &ts(TagValue::Bool(false))).await;
        assert_eq!(
            db.snapshot().await[0].isa_state,
            IsaState::ActiveUnacked,
            "inhibit cleared"
        );
    }

    // ── Instradamento Telegram per allarme ────────────────────────────────────

    #[test]
    fn telegram_routing_assente_significa_chat_globali() {
        // I progetti scritti prima di questo campo notificavano tutte le chat.
        // Se l'assenza valesse "non notificare", aggiornare SWS spegnerebbe in
        // silenzio le notifiche di allarmi già in servizio.
        let d = def("a1", "t", AlarmCondition::BoolTrue);
        assert_eq!(d.telegram_routing(), TelegramRouting::GlobalChats);
        // E deve restare assente in YAML, non comparire come `global`.
        let y = serde_yaml::to_string(&d).unwrap();
        assert!(
            !y.contains("telegram_mode"),
            "campo scritto anche se assente:\n{y}"
        );
    }

    #[test]
    fn telegram_routing_off_non_manda_nulla() {
        let mut d = def("a2", "t", AlarmCondition::BoolTrue);
        d.telegram_mode = Some(AlarmTelegramMode::Off);
        // Chat rimaste da una scelta precedente: non devono resuscitare l'invio.
        d.telegram_chat_ids = Some(vec!["123".into()]);
        assert_eq!(d.telegram_routing(), TelegramRouting::Skip);
    }

    #[test]
    fn telegram_routing_chat_specifiche() {
        let mut d = def("a3", "t", AlarmCondition::BoolTrue);
        d.telegram_mode = Some(AlarmTelegramMode::Chats);
        d.telegram_chat_ids = Some(vec!["1".into(), "2".into()]);
        assert_eq!(
            d.telegram_routing(),
            TelegramRouting::Chats(vec!["1".into(), "2".into()])
        );
    }

    #[test]
    fn telegram_routing_chat_specifiche_vuote_non_ricadono_sul_globale() {
        // Impostazione incompleta: l'utente stava restringendo i destinatari.
        // Ricadere sulle chat globali manderebbe l'allarme proprio a tutti.
        let mut d = def("a4", "t", AlarmCondition::BoolTrue);
        d.telegram_mode = Some(AlarmTelegramMode::Chats);
        assert_eq!(d.telegram_routing(), TelegramRouting::Chats(vec![]));
    }

    #[test]
    fn telegram_mode_off_sopravvive_al_giro_su_yaml() {
        // `off` in YAML è un token booleano (YAML 1.1: off/on/no/yes). Se
        // serializzatore e parser non sono d'accordo, l'allarme messo a "non
        // notificare" torna dal disco come errore di parsing — cioè il progetto
        // non si apre più. Il giro completo è l'unica verifica che conta.
        let mut d = def("a6", "t", AlarmCondition::BoolTrue);
        d.telegram_mode = Some(AlarmTelegramMode::Off);
        let y = serde_yaml::to_string(&d).unwrap();
        let back: AlarmDef = serde_yaml::from_str(&y).expect("rilettura di telegram_mode: off");
        assert_eq!(
            back.telegram_routing(),
            TelegramRouting::Skip,
            "YAML prodotto:\n{y}"
        );
    }

    #[test]
    fn telegram_mode_si_deserializza_in_snake_case() {
        let d: AlarmDef = serde_yaml::from_str(
            "id: a5\ntag: t\ncondition:\n  kind: bool_true\nmessage: m\ntelegram_mode: chats\ntelegram_chat_ids: ['-100123']\n",
        ).unwrap();
        assert_eq!(
            d.telegram_routing(),
            TelegramRouting::Chats(vec!["-100123".into()])
        );
    }

    // ── Un allarme, più livelli (23-09-2026) ───────────────────────────────

    fn liv(soglia: f64, sev: AlarmSeverity) -> AlarmLevel {
        AlarmLevel {
            condition: AlarmCondition::Above { threshold: soglia },
            severity: sev,
            message: format!("sopra {soglia}"),
            dead_band: None,
        }
    }

    fn tre_livelli() -> AlarmDef {
        livelli(
            "a1",
            "t",
            vec![
                liv(60.0, AlarmSeverity::Info),
                liv(70.0, AlarmSeverity::Warning),
                liv(80.0, AlarmSeverity::Critical),
            ],
        )
    }

    // ── Lo storico dallo scatto (25-09-2026) ──────────────────────────────────
    //
    // Prima una riga nasceva solo a evento completo, cioè dopo la conferma: un
    // allarme che scattava, notificava e rientrava senza conferma non entrava
    // mai nello storico. Ora la riga nasce allo scatto e si riscrive a ogni
    // transizione, sempre la stessa (chiave `alarm_id` + `ts_activated_ms`).

    /// Il caso del difetto: scatta, rientra, nessuno conferma.
    #[tokio::test]
    async fn la_riga_nasce_allo_scatto_e_resta_anche_senza_conferma() {
        let db = AlarmDb::new(8);
        db.load(vec![tre_livelli()]).await;
        db.evaluate("t", &ts(TagValue::Float(75.0))).await;
        let j = db.journal_snapshot(10).await;
        assert_eq!(j.len(), 1, "la riga c'è già allo scatto");
        assert!(j[0].ts_normalized_ms.is_none() && j[0].ts_acked_ms.is_none());

        db.evaluate("t", &ts(TagValue::Float(5.0))).await;
        let j = db.journal_snapshot(10).await;
        assert_eq!(j.len(), 1, "stessa riga, aggiornata");
        assert!(j[0].ts_normalized_ms.is_some(), "il rientro è scritto");
        assert!(j[0].duration_s.is_some());
        assert!(j[0].ts_acked_ms.is_none(), "e nessuno l'ha confermato");
        assert!(!j[0].interrotto);
    }

    /// Il secondo difetto: sugli allarmi a livelli la riga usciva con
    /// messaggio vuoto e severità Warning, qualunque livello fosse scattato.
    #[tokio::test]
    async fn la_riga_ha_messaggio_e_severita_del_livello() {
        let db = AlarmDb::new(8);
        db.load(vec![tre_livelli()]).await;
        db.evaluate("t", &ts(TagValue::Float(85.0))).await;
        let j = db.journal_snapshot(10).await;
        assert_eq!(j[0].severity, AlarmSeverity::Critical);
        assert_eq!(j[0].alarm_message, "sopra 80");
    }

    /// Stessa riga al livello più grave raggiunto; un peggioramento dopo la
    /// conferma la riporta da confermare, come il pannello.
    #[tokio::test]
    async fn la_riga_tiene_il_livello_piu_grave_e_perde_la_conferma() {
        let db = AlarmDb::new(8);
        db.load(vec![tre_livelli()]).await;
        db.evaluate("t", &ts(TagValue::Float(75.0))).await;
        db.ack("a1", Some("mario".into())).await;
        assert_eq!(
            db.journal_snapshot(10).await[0].acked_by.as_deref(),
            Some("mario")
        );

        db.evaluate("t", &ts(TagValue::Float(85.0))).await;
        let j = db.journal_snapshot(10).await;
        assert_eq!(j.len(), 1);
        assert_eq!(j[0].severity, AlarmSeverity::Critical);
        assert!(j[0].ts_acked_ms.is_none() && j[0].acked_by.is_none());

        // Migliorando, la riga resta al massimo raggiunto.
        db.evaluate("t", &ts(TagValue::Float(65.0))).await;
        let j = db.journal_snapshot(10).await;
        assert_eq!(j[0].severity, AlarmSeverity::Critical);
        assert_eq!(j[0].alarm_message, "sopra 80");
    }

    /// Riscatta prima della conferma: è lo stesso scatto, la riga torna attiva.
    #[tokio::test]
    async fn riscattare_prima_della_conferma_riapre_la_stessa_riga() {
        let db = AlarmDb::new(8);
        db.load(vec![tre_livelli()]).await;
        db.evaluate("t", &ts(TagValue::Float(75.0))).await;
        db.evaluate("t", &ts(TagValue::Float(5.0))).await;
        db.evaluate("t", &ts(TagValue::Float(75.0))).await;
        let j = db.journal_snapshot(10).await;
        assert_eq!(j.len(), 1);
        assert!(j[0].ts_normalized_ms.is_none() && j[0].duration_s.is_none());
    }

    /// Rientrato e confermato, e poi riscatta: è uno scatto nuovo, riga nuova.
    #[tokio::test]
    async fn uno_scatto_nuovo_e_una_riga_nuova() {
        let db = AlarmDb::new(8);
        db.load(vec![tre_livelli()]).await;
        db.evaluate("t", &ts(TagValue::Float(75.0))).await;
        db.evaluate("t", &ts(TagValue::Float(5.0))).await;
        db.ack("a1", None).await;
        std::thread::sleep(std::time::Duration::from_millis(2));
        db.evaluate("t", &ts(TagValue::Float(75.0))).await;
        assert_eq!(db.journal_snapshot(10).await.len(), 2);
    }

    /// Ricaricare gli allarmi (anche una modifica dall'IDE) chiude le righe
    /// aperte come interrotte, e le passa al callback prima di azzerare.
    #[tokio::test]
    async fn ricaricare_chiude_le_righe_aperte_come_interrotte() {
        let db = AlarmDb::new(8);
        db.load(vec![tre_livelli()]).await;
        let viste = Arc::new(std::sync::Mutex::new(Vec::<AlarmEvent>::new()));
        let v2 = viste.clone();
        db.set_journal_callback(move |ev| v2.lock().unwrap().push(ev))
            .await;
        db.evaluate("t", &ts(TagValue::Float(75.0))).await;
        db.load(vec![tre_livelli()]).await;
        let viste = viste.lock().unwrap();
        let ultima = viste.last().unwrap();
        assert!(ultima.interrotto);
        assert!(ultima.ts_normalized_ms.is_some());
        assert_eq!(viste.len(), 2, "scatto, poi chiusura");
    }

    /// Il ripiego in memoria rispetta i filtri che l'API gli passa.
    #[tokio::test]
    async fn il_giornale_in_memoria_filtra_per_allarme() {
        let db = AlarmDb::new(8);
        let mut b = tre_livelli();
        b.id = "b1".into();
        b.tag = "u".into();
        db.load(vec![tre_livelli(), b]).await;
        db.evaluate("t", &ts(TagValue::Float(75.0))).await;
        db.evaluate("u", &ts(TagValue::Float(75.0))).await;
        assert_eq!(
            db.journal_filtrato(Some("b1"), None, None, 10).await.len(),
            1
        );
        assert_eq!(db.journal_snapshot(10).await.len(), 2);
    }

    /// Il caso che ha fatto nascere il modello: con soglie 60/70/80 e il
    /// valore a 85 prima scattavano **tre allarmi distinti**. Ora è un allarme
    /// solo, e vince la severità più alta — non la prima scritta.
    #[test]
    fn vince_la_severita_piu_alta_non_l_ordine() {
        let d = tre_livelli();
        let v = |x: f64| {
            d.livello_vincente(&TagValue::Float(x))
                .map(|(i, l)| (i, l.severity))
        };
        assert_eq!(v(85.0), Some((2, AlarmSeverity::Critical)));
        assert_eq!(v(75.0), Some((1, AlarmSeverity::Warning)));
        assert_eq!(v(65.0), Some((0, AlarmSeverity::Info)));
        assert_eq!(v(10.0), None);
    }

    /// A parità di severità vince **l'ultima dichiarata fra quelle vere**
    /// (decisione del maintainer, 24-09-2026).
    ///
    /// Fino a quel giorno vinceva la prima, e il difetto si è visto sul suo
    /// progetto: due Critical a 70 e a 80: con il valore a 85 compariva
    /// sempre quello a 70, e **il livello a 80 non sarebbe comparso mai, per
    /// nessun valore**. I livelli si scrivono in scala crescente — così li
    /// ordina anche la conversione — quindi l'ultimo vero è la soglia più
    /// alta raggiunta, ed è quello che uno si aspetta di leggere.
    #[test]
    fn a_parita_di_severita_vince_l_ultima() {
        let d = livelli(
            "a1",
            "t",
            vec![
                AlarmLevel {
                    condition: AlarmCondition::Above { threshold: 10.0 },
                    severity: AlarmSeverity::Warning,
                    message: "prima".into(),
                    dead_band: None,
                },
                AlarmLevel {
                    condition: AlarmCondition::Above { threshold: 20.0 },
                    severity: AlarmSeverity::Warning,
                    message: "seconda".into(),
                    dead_band: None,
                },
            ],
        );
        // 50 supera tutte e due le soglie: vince la seconda.
        let (i, l) = d.livello_vincente(&TagValue::Float(50.0)).unwrap();
        assert_eq!((i, l.message.as_str()), (1, "seconda"));
        // 15 supera solo la prima: non c'è parità, e vince l'unica vera.
        let (i, l) = d.livello_vincente(&TagValue::Float(15.0)).unwrap();
        assert_eq!((i, l.message.as_str()), (0, "prima"));
    }

    /// Lo stato porta la severità **in vigore**, non quella della definizione:
    /// è quella che l'elenco mostra e che la notifica usa.
    #[tokio::test]
    async fn lo_stato_dice_la_severita_del_livello_in_vigore() {
        let db = AlarmDb::new(8);
        db.load(vec![tre_livelli()]).await;

        db.evaluate("t", &ts(TagValue::Float(65.0))).await;
        let s = db.snapshot().await;
        assert_eq!(s[0].severity, AlarmSeverity::Info);
        assert!(s[0].active);

        db.evaluate("t", &ts(TagValue::Float(85.0))).await;
        let s = db.snapshot().await;
        assert_eq!(s[0].severity, AlarmSeverity::Critical);
        assert_eq!(s[0].message, "sopra 80");
        // **Un** allarme, non tre: è il punto del modello.
        assert_eq!(s.len(), 1);
    }

    /// Peggiorando, un allarme già confermato torna da confermare: chi ha
    /// messo a tacere un Warning deve accorgersi del Critical.
    #[tokio::test]
    async fn il_peggioramento_rimette_da_confermare() {
        let db = AlarmDb::new(8);
        db.load(vec![tre_livelli()]).await;
        db.evaluate("t", &ts(TagValue::Float(75.0))).await;
        db.ack("a1", Some("mario".into())).await;
        let s = db.snapshot().await;
        assert_eq!(s[0].isa_state, IsaState::ActiveAcked);

        db.evaluate("t", &ts(TagValue::Float(85.0))).await;
        let s = db.snapshot().await;
        assert_eq!(
            s[0].isa_state,
            IsaState::ActiveUnacked,
            "il Critical va confermato di nuovo"
        );
        assert_eq!(s[0].severity, AlarmSeverity::Critical);
    }

    /// Migliorando no: la conferma resta valida, il livello scende.
    #[tokio::test]
    async fn il_miglioramento_non_annulla_la_conferma() {
        let db = AlarmDb::new(8);
        db.load(vec![tre_livelli()]).await;
        db.evaluate("t", &ts(TagValue::Float(85.0))).await;
        db.ack("a1", Some("mario".into())).await;
        db.evaluate("t", &ts(TagValue::Float(65.0))).await;
        let s = db.snapshot().await;
        assert_eq!(s[0].isa_state, IsaState::ActiveAcked);
        assert!(s[0].active, "una soglia più bassa è ancora superata");
    }

    /// L'allarme rientra solo quando **nessun** livello è più vero.
    #[tokio::test]
    async fn rientra_solo_quando_nessuna_soglia_e_superata() {
        let db = AlarmDb::new(8);
        db.load(vec![tre_livelli()]).await;
        db.evaluate("t", &ts(TagValue::Float(85.0))).await;
        db.evaluate("t", &ts(TagValue::Float(65.0))).await;
        assert!(db.snapshot().await[0].active, "sopra 60 è ancora vera");
        db.evaluate("t", &ts(TagValue::Float(5.0))).await;
        assert!(!db.snapshot().await[0].active);
    }

    /// Il formato vecchio si legge ancora — serve a poter APRIRE un progetto
    /// scritto prima e correggerlo — e si riconosce.
    #[test]
    fn il_formato_vecchio_si_legge_e_si_riconosce() {
        let d: AlarmDef = serde_yaml::from_str(
            "id: a1\ntag: t\ncondition: { kind: above, threshold: 60 }\nmessage: caldo\nseverity: Critical\n",
        )
        .unwrap();
        assert!(d.formato_vecchio());
        let l = d.livelli();
        assert_eq!(l.len(), 1);
        assert_eq!(l[0].severity, AlarmSeverity::Critical);
        assert_eq!(l[0].message, "caldo");
        assert_eq!(
            d.livello_vincente(&TagValue::Float(99.0))
                .unwrap()
                .1
                .severity,
            AlarmSeverity::Critical
        );

        // Il formato nuovo non è «vecchio», e non riscrive `condition`.
        let n = tre_livelli();
        assert!(!n.formato_vecchio());
        let y = serde_yaml::to_string(&n).unwrap();
        // Nessun campo di PRIMO livello del formato vecchio: le `condition:`
        // che restano sono quelle dentro i livelli, rientrate.
        assert!(
            !y.lines()
                .any(|r| r == "condition:" || r.starts_with("condition:")),
            "{y}"
        );
        assert!(!y.lines().any(|r| r.starts_with("severity:")), "{y}");
        assert!(y.contains("levels:"), "{y}");
    }
}

/// Un allarme non deve credere a un dato che il sistema stesso ha dichiarato
/// inattendibile.
///
/// Il guasto da cui nasce, misurato su un impianto vero il 16-09-2026: un
/// plugin che perdeva la sorgente scriveva `Float(0.0)` con qualità `Bad` per
/// dire «non so più», e l'allarme «potenza sotto 0.1 W» ci credeva. Risultato:
/// una notifica Telegram a ogni accensione del pannello, a ogni apertura
/// dell'IDE e a ogni riconnessione fallita — con la pompa che girava.
#[cfg(test)]
mod qualita_tests {
    use super::*;
    use crate::tag::TagQuality;

    fn stato(v: f64, q: TagQuality) -> TagState {
        TagState {
            value: TagValue::Float(v),
            quality: q,
            timestamp_ms: now_ms(),
        }
    }

    fn def() -> AlarmDef {
        serde_yaml::from_str(
            "id: pompa_spenta\ntag: p.potenza\nmessage: spenta\ncondition:\n  kind: below\n  threshold: 0.1\n",
        )
        .expect("AlarmDef di prova")
    }

    async fn attivo(db: &AlarmDb) -> bool {
        db.snapshot()
            .await
            .first()
            .map(|a| a.active)
            .unwrap_or(false)
    }

    #[tokio::test]
    async fn un_valore_inattendibile_non_fa_scattare_l_allarme() {
        // È il caso del maintainer: lo zero non veniva dall'impianto, veniva
        // da noi.
        let db = AlarmDb::new(8);
        db.load(vec![def()]).await;
        db.evaluate("p.potenza", &stato(0.0, TagQuality::Bad)).await;
        assert!(
            !attivo(&db).await,
            "ha creduto a un valore dichiarato inattendibile"
        );
    }

    #[tokio::test]
    async fn un_valore_buono_lo_fa_scattare_come_sempre() {
        let db = AlarmDb::new(8);
        db.load(vec![def()]).await;
        db.evaluate("p.potenza", &stato(0.0, TagQuality::Good))
            .await;
        assert!(
            attivo(&db).await,
            "un dato buono deve far scattare l'allarme"
        );
    }

    #[tokio::test]
    async fn una_sorgente_che_cade_non_mette_a_tacere_un_allarme_attivo() {
        // Il verso pericoloso dello stesso errore: se l'allarme sta suonando e
        // la sorgente cade, spegnerlo nasconderebbe una cosa ancora vera.
        let db = AlarmDb::new(8);
        db.load(vec![def()]).await;
        db.evaluate("p.potenza", &stato(0.0, TagQuality::Good))
            .await;
        assert!(attivo(&db).await);
        db.evaluate("p.potenza", &stato(99.0, TagQuality::Bad))
            .await;
        assert!(
            attivo(&db).await,
            "una sorgente caduta ha spento un allarme vero"
        );
    }
}

#[cfg(test)]
mod destinatari_email {
    use super::*;

    /// Un progetto scritto prima del 29-09-2026 ha indirizzi nudi: si apre.
    #[test]
    fn si_leggono_le_stringhe_nude_e_la_forma_nuova() {
        let v: Vec<Destinatario> = serde_yaml::from_str(
            "- mario@x.it\n- {indirizzo: hans@y.de, lingua: de}\n- {indirizzo: ana@z.es, lingua: ''}\n",
        )
        .unwrap();
        assert_eq!(
            v[0],
            Destinatario {
                indirizzo: "mario@x.it".into(),
                lingua: None
            }
        );
        assert_eq!(v[1].lingua.as_deref(), Some("de"));
        assert_eq!(v[2].lingua, None, "una lingua vuota è «come il canale»");
        // Si scrive sempre la forma nuova.
        let y = serde_yaml::to_string(&v[0]).unwrap();
        assert!(y.contains("indirizzo: mario@x.it"), "{y}");
    }

    fn allarme(yaml: &str) -> AlarmDef {
        serde_yaml::from_str(&format!("id: a\ntag: t\n{yaml}")).unwrap()
    }

    /// Un allarme vecchio con i suoi indirizzi continua a mandare solo a quelli.
    #[test]
    fn il_modo_email_riproduce_il_comportamento_di_prima() {
        assert_eq!(
            allarme("notify_email: [mario@x.it]\n").modo_email(),
            AlarmEmailMode::Propri
        );
        assert_eq!(allarme("").modo_email(), AlarmEmailMode::Progetto);
        assert_eq!(
            allarme("notify_email: [mario@x.it]\nemail_mode: off\n").modo_email(),
            AlarmEmailMode::Off
        );
        assert_eq!(
            allarme("email_mode: progetto\nnotify_email: [a@b.c]\n").modo_email(),
            AlarmEmailMode::Progetto
        );
    }
}
