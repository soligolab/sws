//! Il motore Modbus su un dispositivo finto (Fase 3, 04-10-2026): niente rete,
//! solo registri in memoria, eccezioni e guasti a comando.

use super::*;
use std::collections::HashMap;
use sws_core::{Forma, Membro, TagDef, TypeDef};

#[derive(Default)]
struct Finto {
    registri: HashMap<u16, u16>,
    bit: HashMap<u16, bool>,
    /// Indirizzi a cui il dispositivo risponde con un'eccezione.
    eccezioni: HashSet<u16>,
    /// Ogni operazione fallisce come una connessione chiusa.
    caduto: bool,
    scritture: Vec<(u16, Vec<u16>)>,
    /// Il dispositivo selezionato sul bus (bus e dispositivi, 04-10-2026).
    unita: u8,
    /// Registri propri di un'unità: vincono su `registri`.
    per_unita: HashMap<(u8, u16), u16>,
    /// Unità che non rispondono mai (la richiesta resta appesa).
    mute: HashSet<u8>,
    /// Le unità a cui sono andate le scritture, in ordine.
    scritture_a: Vec<u8>,
    /// Quante letture sono arrivate al dispositivo.
    letture: u32,
}

impl Dispositivo for Finto {
    async fn leggi(&mut self, area: AreaModbus, addr: u16, n: u16) -> io::Result<Letti> {
        self.letture += 1;
        if self.mute.contains(&self.unita) {
            std::future::pending::<()>().await;
        }
        if self.caduto {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "chiuso"));
        }
        if self.eccezioni.contains(&addr) {
            return Err(io::Error::other("Illegal data address"));
        }
        Ok(if area.a_bit() {
            Letti::Bit(
                (addr..addr + n)
                    .map(|a| *self.bit.get(&a).unwrap_or(&false))
                    .collect(),
            )
        } else {
            Letti::Registri(
                (addr..addr + n)
                    .map(|a| {
                        *self
                            .per_unita
                            .get(&(self.unita, a))
                            .or(self.registri.get(&a))
                            .unwrap_or(&0)
                    })
                    .collect(),
            )
        })
    }
    async fn scrivi_registri(&mut self, addr: u16, regs: &[u16]) -> io::Result<()> {
        if self.caduto {
            return Err(io::Error::new(io::ErrorKind::BrokenPipe, "chiuso"));
        }
        for (i, r) in regs.iter().enumerate() {
            self.registri.insert(addr + i as u16, *r);
        }
        self.scritture.push((addr, regs.to_vec()));
        self.scritture_a.push(self.unita);
        Ok(())
    }
    async fn scrivi_bit(&mut self, addr: u16, bit: &[bool]) -> io::Result<()> {
        for (i, b) in bit.iter().enumerate() {
            self.bit.insert(addr + i as u16, *b);
        }
        Ok(())
    }
    fn imposta_unita(&mut self, unita: u8) {
        self.unita = unita;
    }
}

fn mappa(tag: &str, address: u16, area: AreaModbus) -> RegisterMapping {
    RegisterMapping {
        tag: tag.into(),
        address,
        scale: 1.0,
        area,
        formato: None,
        bit: None,
        sola_lettura: false,
        min: None,
        max: None,
        testi: None,
    }
}

fn membro(nome: &str, tipo: &str) -> Membro {
    serde_yaml::from_str(&format!("name: {nome}\ndata_type: {tipo}\n")).unwrap()
}

/// Un `TagDb` con i tipi installati come fa `apply_tags`.
async fn db_con(tags: &[TagDef], types: &[TypeDef]) -> TagDb {
    let db = TagDb::new(64);
    let mut tipi = HashMap::new();
    let mut forme = HashMap::new();
    for t in tags {
        match Forma::da_tag(t, types).unwrap() {
            Some(f) => {
                for fo in f.foglie(&t.id, types) {
                    tipi.insert(fo.percorso.clone(), fo.tipo.nome());
                }
                db.set(t.id.clone(), f.valore_iniziale(), TagQuality::Uncertain)
                    .await;
                forme.insert(t.id.clone(), f);
            }
            None => {
                tipi.insert(t.id.clone(), t.data_type.clone());
            }
        }
    }
    db.set_forme(forme).await;
    db.set_data_types(tipi).await;
    db
}

fn tag(id: &str, tipo: &str) -> TagDef {
    serde_yaml::from_str(&format!("id: {id}\ndata_type: {tipo}\n")).unwrap()
}

fn istanza(id: &str, tipo: &str) -> TagDef {
    serde_yaml::from_str(&format!("id: {id}\ntype_ref: {tipo}\n")).unwrap()
}

fn tipo_motore() -> TypeDef {
    TypeDef {
        id: "motore".into(),
        description: String::new(),
        members: vec![
            membro("marcia", "bool"),
            membro("velocita", "f32"),
            membro("ore", "u32"),
        ],
    }
}

const T: Duration = Duration::from_secs(3);

async fn giro(
    dev: &mut Finto,
    db: &TagDb,
    regs: &[RegisterMapping],
    ordine: OrdineModbus,
) -> anyhow::Result<EsitoGiro> {
    let m = prepara(db, regs).await;
    leggi_giro(
        dev,
        db,
        &m,
        ordine,
        T,
        &mut Errori::default(),
        "prova",
        &[],
        0,
        &mut Tolerance::default(),
    )
    .await
}

async fn val(db: &TagDb, id: &str) -> (TagValue, TagQuality) {
    let s = db.get(id).await.unwrap_or_else(|| panic!("{id} assente"));
    (s.value, s.quality)
}

#[tokio::test]
async fn ogni_tag_si_legge_col_suo_tipo() {
    let db = db_con(
        &[
            tag("t", "i16"),
            tag("vecchio", "float"),
            tag("f", "f32"),
            tag("allarme", "i32"),
        ],
        &[],
    )
    .await;
    let mut dev = Finto::default();
    dev.registri.insert(0, 0xFFFE); // -2 come i16
    dev.registri.insert(1, 0xFFFE); // il tag «float» storico: un u16
    dev.registri.insert(10, 0x0000); // 1.5 f32 in CDAB: parola bassa prima
    dev.registri.insert(11, 0x3FC0);
    dev.bit.insert(5, true);
    let regs = [
        mappa("t", 0, AreaModbus::Holding),
        RegisterMapping {
            scale: 0.1,
            ..mappa("vecchio", 1, AreaModbus::Holding)
        },
        mappa("f", 10, AreaModbus::Input),
        mappa("allarme", 5, AreaModbus::Coil),
    ];
    giro(&mut dev, &db, &regs, OrdineModbus::Cdab)
        .await
        .unwrap();
    assert_eq!(val(&db, "t").await.0, TagValue::Int(-2), "i16 con segno");
    assert!(
        matches!(val(&db, "vecchio").await.0, TagValue::Float(f) if (f - 65534.0 * 0.1).abs() < 1e-9),
        "nome storico: u16 × scala, come prima"
    );
    assert_eq!(val(&db, "f").await.0, TagValue::Float(1.5));
    assert_eq!(
        val(&db, "allarme").await.0,
        TagValue::Int(1),
        "coil su un intero: 0/1"
    );
}

#[tokio::test]
async fn una_struttura_si_legge_a_blocco() {
    let db = db_con(&[istanza("m1", "motore")], &[tipo_motore()]).await;
    let mut dev = Finto::default();
    dev.registri.insert(100, 1); // marcia
    dev.registri.insert(101, 0x4248); // velocita 50.0 f32 = 0x42480000
    dev.registri.insert(102, 0x0000);
    dev.registri.insert(103, 0x0001); // ore u32 = 65536 + 2
    dev.registri.insert(104, 0x0002);
    giro(
        &mut dev,
        &db,
        &[mappa("m1", 100, AreaModbus::Holding)],
        OrdineModbus::Abcd,
    )
    .await
    .unwrap();
    assert_eq!(
        val(&db, "m1.marcia").await,
        (TagValue::Bool(true), TagQuality::Good)
    );
    assert_eq!(val(&db, "m1.velocita").await.0, TagValue::Float(50.0));
    assert_eq!(val(&db, "m1.ore").await.0, TagValue::Int(65538));
}

#[tokio::test]
async fn un_registro_in_errore_non_ferma_gli_altri() {
    let db = db_con(&[tag("a", "u16"), tag("b", "u16")], &[]).await;
    let mut dev = Finto::default();
    dev.registri.insert(1, 7);
    dev.eccezioni.insert(0);
    let regs = [
        mappa("a", 0, AreaModbus::Holding),
        mappa("b", 1, AreaModbus::Holding),
    ];
    db.set("a".into(), TagValue::Int(3), TagQuality::Good).await;
    giro(&mut dev, &db, &regs, OrdineModbus::Abcd)
        .await
        .expect("un'eccezione non chiude la sessione");
    assert_eq!(
        val(&db, "a").await,
        (TagValue::Int(3), TagQuality::Bad),
        "resta l'ultimo valore, Bad"
    );
    assert_eq!(val(&db, "b").await, (TagValue::Int(7), TagQuality::Good));
}

#[tokio::test]
async fn un_guasto_di_trasporto_chiude_la_sessione() {
    let db = db_con(&[tag("a", "u16")], &[]).await;
    let regs = [mappa("a", 0, AreaModbus::Holding)];
    let mut dev = Finto {
        caduto: true,
        ..Default::default()
    };
    assert!(giro(&mut dev, &db, &regs, OrdineModbus::Abcd)
        .await
        .is_err());
    // Un'eccezione invece è una risposta del dispositivo: il giro va avanti.
    let mut dev = Finto::default();
    dev.eccezioni.insert(0);
    let e = giro(&mut dev, &db, &regs, OrdineModbus::Abcd)
        .await
        .unwrap();
    assert_eq!(e.risposte, 0);
    assert!(e.errore.unwrap().contains("Illegal data address"));
}

#[tokio::test]
async fn una_scrittura_su_una_foglia_tocca_solo_i_suoi_registri() {
    let db = db_con(&[istanza("m1", "motore")], &[tipo_motore()]).await;
    let mut dev = Finto::default();
    let regs = [mappa("m1", 100, AreaModbus::Holding)];
    let m = prepara(&db, &regs).await;
    scrivi(
        &mut dev,
        &db,
        &m,
        OrdineModbus::Abcd,
        ("m1".into(), Some(".velocita".into()), TagValue::Float(50.0)),
        "p",
    )
    .await
    .unwrap();
    assert_eq!(
        dev.scritture,
        vec![(101, vec![0x4248, 0x0000])],
        "solo i due registri della velocità"
    );
    assert_eq!(
        val(&db, "m1.velocita").await.0,
        TagValue::Float(50.0),
        "l'eco"
    );
}

#[tokio::test]
async fn una_scrittura_sul_tag_storico_usa_la_scala_una_volta() {
    let db = db_con(&[tag("v", "float")], &[]).await;
    let mut dev = Finto::default();
    let regs = [RegisterMapping {
        scale: 0.1,
        ..mappa("v", 3, AreaModbus::Holding)
    }];
    let m = prepara(&db, &regs).await;
    scrivi(
        &mut dev,
        &db,
        &m,
        OrdineModbus::Abcd,
        ("v".into(), None, TagValue::Float(12.3)),
        "p",
    )
    .await
    .unwrap();
    assert_eq!(dev.registri.get(&3), Some(&123));
    let (v, _) = val(&db, "v").await;
    assert!(
        matches!(v, TagValue::Float(f) if (f - 12.3).abs() < 1e-9),
        "eco 12.3, non 1.23 né 123: {v:?}"
    );
}

#[tokio::test]
async fn sulle_aree_di_sola_lettura_non_si_scrive() {
    let db = db_con(&[tag("i", "u16")], &[]).await;
    let mut dev = Finto::default();
    let m = prepara(&db, &[mappa("i", 0, AreaModbus::Input)]).await;
    scrivi(
        &mut dev,
        &db,
        &m,
        OrdineModbus::Abcd,
        ("i".into(), None, TagValue::Int(5)),
        "p",
    )
    .await
    .unwrap();
    assert!(dev.scritture.is_empty());
}

// ── Bus e dispositivi (04-10-2026) ──────────────────────────────────────────

fn disp(unit_id: u8, regs: Vec<RegisterMapping>) -> DispositivoModbus {
    DispositivoModbus {
        unit_id,
        nome: String::new(),
        modello: None,
        ordine: OrdineModbus::Abcd,
        poll_interval_ms: None,
        timeout_ms: 500,
        registers: regs,
        setup: Vec::new(),
        blocchi: Vec::new(),
    }
}

/// Fa girare una sessione per `per` (tempo virtuale) e la ferma.
async fn sessione_per(
    dev: Finto,
    db: &TagDb,
    unita: &mut [Unita],
    stato: &StatoSorgenti,
    rx: mpsc::Receiver<WriteRequest>,
    per: Duration,
) -> anyhow::Result<()> {
    let cancel = CancellationToken::new();
    let c = cancel.clone();
    let rx = Mutex::new(rx);
    let fermo = async move {
        tokio::time::sleep(per).await;
        c.cancel();
    };
    let (r, ()) = tokio::join!(
        sessione(dev, "bus", unita, db, stato, &rx, None, &cancel),
        fermo
    );
    r
}

#[tokio::test(start_paused = true)]
async fn due_dispositivi_sullo_stesso_bus_ognuno_col_suo_ordine() {
    let db = db_con(&[tag("a", "f32"), tag("b", "f32")], &[]).await;
    let mut dev = Finto::default();
    // 1.5 = 0x3FC0_0000: unità 1 in ABCD, unità 2 in CDAB, stessi indirizzi.
    dev.per_unita.insert((1, 0), 0x3FC0);
    dev.per_unita.insert((1, 1), 0x0000);
    dev.per_unita.insert((2, 0), 0x0000);
    dev.per_unita.insert((2, 1), 0x3FC0);
    let d2 = DispositivoModbus {
        ordine: OrdineModbus::Cdab,
        ..disp(2, vec![mappa("b", 0, AreaModbus::Holding)])
    };
    let mut unita = vec![
        Unita::da(&disp(1, vec![mappa("a", 0, AreaModbus::Holding)]), 1000),
        Unita::da(&d2, 1000),
    ];
    let stato = StatoSorgenti::new();
    let (_tx, rx) = mpsc::channel(4);
    sessione_per(dev, &db, &mut unita, &stato, rx, Duration::from_millis(100))
        .await
        .unwrap();
    assert_eq!(
        val(&db, "a").await,
        (TagValue::Float(1.5), TagQuality::Good)
    );
    assert_eq!(
        val(&db, "b").await,
        (TagValue::Float(1.5), TagQuality::Good)
    );
    let s = stato.istantanea();
    assert_eq!(s["bus"].dispositivi["1"].stato, Collegamento::Ok);
    assert_eq!(s["bus"].dispositivi["2"].stato, Collegamento::Ok);
}

#[tokio::test(start_paused = true)]
async fn uno_slave_muto_non_ferma_il_bus_tutti_muti_si() {
    let db = db_con(&[tag("a", "u16"), tag("b", "u16")], &[]).await;
    let mut dev = Finto::default();
    dev.registri.insert(0, 7);
    dev.mute.insert(2);
    db.set("b".into(), TagValue::Int(0), TagQuality::Uncertain)
        .await;
    let mut unita = vec![
        Unita::da(&disp(1, vec![mappa("a", 0, AreaModbus::Holding)]), 1000),
        Unita::da(&disp(2, vec![mappa("b", 0, AreaModbus::Holding)]), 1000),
    ];
    let stato = StatoSorgenti::new();
    let (_tx, rx) = mpsc::channel(4);
    // Dieci giri: lo slave 2 tace sempre, la sessione regge.
    sessione_per(dev, &db, &mut unita, &stato, rx, Duration::from_secs(10))
        .await
        .expect("il bus resta su");
    assert_eq!(val(&db, "a").await, (TagValue::Int(7), TagQuality::Good));
    assert_eq!(val(&db, "b").await.1, TagQuality::Bad);
    let s = stato.istantanea();
    assert_eq!(s["bus"].dispositivi["1"].stato, Collegamento::Ok);
    assert_eq!(s["bus"].dispositivi["2"].stato, Collegamento::NonRisponde);
    assert!(s["bus"].dispositivi["2"]
        .errore
        .as_deref()
        .unwrap()
        .contains("500 ms"));

    // Tutti muti: al terzo giro la sessione esce per riconnettere.
    let mut dev = Finto::default();
    dev.mute.extend([1, 2]);
    let (_tx, rx) = mpsc::channel(4);
    let r = sessione_per(dev, &db, &mut unita, &stato, rx, Duration::from_secs(60)).await;
    assert!(r
        .unwrap_err()
        .to_string()
        .contains("nessun dispositivo risponde"));
}

#[tokio::test(start_paused = true)]
async fn ogni_dispositivo_col_suo_intervallo() {
    let db = db_con(&[tag("a", "u16"), tag("b", "u16")], &[]).await;
    let dev = Finto::default();
    let veloce = DispositivoModbus {
        poll_interval_ms: Some(100),
        ..disp(1, vec![mappa("a", 0, AreaModbus::Holding)])
    };
    let mut unita = vec![
        Unita::da(&veloce, 1000),
        Unita::da(&disp(2, vec![mappa("b", 0, AreaModbus::Holding)]), 1000),
    ];
    assert_eq!(unita[0].intervallo, Duration::from_millis(100));
    assert_eq!(
        unita[1].intervallo,
        Duration::from_millis(1000),
        "vuoto = quello del bus"
    );
    let stato = StatoSorgenti::new();
    let (_tx, rx) = mpsc::channel(4);
    sessione_per(dev, &db, &mut unita, &stato, rx, Duration::from_millis(50))
        .await
        .unwrap();
}

#[tokio::test(start_paused = true)]
async fn una_scrittura_va_allo_slave_che_mappa_il_tag() {
    let db = db_con(&[tag("a", "u16"), tag("b", "u16")], &[]).await;
    let dev = Finto::default();
    let mut unita = vec![
        Unita::da(&disp(1, vec![mappa("a", 0, AreaModbus::Holding)]), 60_000),
        Unita::da(&disp(5, vec![mappa("b", 9, AreaModbus::Holding)]), 60_000),
    ];
    let stato = StatoSorgenti::new();
    let (tx, rx) = mpsc::channel(4);
    tx.send(("b".into(), None, TagValue::Int(42)))
        .await
        .unwrap();
    let cancel = CancellationToken::new();
    let rx = Mutex::new(rx);
    let c = cancel.clone();
    let mut dev = dev;
    // La sessione consuma il dispositivo: si osserva l'eco nel TagDb.
    let fermo = async move {
        tokio::time::sleep(Duration::from_millis(50)).await;
        c.cancel();
    };
    dev.imposta_unita(1);
    let (r, ()) = tokio::join!(
        sessione(dev, "bus", &mut unita, &db, &stato, &rx, None, &cancel),
        fermo
    );
    r.unwrap();
    assert_eq!(
        val(&db, "b").await,
        (TagValue::Int(42), TagQuality::Good),
        "eco della scrittura"
    );
}

#[tokio::test]
async fn la_scrittura_seleziona_l_unita_giusta() {
    // Lo stesso instradamento, guardando il dispositivo finto dopo.
    let db = db_con(&[tag("b", "u16")], &[]).await;
    let mut dev = Finto::default();
    let u = Unita::da(&disp(5, vec![mappa("b", 9, AreaModbus::Holding)]), 1000);
    dev.imposta_unita(u.unit_id);
    let m = prepara(&db, &u.registri).await;
    scrivi(
        &mut dev,
        &db,
        &m,
        u.ordine,
        ("b".into(), None, TagValue::Int(42)),
        "p",
    )
    .await
    .unwrap();
    assert_eq!(dev.scritture_a, vec![5]);
    assert_eq!(dev.scritture, vec![(9, vec![42])]);
}

// ── Formato sul filo, bit, sola lettura (catalogo dei dispositivi, 04-10-2026) ──

fn con(r: RegisterMapping, f: impl FnOnce(&mut RegisterMapping)) -> RegisterMapping {
    let mut r = r;
    f(&mut r);
    r
}

#[tokio::test]
async fn formato_e_scala_portano_il_segno_e_i_decimali_in_un_f32() {
    // Il caso Pixsys: PV su un i16 con un decimale implicito, −12.5 °C.
    let db = db_con(&[tag("pv", "f32")], &[]).await;
    let mut dev = Finto::default();
    dev.registri.insert(1000, (-125i16) as u16);
    let r = con(mappa("pv", 1000, AreaModbus::Holding), |r| {
        r.formato = Some("i16".into());
        r.scale = 0.1;
    });
    giro(&mut dev, &db, &[r], OrdineModbus::Abcd).await.unwrap();
    let (v, q) = val(&db, "pv").await;
    assert!(
        matches!(v, TagValue::Float(f) if (f + 12.5).abs() < 1e-6),
        "{v:?}"
    );
    assert_eq!(q, TagQuality::Good);
}

#[tokio::test]
async fn i_bit_della_stessa_word_sono_una_lettura_sola() {
    let db = db_con(
        &[tag("a1", "bool"), tag("a2", "bool"), tag("man", "bool")],
        &[],
    )
    .await;
    let mut dev = Finto::default();
    dev.registri.insert(1004, 0b10_0000_0001); // bit 0 e bit 9
    let bit = |t: &str, b: u8| con(mappa(t, 1004, AreaModbus::Holding), |r| r.bit = Some(b));
    giro(
        &mut dev,
        &db,
        &[bit("a1", 0), bit("a2", 1), bit("man", 9)],
        OrdineModbus::Abcd,
    )
    .await
    .unwrap();
    assert_eq!(val(&db, "a1").await.0, TagValue::Bool(true));
    assert_eq!(val(&db, "a2").await.0, TagValue::Bool(false));
    assert_eq!(val(&db, "man").await.0, TagValue::Bool(true));
    assert_eq!(dev.letture, 1, "tre bit, un registro, una richiesta");
}

#[tokio::test]
async fn scrivere_un_bit_cambia_solo_quel_bit() {
    let db = db_con(&[tag("do3", "bool")], &[]).await;
    let mut dev = Finto::default();
    dev.registri.insert(20, 0b0001);
    let m = prepara(
        &db,
        &[con(mappa("do3", 20, AreaModbus::Holding), |r| {
            r.bit = Some(3)
        })],
    )
    .await;
    scrivi(
        &mut dev,
        &db,
        &m,
        OrdineModbus::Abcd,
        ("do3".into(), None, TagValue::Bool(true)),
        "p",
    )
    .await
    .unwrap();
    assert_eq!(dev.registri[&20], 0b1001, "bit 0 intatto, bit 3 acceso");
    scrivi(
        &mut dev,
        &db,
        &m,
        OrdineModbus::Abcd,
        ("do3".into(), None, TagValue::Bool(false)),
        "p",
    )
    .await
    .unwrap();
    assert_eq!(dev.registri[&20], 0b0001);
    assert_eq!(val(&db, "do3").await.0, TagValue::Bool(false), "l'eco");
}

#[tokio::test]
async fn una_scrittura_con_formato_divide_per_la_scala() {
    let db = db_con(&[tag("sp1", "f32")], &[]).await;
    let mut dev = Finto::default();
    let m = prepara(
        &db,
        &[con(mappa("sp1", 2000, AreaModbus::Holding), |r| {
            r.formato = Some("i16".into());
            r.scale = 0.1;
        })],
    )
    .await;
    scrivi(
        &mut dev,
        &db,
        &m,
        OrdineModbus::Abcd,
        ("sp1".into(), None, TagValue::Float(-5.5)),
        "p",
    )
    .await
    .unwrap();
    assert_eq!(dev.scritture, vec![(2000, vec![(-55i16) as u16])]);
}

#[tokio::test]
async fn sola_lettura_rifiuta_anche_su_holding() {
    let db = db_con(&[tag("pv", "u16")], &[]).await;
    let mut dev = Finto::default();
    let m = prepara(
        &db,
        &[con(mappa("pv", 1000, AreaModbus::Holding), |r| {
            r.sola_lettura = true
        })],
    )
    .await;
    scrivi(
        &mut dev,
        &db,
        &m,
        OrdineModbus::Abcd,
        ("pv".into(), None, TagValue::Int(1)),
        "p",
    )
    .await
    .unwrap();
    assert!(dev.scritture.is_empty());
}

#[tokio::test(start_paused = true)]
async fn una_word_muta_si_aspetta_una_volta_sola_per_giro() {
    // Sedici bit della stessa word su uno slave muto: una richiesta, non sedici.
    let tags: Vec<TagDef> = (0..16).map(|i| tag(&format!("b{i}"), "bool")).collect();
    let db = db_con(&tags, &[]).await;
    for i in 0..16 {
        db.set(
            format!("b{i}"),
            TagValue::Bool(false),
            TagQuality::Uncertain,
        )
        .await;
    }
    let mut dev = Finto::default();
    dev.mute.insert(0);
    let regs: Vec<RegisterMapping> = (0..16)
        .map(|i| {
            con(mappa(&format!("b{i}"), 10, AreaModbus::Holding), |r| {
                r.bit = Some(i)
            })
        })
        .collect();
    let prima = tokio::time::Instant::now();
    let e = giro(&mut dev, &db, &regs, OrdineModbus::Abcd)
        .await
        .unwrap();
    assert_eq!(e.risposte, 0);
    assert_eq!(dev.letture, 1, "una sola richiesta per la word muta");
    assert!(
        prima.elapsed() < Duration::from_secs(4),
        "un timeout, non sedici: {:?}",
        prima.elapsed()
    );
    assert_eq!(val(&db, "b15").await.1, TagQuality::Bad);
}

/// Tipi annidati dal catalogo (04-10-2026): `io.ingressi.di1` è un bit della word
/// 1000, `io.ingressi.ai1` un i16 × 0.1, su un'istanza il cui tipo ha un membro
/// che è a sua volta un tipo.
#[tokio::test]
async fn le_foglie_annidate_si_leggono_come_le_altre() {
    let ingressi = TypeDef {
        id: "m__ingressi".into(),
        description: String::new(),
        members: vec![membro("di1", "bool"), membro("ai1", "f32")],
    };
    let top: TypeDef =
        serde_yaml::from_str("id: m\nmembers:\n  - {name: ingressi, type_ref: m__ingressi}\n")
            .unwrap();
    let db = db_con(&[istanza("io", "m")], &[top, ingressi]).await;
    let mut dev = Finto::default();
    dev.registri.insert(1000, 0b1);
    dev.registri.insert(1001, (-125i16) as u16);
    let regs = [
        con(mappa("io.ingressi.di1", 1000, AreaModbus::Holding), |r| {
            r.bit = Some(0)
        }),
        con(mappa("io.ingressi.ai1", 1001, AreaModbus::Holding), |r| {
            r.formato = Some("i16".into());
            r.scale = 0.1;
        }),
    ];
    giro(&mut dev, &db, &regs, OrdineModbus::Abcd)
        .await
        .unwrap();
    assert_eq!(
        val(&db, "io.ingressi.di1").await,
        (TagValue::Bool(true), TagQuality::Good)
    );
    let (v, q) = val(&db, "io.ingressi.ai1").await;
    assert!(
        matches!(v, TagValue::Float(f) if (f + 12.5).abs() < 1e-6),
        "{v:?}"
    );
    assert_eq!(q, TagQuality::Good);
}

// ── Il configuratore dei moduli (25-10-2026) ───────────────────────────────

fn param(
    nome: &str,
    indirizzo: u16,
    valore: i64,
    scrittura: Option<u16>,
) -> sws_core::ParametroSetup {
    sws_core::ParametroSetup {
        nome: nome.into(),
        indirizzo,
        valore,
        indirizzo_scrittura: scrittura,
    }
}

/// Il caso del 5AD del 04-10-2026: AI1 uscito di fabbrica «disabilitato» (0) e
/// voluto PTC1K (12); AI2 già NTC10K (11) come il progetto; AI3 che il modulo
/// non lascia leggere; la compatibilità già a posto. Si scrive **solo** AI1, e
/// nell'area a salvataggio ritardato (4021), non in quella che si legge.
#[tokio::test(start_paused = true)]
async fn il_setup_scrive_solo_le_differenze_e_nell_area_ritardata() {
    let mut dev = Finto::default();
    dev.registri.insert(2021, 0);
    dev.registri.insert(2022, 11);
    dev.registri.insert(3, 1);
    dev.eccezioni.insert(2023);
    let mut d = disp(1, vec![]);
    d.setup = vec![
        param("tipo_sensore_ai1", 2021, 12, Some(4021)),
        param("tipo_sensore_ai2", 2022, 11, Some(4022)),
        param("tipo_sensore_ai3", 2023, 11, Some(4023)),
        param("compatibilita_mcm260", 3, 1, None),
    ];
    let u = Unita::da(&d, 1000);
    assert!(
        applica_setup(&mut dev, &u, "bus").await.unwrap(),
        "fatto, anche col parametro che non si legge"
    );
    assert_eq!(dev.scritture, vec![(4021, vec![12])]);
}

/// Una volta per sessione: al secondo giro il setup non si rilegge né si
/// riscrive. E un dispositivo che non risponde lo rimanda al giro dopo.
#[tokio::test(start_paused = true)]
async fn il_setup_si_applica_una_volta_per_sessione() {
    let db = db_con(&[tag("a", "u16")], &[]).await;
    let stato = StatoSorgenti::new();
    let mut dev = Finto::default();
    dev.registri.insert(0, 7);
    dev.registri.insert(2021, 0);
    let mut d = disp(1, vec![mappa("a", 0, AreaModbus::Holding)]);
    d.setup = vec![param("tipo_sensore_ai1", 2021, 12, None)];
    let mut u = Unita::da(&d, 1000);
    giro_unita(&mut dev, &db, &mut u, &stato, "bus")
        .await
        .unwrap();
    giro_unita(&mut dev, &db, &mut u, &stato, "bus")
        .await
        .unwrap();
    assert_eq!(
        dev.scritture,
        vec![(2021, vec![12])],
        "una scrittura sola in due giri"
    );

    let mut muto = Finto::default();
    muto.mute.insert(1);
    muto.imposta_unita(1); // come fa `giro_unita` prima del setup
    let mut u2 = Unita::da(&disp(1, vec![]), 1000);
    u2.setup = vec![param("x", 10, 1, None)];
    assert!(
        !applica_setup(&mut muto, &u2, "bus").await.unwrap(),
        "senza risposta si riprova"
    );
}

// ── Blocchi, plausibilità, testi, diagnostica (01-11-2026, piano
//    docs/archive/2026-11-01-inverter-solarman.md, fase 3) ───────────────────

fn blocco(da: u16, a: u16, ogni: u32) -> BloccoModbus {
    BloccoModbus {
        area: AreaModbus::Holding,
        da,
        a,
        ogni,
    }
}

async fn giro_con_blocchi(
    dev: &mut Finto,
    db: &TagDb,
    regs: &[RegisterMapping],
    blocchi: &[BloccoModbus],
    n: u64,
) -> EsitoGiro {
    let m = prepara(db, regs).await;
    leggi_giro(
        dev,
        db,
        &m,
        OrdineModbus::Abcd,
        T,
        &mut Errori::default(),
        "prova",
        blocchi,
        n,
        &mut Tolerance::default(),
    )
    .await
    .unwrap()
}

#[tokio::test]
async fn le_mappature_dentro_un_blocco_costano_una_richiesta() {
    let db = db_con(
        &[tag("soc", "u16"), tag("v", "u16"), tag("fuori", "u16")],
        &[],
    )
    .await;
    let mut dev = Finto::default();
    dev.registri.insert(0x0210, 17);
    dev.registri.insert(0x020E, 489);
    dev.registri.insert(0x0300, 5);
    let regs = [
        mappa("soc", 0x0210, AreaModbus::Holding),
        mappa("v", 0x020E, AreaModbus::Holding),
        mappa("fuori", 0x0300, AreaModbus::Holding),
    ];
    let esito = giro_con_blocchi(&mut dev, &db, &regs, &[blocco(0x0200, 0x0255, 1)], 0).await;
    assert_eq!(
        dev.letture, 2,
        "il blocco più la mappatura che ne sta fuori"
    );
    assert_eq!(esito.risposte, 3);
    assert_eq!(val(&db, "soc").await, (TagValue::Int(17), TagQuality::Good));
    assert_eq!(val(&db, "v").await, (TagValue::Int(489), TagQuality::Good));
    assert_eq!(
        val(&db, "fuori").await,
        (TagValue::Int(5), TagQuality::Good)
    );
}

#[tokio::test]
async fn un_blocco_lento_si_legge_un_giro_su_n() {
    let db = db_con(&[tag("e", "u16")], &[]).await;
    let mut dev = Finto::default();
    dev.registri.insert(0x10B0, 1);
    let regs = [mappa("e", 0x10B0, AreaModbus::Holding)];
    let b = [blocco(0x10B0, 0x10BC, 6)];
    let primo = giro_con_blocchi(&mut dev, &db, &regs, &b, 0).await;
    assert_eq!((dev.letture, primo.chieste), (1, 1));
    dev.registri.insert(0x10B0, 2);
    let secondo = giro_con_blocchi(&mut dev, &db, &regs, &b, 1).await;
    assert_eq!(
        (dev.letture, secondo.chieste, secondo.risposte),
        (1, 0, 0),
        "il giro 1 non tocca al blocco"
    );
    assert_eq!(
        val(&db, "e").await,
        (TagValue::Int(1), TagQuality::Good),
        "resta il valore di prima, buono"
    );
    giro_con_blocchi(&mut dev, &db, &regs, &b, 6).await;
    assert_eq!(val(&db, "e").await, (TagValue::Int(2), TagQuality::Good));
}

#[tokio::test]
async fn un_blocco_che_risponde_con_un_eccezione_marca_bad_i_suoi_tag() {
    let db = db_con(&[tag("a", "u16"), tag("b", "u16")], &[]).await;
    db.set("a".into(), TagValue::Int(0), TagQuality::Good).await;
    let mut dev = Finto::default();
    dev.eccezioni.insert(0x0200);
    dev.registri.insert(0x0400, 3);
    let regs = [
        mappa("a", 0x0201, AreaModbus::Holding),
        mappa("b", 0x0400, AreaModbus::Holding),
    ];
    let esito = giro_con_blocchi(&mut dev, &db, &regs, &[blocco(0x0200, 0x0210, 1)], 0).await;
    assert_eq!(val(&db, "a").await.1, TagQuality::Bad);
    assert_eq!(val(&db, "b").await, (TagValue::Int(3), TagQuality::Good));
    assert_eq!(esito.risposte, 1);
}

#[tokio::test]
async fn fuori_dai_limiti_e_bad_e_si_conta() {
    let db = db_con(&[tag("buck", "f32"), tag("soc", "f32")], &[]).await;
    // Come nel runtime, dove ogni tag dichiarato parte col suo valore iniziale.
    db.set("buck".into(), TagValue::Float(0.0), TagQuality::Uncertain)
        .await;
    let mut dev = Finto::default();
    dev.registri.insert(0x022F, 65100); // 651 A: impossibile
    dev.registri.insert(0x0210, 17);
    let regs = [
        RegisterMapping {
            formato: Some("u16".into()),
            scale: 0.01,
            max: Some(100.0),
            ..mappa("buck", 0x022F, AreaModbus::Holding)
        },
        RegisterMapping {
            formato: Some("u16".into()),
            min: Some(0.0),
            max: Some(100.0),
            ..mappa("soc", 0x0210, AreaModbus::Holding)
        },
    ];
    let esito = giro_con_blocchi(&mut dev, &db, &regs, &[], 0).await;
    assert_eq!(val(&db, "buck").await.1, TagQuality::Bad);
    assert_eq!(
        val(&db, "soc").await,
        (TagValue::Float(17.0), TagQuality::Good)
    );
    assert_eq!(esito.diagnostica.non_plausibili, 1);
}

#[tokio::test]
async fn un_enum_e_una_maschera_di_bit_diventano_testo() {
    let db = db_con(
        &[
            tag("stato", "string"),
            tag("guasti", "string"),
            tag("nessuno", "string"),
        ],
        &[],
    )
    .await;
    let mut dev = Finto::default();
    dev.registri.insert(0x0200, 2);
    dev.registri.insert(0x0201, 0b101);
    let stati = TestiRegistro {
        modo: ModoTesti::Valore,
        voci: [(0, "Stand-by".into()), (2, "Normal".into())].into(),
    };
    let bit = TestiRegistro {
        modo: ModoTesti::Bit,
        voci: [(0, "ID01 Grid Over Voltage".into()), (2, "ID03".into())].into(),
    };
    let regs = [
        RegisterMapping {
            formato: Some("u16".into()),
            testi: Some(stati),
            ..mappa("stato", 0x0200, AreaModbus::Holding)
        },
        RegisterMapping {
            formato: Some("u16".into()),
            testi: Some(bit.clone()),
            ..mappa("guasti", 0x0201, AreaModbus::Holding)
        },
        RegisterMapping {
            formato: Some("u16".into()),
            testi: Some(bit),
            ..mappa("nessuno", 0x0202, AreaModbus::Holding)
        },
    ];
    giro_con_blocchi(&mut dev, &db, &regs, &[], 0).await;
    assert_eq!(val(&db, "stato").await.0, TagValue::Str("Normal".into()));
    assert_eq!(
        val(&db, "guasti").await.0,
        TagValue::Str("ID01 Grid Over Voltage; ID03".into())
    );
    assert_eq!(
        val(&db, "nessuno").await.0,
        TagValue::Str(String::new()),
        "nessun bit acceso = nessun guasto"
    );
}

#[tokio::test(start_paused = true)]
async fn la_diagnostica_si_pubblica_solo_se_chiesta() {
    let db = db_con(&[tag("a", "u16")], &[]).await;
    let mut dev = Finto::default();
    dev.registri.insert(0, 500);
    let regs = vec![RegisterMapping {
        max: Some(100.0),
        ..mappa("a", 0, AreaModbus::Holding)
    }];
    let mut unita = vec![Unita {
        pubblica_diagnostica: true,
        ..Unita::da(&disp(1, regs.clone()), 1000)
    }];
    let stato = StatoSorgenti::new();
    let (_tx, rx) = mpsc::channel(4);
    sessione_per(
        dev,
        &db,
        &mut unita,
        &stato,
        rx,
        Duration::from_millis(2500),
    )
    .await
    .unwrap();
    let [timeout, rotte, plausibili] = tag_diagnostica("bus");
    assert_eq!(
        val(&db, &plausibili).await.0,
        TagValue::Int(3),
        "tre giri in 2,5 s"
    );
    assert_eq!(val(&db, &timeout).await.0, TagValue::Int(0));
    assert_eq!(val(&db, &rotte).await.0, TagValue::Int(0));

    let db2 = db_con(&[tag("a", "u16")], &[]).await;
    let mut unita = vec![Unita::da(&disp(1, regs), 1000)];
    let (_tx, rx) = mpsc::channel(4);
    sessione_per(
        Finto::default(),
        &db2,
        &mut unita,
        &stato,
        rx,
        Duration::from_millis(100),
    )
    .await
    .unwrap();
    assert!(db2.get(&tag_diagnostica("bus")[0]).await.is_none());
}

/// Una risposta persa non è un'assenza (07-11-2026): la chiavetta Solarman
/// dell'inverter di casa ne perde una ogni minuto o due. Si dice al terzo
/// giro muto di fila, una volta; la risposta dopo la toglie senza rumore se
/// non era stata detta.
#[tokio::test(start_paused = true)]
async fn un_silenzio_si_dice_al_terzo_giro_e_una_volta() {
    let mut e = Errori::default();
    assert!(!e.silenzio("blocco@512"));
    assert_eq!(
        e.risposta("blocco@512"),
        None,
        "un giro muto e poi la risposta: niente da dire"
    );
    assert!(!e.silenzio("blocco@512"));
    assert!(!e.silenzio("blocco@512"));
    assert!(e.silenzio("blocco@512"), "il terzo di fila si dice");
    assert!(!e.silenzio("blocco@512"), "e non si ripete");
    tokio::time::advance(Duration::from_secs(40)).await;
    assert_eq!(e.risposta("blocco@512"), Some(Duration::from_secs(40)));
}

/// Il dispositivo assente: lo stato lo dice al terzo giro, non al primo (niente
/// spia che lampeggia); dopo cinque minuti si interroga ogni minuto; alla
/// risposta torna Ok e al suo ritmo.
#[tokio::test(start_paused = true)]
async fn un_dispositivo_assente_si_dice_tardi_e_si_interroga_di_rado() {
    let db = db_con(&[tag("a", "u16")], &[]).await;
    let stato = StatoSorgenti::new();
    stato.registra("bus", ["1".into()]);
    let mut dev = Finto::default();
    dev.registri.insert(0, 7);
    dev.mute.insert(1);
    let mut u = Unita::da(&disp(1, vec![mappa("a", 0, AreaModbus::Holding)]), 1000);
    for _ in 0..2 {
        giro_unita(&mut dev, &db, &mut u, &stato, "bus")
            .await
            .unwrap();
    }
    assert_ne!(
        stato.istantanea()["bus"].dispositivi["1"].stato,
        Collegamento::NonRisponde
    );
    giro_unita(&mut dev, &db, &mut u, &stato, "bus")
        .await
        .unwrap();
    assert_eq!(
        stato.istantanea()["bus"].dispositivi["1"].stato,
        Collegamento::NonRisponde
    );
    assert_eq!(u.intervallo_adesso(), Duration::from_millis(1000));
    tokio::time::advance(ASSENZA_LUNGA).await;
    assert_eq!(u.intervallo_adesso(), INTERVALLO_ASSENTE);
    dev.mute.clear();
    giro_unita(&mut dev, &db, &mut u, &stato, "bus")
        .await
        .unwrap();
    assert_eq!(
        stato.istantanea()["bus"].dispositivi["1"].stato,
        Collegamento::Ok
    );
    assert!(!u.assente());
    assert_eq!(u.intervallo_adesso(), Duration::from_millis(1000));
}

#[test]
fn le_durate_brevi() {
    assert_eq!(durata_breve(Duration::from_secs(40)), "40 s");
    assert_eq!(durata_breve(Duration::from_secs(12 * 60)), "12 min");
    assert_eq!(
        durata_breve(Duration::from_secs(14 * 3600 + 5 * 60)),
        "14 h 5 min"
    );
}

/// `tolerance_rounds` (21-11-2026): within the tolerance a lost reply leaves
/// the last value, `Uncertain`; past it, `Bad`; an answer starts the count
/// again.
#[tokio::test(start_paused = true)]
async fn a_lost_reply_within_the_tolerance_keeps_the_last_value() {
    let db = db_con(&[tag("a", "u16")], &[]).await;
    let regs = vec![mappa("a", 0, AreaModbus::Holding)];
    let mut dev = Finto::default();
    dev.registri.insert(0, 7);
    let mut tol = Tolerance::new(2);
    let mut giro = async |dev: &mut Finto, tol: &mut Tolerance| {
        let m = prepara(&db, &regs).await;
        leggi_giro(
            dev,
            &db,
            &m,
            OrdineModbus::Abcd,
            T,
            &mut Errori::default(),
            "prova",
            &[],
            0,
            tol,
        )
        .await
        .unwrap();
        val(&db, "a").await
    };
    assert_eq!(
        giro(&mut dev, &mut tol).await,
        (TagValue::Int(7), TagQuality::Good)
    );
    dev.mute.insert(0);
    assert_eq!(
        giro(&mut dev, &mut tol).await,
        (TagValue::Int(7), TagQuality::Uncertain)
    );
    assert_eq!(
        giro(&mut dev, &mut tol).await,
        (TagValue::Int(7), TagQuality::Uncertain)
    );
    assert_eq!(
        giro(&mut dev, &mut tol).await.1,
        TagQuality::Bad,
        "past the tolerance"
    );
    dev.mute.clear();
    assert_eq!(
        giro(&mut dev, &mut tol).await,
        (TagValue::Int(7), TagQuality::Good)
    );
    dev.mute.insert(0);
    assert_eq!(
        giro(&mut dev, &mut tol).await.1,
        TagQuality::Uncertain,
        "the count starts again"
    );
}

/// Zero tolerance is the behaviour before the field: one lost reply, `Bad`.
#[tokio::test(start_paused = true)]
async fn without_tolerance_a_lost_reply_is_bad_at_once() {
    let db = db_con(&[tag("a", "u16")], &[]).await;
    let regs = vec![mappa("a", 0, AreaModbus::Holding)];
    let mut dev = Finto::default();
    dev.registri.insert(0, 7);
    let mut tol = Tolerance::default();
    let m = prepara(&db, &regs).await;
    leggi_giro(
        &mut dev,
        &db,
        &m,
        OrdineModbus::Abcd,
        T,
        &mut Errori::default(),
        "prova",
        &[],
        0,
        &mut tol,
    )
    .await
    .unwrap();
    dev.mute.insert(0);
    leggi_giro(
        &mut dev,
        &db,
        &m,
        OrdineModbus::Abcd,
        T,
        &mut Errori::default(),
        "prova",
        &[],
        0,
        &mut tol,
    )
    .await
    .unwrap();
    assert_eq!(val(&db, "a").await.1, TagQuality::Bad);
}

/// A session that falls (a Solarman stick closes TCP every ~30 min) is one
/// missed round within the tolerance (decision of the maintainer, 21-11-2026):
/// the tags stay uncertain, and go `Bad` only past it. Zero tolerance: `Bad`.
#[tokio::test(start_paused = true)]
async fn a_dropped_session_is_one_round_of_the_tolerance() {
    let db = db_con(&[tag("a", "u16")], &[]).await;
    let regs = vec![mappa("a", 0, AreaModbus::Holding)];
    let mut dev = Finto::default();
    dev.registri.insert(0, 7);
    let mut u = vec![Unita {
        tolerance: Tolerance::new(2),
        ..Unita::da(&disp(1, regs.clone()), 1000)
    }];
    let m = prepara(&db, &regs).await;
    leggi_giro(
        &mut dev,
        &db,
        &m,
        OrdineModbus::Abcd,
        T,
        &mut Errori::default(),
        "prova",
        &[],
        0,
        &mut u[0].tolerance,
    )
    .await
    .unwrap();
    assert_eq!(val(&db, "a").await, (TagValue::Int(7), TagQuality::Good));
    caduta_con_tolleranza(&db, &mut u).await;
    assert_eq!(
        val(&db, "a").await,
        (TagValue::Int(7), TagQuality::Uncertain),
        "one drop: uncertain"
    );
    caduta_con_tolleranza(&db, &mut u).await;
    caduta_con_tolleranza(&db, &mut u).await;
    assert_eq!(val(&db, "a").await.1, TagQuality::Bad, "past the tolerance");

    let mut senza = vec![Unita::da(&disp(1, regs.clone()), 1000)];
    let db2 = db_con(&[tag("a", "u16")], &[]).await;
    let m2 = prepara(&db2, &regs).await;
    leggi_giro(
        &mut dev,
        &db2,
        &m2,
        OrdineModbus::Abcd,
        T,
        &mut Errori::default(),
        "prova",
        &[],
        0,
        &mut senza[0].tolerance,
    )
    .await
    .unwrap();
    caduta_con_tolleranza(&db2, &mut senza).await;
    assert_eq!(
        val(&db2, "a").await.1,
        TagQuality::Bad,
        "zero tolerance: Bad at once, as before"
    );
}

/// The recovery line says how long an error answer lasted, not «0 s»
/// (collaudo of 2.26.0-rc.23).
#[tokio::test(start_paused = true)]
async fn the_recovery_of_an_error_says_how_long_it_lasted() {
    let mut e = Errori::default();
    assert!(e.errore("blocco@0"));
    tokio::time::advance(Duration::from_secs(11)).await;
    let d = e.risposta("blocco@0").unwrap();
    assert!(d >= Duration::from_secs(11), "{d:?}");
}

#[test]
fn the_line_says_what_happens_to_the_tags() {
    assert_eq!(destino_dei_tag(0), "Bad");
    assert_eq!(destino_dei_tag(3), "incerti per 3 giri, poi Bad");
}

/// The test read of the IDE goes into the running session, between two rounds,
/// on the connection the bus already has (05-12-2026, plan
/// docs/plans/2026-12-05-valori-live-dei-dispositivi.md, phase 1). No tag is
/// written: «c» has no tag.
#[tokio::test(start_paused = true)]
async fn a_test_read_goes_through_the_running_session() {
    use crate::test_read::{Job, RowResult, TestRead, TestRow};
    let db = db_con(&[tag("a", "u16")], &[]).await;
    let mut dev = Finto::default();
    dev.per_unita.insert((7, 3), 2350);
    dev.per_unita.insert((7, 4), 0b1000);
    dev.eccezioni.insert(40);
    let mut unita = vec![Unita::da(
        &disp(1, vec![mappa("a", 0, AreaModbus::Holding)]),
        60_000,
    )];
    let stato = StatoSorgenti::new();
    let (_wtx, wrx) = mpsc::channel(4);
    let wrx = Mutex::new(wrx);
    let (ttx, trx) = mpsc::channel::<Job>(4);
    let trx = Mutex::new(trx);
    let cancel = CancellationToken::new();
    let c = cancel.clone();
    let row = |address: u16, formato: Option<&str>, bit: Option<u8>, scale: f64| TestRow {
        area: AreaModbus::Holding,
        address,
        formato: formato.map(str::to_string),
        bit,
        scale,
        testi: None,
    };
    let ask = async move {
        let (reply, answer) = tokio::sync::oneshot::channel();
        let req = TestRead {
            unit_id: 7,
            ordine: OrdineModbus::Abcd,
            timeout_ms: 100,
            rows: vec![
                row(3, Some("u16"), None, 0.01),
                row(4, None, Some(3), 1.0),
                row(40, Some("u16"), None, 1.0),
            ],
        };
        ttx.send((req, reply)).await.unwrap();
        let out = answer.await.unwrap().unwrap();
        c.cancel();
        out
    };
    let (r, out) = tokio::join!(
        sessione(
            dev,
            "bus",
            &mut unita,
            &db,
            &stato,
            &wrx,
            Some(&trx),
            &cancel
        ),
        ask
    );
    r.unwrap();
    assert_eq!(
        out[0],
        RowResult {
            value: Some(TagValue::Float(23.5)),
            error: None
        }
    );
    assert_eq!(out[1].value, Some(TagValue::Bool(true)));
    assert!(
        out[2]
            .error
            .as_deref()
            .unwrap()
            .contains("Illegal data address"),
        "{:?}",
        out[2]
    );
    assert!(db.get("c").await.is_none(), "a test read writes no tag");
}

// ── host_tag and reconnect_max_s (09-12-2026, power-cycle bench) ─────────────

/// A Modbus TCP slave on `ip:port` that answers each «read holding registers»
/// with `value` in every register.
async fn slave_on(ip: &str, port: u16, value: u16) -> u16 {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let l = tokio::net::TcpListener::bind((ip, port)).await.unwrap();
    let port = l.local_addr().unwrap().port();
    tokio::spawn(async move {
        loop {
            let Ok((mut c, _)) = l.accept().await else {
                return;
            };
            tokio::spawn(async move {
                let mut h = [0u8; 12];
                while c.read_exact(&mut h).await.is_ok() {
                    let (unit, fc) = (h[6], h[7]);
                    let qty = u16::from_be_bytes([h[10], h[11]]);
                    let mut out = vec![h[0], h[1], 0, 0];
                    out.extend_from_slice(&(3 + 2 * qty).to_be_bytes());
                    out.extend_from_slice(&[unit, fc, (2 * qty) as u8]);
                    for _ in 0..qty {
                        out.extend_from_slice(&value.to_be_bytes());
                    }
                    if c.write_all(&out).await.is_err() {
                        return;
                    }
                }
            });
        }
    });
    port
}

async fn wait_for(db: &TagDb, id: &str, want: f64) -> bool {
    for _ in 0..80 {
        if let Some(s) = db.get(id).await {
            if s.quality == TagQuality::Good && matches!(s.value, TagValue::Float(v) if v == want) {
                return true;
            }
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    false
}

#[tokio::test]
async fn host_tag_moves_the_session_to_another_device() {
    let port = slave_on("127.0.0.1", 0, 111).await;
    // The same port on another loopback address: only the host changes.
    slave_on("127.0.0.2", port, 222).await;
    let cfg: ModbusTcpConfig = serde_json::from_value(serde_json::json!({
        "id": "dut", "host": "", "port": port, "host_tag": "dut.ip",
        "reconnect_max_s": 1, "poll_interval_ms": 100,
        "registers": [{ "tag": "dut.counter", "address": 0 }],
    }))
    .unwrap();
    let db = Arc::new(TagDb::new(256));
    db.ingest(
        "dut.ip".into(),
        TagValue::Str("127.0.0.1".into()),
        TagQuality::Good,
    )
    .await;
    let cancel = CancellationToken::new();
    let task = tokio::spawn(run(
        cfg,
        db.clone(),
        Arc::new(TagWriteBus::new()),
        Arc::new(StatoSorgenti::new()),
        cancel.clone(),
    ));
    assert!(
        wait_for(&db, "dut.counter", 111.0).await,
        "the first device is read"
    );
    db.ingest(
        "dut.ip".into(),
        TagValue::Str("127.0.0.2".into()),
        TagQuality::Good,
    )
    .await;
    assert!(
        wait_for(&db, "dut.counter", 222.0).await,
        "the new address is read"
    );
    cancel.cancel();
    task.await.unwrap();
}

#[tokio::test]
async fn an_empty_address_waits_for_host_tag() {
    let port = slave_on("127.0.0.1", 0, 7).await;
    let cfg: ModbusTcpConfig = serde_json::from_value(serde_json::json!({
        "id": "dut", "host": "", "port": port, "host_tag": "dut.ip",
        "reconnect_max_s": 1, "poll_interval_ms": 100,
        "registers": [{ "tag": "dut.counter", "address": 0 }],
    }))
    .unwrap();
    let db = Arc::new(TagDb::new(256));
    let cancel = CancellationToken::new();
    let task = tokio::spawn(run(
        cfg,
        db.clone(),
        Arc::new(TagWriteBus::new()),
        Arc::new(StatoSorgenti::new()),
        cancel.clone(),
    ));
    tokio::time::sleep(Duration::from_millis(300)).await;
    db.ingest(
        "dut.ip".into(),
        TagValue::Str("127.0.0.1".into()),
        TagQuality::Good,
    )
    .await;
    // With the ceiling of 1 s the source tries again soon, and reads.
    assert!(wait_for(&db, "dut.counter", 7.0).await);
    cancel.cancel();
    task.await.unwrap();
}
