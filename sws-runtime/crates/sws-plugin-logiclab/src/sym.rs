//! The symbol table of a LogicLab PLC (`PLC.sym.xml`), as far as the source
//! needs it: the address and the type of every variable, by name.
//!
//! Measured on the PLX800 with LLExec 3.2.46 (30-11-2026): `DataRelocation`
//! is `none` and `Addr` is the true address in the process of LLExec; the
//! globals are `GlobalVars/Var`, the locals of a program `Programs/Prog/Var`;
//! names are upper case (`Name`), `OrigName` keeps the case of the source.

use std::collections::{HashMap, HashSet};

/// A scalar IEC type the source can read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IecType {
    Bool,
    Sint,
    Usint,
    Byte,
    Int,
    Uint,
    Word,
    Dint,
    Udint,
    Dword,
    Lint,
    Ulint,
    Lword,
    Real,
    Lreal,
    /// Milliseconds in 32 bits (measured).
    Time,
    /// A STRING of `n` characters: `n + 1` bytes, closed by a zero (measured).
    Str(u32),
}

impl IecType {
    pub fn parse(ty: &str, length: Option<u32>) -> Option<IecType> {
        Some(match ty {
            "BOOL" => IecType::Bool,
            "SINT" => IecType::Sint,
            "USINT" => IecType::Usint,
            "BYTE" => IecType::Byte,
            "INT" => IecType::Int,
            "UINT" => IecType::Uint,
            "WORD" => IecType::Word,
            "DINT" => IecType::Dint,
            "UDINT" => IecType::Udint,
            "DWORD" => IecType::Dword,
            "LINT" => IecType::Lint,
            "ULINT" => IecType::Ulint,
            "LWORD" => IecType::Lword,
            "REAL" => IecType::Real,
            "LREAL" => IecType::Lreal,
            "TIME" => IecType::Time,
            "STRING" => IecType::Str(length.unwrap_or(80)),
            _ => return None,
        })
    }

    /// Bytes in memory.
    pub fn size(self) -> u32 {
        match self {
            IecType::Bool | IecType::Sint | IecType::Usint | IecType::Byte => 1,
            IecType::Int | IecType::Uint | IecType::Word => 2,
            IecType::Dint | IecType::Udint | IecType::Dword | IecType::Real | IecType::Time => 4,
            IecType::Lint | IecType::Ulint | IecType::Lword | IecType::Lreal => 8,
            IecType::Str(n) => n + 1,
        }
    }
}

/// A variable of the table.
#[derive(Debug, Clone, PartialEq)]
pub struct Var {
    pub addr: u64,
    pub ty: IecType,
    /// Elements of a one-dimension array (`Dims`), 1 for a scalar.
    pub dims: u32,
}

#[derive(Debug, Default)]
pub struct SymTable {
    pub code_id: String,
    /// Upper-case name → variable. Locals as `PROGRAM.VAR`.
    pub vars: HashMap<String, Var>,
    /// Upper-case names of the variables on a data block that LLExec puts in
    /// memory it gets at each start (stack, heap): their `Addr` is the one of
    /// the start before the download, so they are not read.
    pub moving: HashSet<String>,
}

/// The 4 GiB window of the areas that the LLExec configuration fixes (DATA,
/// RETAIN, code, data blocks: on the PLX800 all in `0x7F75_xxxx_xxxx`).
/// Measured on 01-12-2026: the blocks 60040, 60041, 60200 and 60311 are at
/// `0xFFFF_xxxx_xxxx` in `PLC.sym.xml` and give EFAULT, or other bytes, after
/// a restart of LLExec (`DbRelocation="patch"`).
fn same_window(a: u64, b: u64) -> bool {
    a >> 32 == b >> 32
}

fn parse_addr(s: &str) -> Option<u64> {
    u64::from_str_radix(
        s.trim().trim_start_matches("0x").trim_start_matches("0X"),
        16,
    )
    .ok()
}

fn var_of(n: roxmltree::Node) -> Option<Var> {
    let ty = IecType::parse(
        n.attribute("Type")?,
        n.attribute("length").and_then(|l| l.parse().ok()),
    )?;
    let addr = parse_addr(n.attribute("Addr")?)?;
    if addr == 0 {
        return None;
    }
    let dims = n
        .attribute("Dims")
        .and_then(|d| d.parse().ok())
        .unwrap_or(1);
    Some(Var { addr, ty, dims })
}

impl SymTable {
    pub fn parse(xml: &str) -> Result<SymTable, String> {
        let doc = roxmltree::Document::parse(xml).map_err(|e| format!("PLC.sym.xml: {e}"))?;
        let root = doc.root_element();
        if root.attribute("isBigEndian") == Some("true") {
            return Err("a big-endian PLC is not supported".into());
        }
        if root
            .attribute("DataRelocation")
            .is_some_and(|r| r != "none")
        {
            return Err(format!(
                "DataRelocation {:?} is not supported",
                root.attribute("DataRelocation")
            ));
        }
        let mut t = SymTable {
            code_id: root.attribute("CodeId").unwrap_or("").to_string(),
            ..Default::default()
        };
        // The DATA area: the first global that is not on a data block.
        let data_base = root
            .descendants()
            .filter(|v| v.has_tag_name("Var") && v.attribute("OnDataBlock") != Some("true"))
            .filter(|v| {
                v.attribute("Attribs")
                    .is_none_or(|a| !a.contains("relative"))
            })
            .filter_map(|v| v.attribute("Addr").and_then(parse_addr))
            .find(|&a| a != 0);
        let fixed = |v: &roxmltree::Node, var: &Var| {
            v.attribute("OnDataBlock") != Some("true")
                || data_base.is_some_and(|d| same_window(d, var.addr))
        };
        for child in root.children().filter(|c| c.is_element()) {
            match child.tag_name().name() {
                "GlobalVars" => {
                    for v in child.children().filter(|c| c.has_tag_name("Var")) {
                        if let (Some(name), Some(var)) = (v.attribute("Name"), var_of(v)) {
                            if fixed(&v, &var) {
                                t.vars.entry(name.to_ascii_uppercase()).or_insert(var);
                            } else {
                                t.moving.insert(name.to_ascii_uppercase());
                            }
                        }
                    }
                }
                "Programs" => {
                    for p in child.children().filter(|c| c.has_tag_name("Prog")) {
                        let Some(pn) = p.attribute("Name") else {
                            continue;
                        };
                        for v in p.descendants().filter(|c| c.has_tag_name("Var")) {
                            if let (Some(name), Some(var)) = (v.attribute("Name"), var_of(v)) {
                                t.vars
                                    .insert(format!("{pn}.{name}").to_ascii_uppercase(), var);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        Ok(t)
    }

    /// A symbol of the project (`cnt`, `main.swsReal`, `arr[3]`) → address and
    /// type of the scalar. Arrays count from 0 (`Dims` says only how many).
    pub fn resolve(&self, symbol: &str) -> Option<(u64, IecType)> {
        let s = symbol.trim().to_ascii_uppercase();
        let (name, index) = match s.strip_suffix(']').and_then(|x| x.split_once('[')) {
            Some((n, i)) => (n.to_string(), Some(i.trim().parse::<u32>().ok()?)),
            None => (s, None),
        };
        let v = self.vars.get(&name)?;
        match index {
            None => Some((v.addr, v.ty)),
            Some(i) if i < v.dims => Some((v.addr + u64::from(i) * u64::from(v.ty.size()), v.ty)),
            Some(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = r#"<?xml version="1.0"?>
<LLSymbolTable CodeId="0x34DA69E4" DataRelocation="none" is64bit="true" isBigEndian="false">
 <GlobalVars>
  <Var Name="CNT" OrigName="cnt" Type="INT" Addr="0x7F7571000014"/>
  <Var Name="ARR" OrigName="arr" Type="INT" Addr="0x7F757100005A" Dims="10"/>
  <Var Name="X" Type="PLC_STATUS" Addr="0x7F758100B2C8"/>
  <Var Name="SYSTIMER" Type="UDINT" Addr="0x7F758100B2C8" OnDataBlock="true"/>
  <Var Name="SYSALARMCOUNT" Type="UINT" Addr="0xFFFFBAC11528" OnDataBlock="true"/>
 </GlobalVars>
 <Programs>
  <Prog Name="MAIN">
   <Var Name="SWSREAL" Type="REAL" Addr="0x7F7571000030"/>
   <Var Name="SWSSTRING" Type="STRING" Addr="0x7F7571000044" length="20"/>
  </Prog>
 </Programs>
</LLSymbolTable>"#;

    #[test]
    fn resolves_globals_locals_and_arrays() {
        let t = SymTable::parse(XML).unwrap();
        assert_eq!(t.code_id, "0x34DA69E4");
        assert_eq!(t.resolve("cnt"), Some((0x7F7571000014, IecType::Int)));
        assert_eq!(
            t.resolve("main.swsReal"),
            Some((0x7F7571000030, IecType::Real))
        );
        assert_eq!(
            t.resolve("Main.SwsString"),
            Some((0x7F7571000044, IecType::Str(20)))
        );
        assert_eq!(
            t.resolve("arr[3]"),
            Some((0x7F757100005A + 6, IecType::Int))
        );
        assert_eq!(t.resolve("arr[10]"), None);
        assert_eq!(t.resolve("x"), None, "a type the source cannot read");
        assert_eq!(t.resolve("nope"), None);
    }

    #[test]
    fn refuses_data_blocks_outside_the_fixed_areas() {
        let t = SymTable::parse(XML).unwrap();
        assert_eq!(
            t.resolve("sysTimer"),
            Some((0x7F758100B2C8, IecType::Udint))
        );
        assert_eq!(t.resolve("sysAlarmCount"), None);
        assert!(t.moving.contains("SYSALARMCOUNT"));
    }

    #[test]
    fn refuses_what_it_cannot_read() {
        assert!(SymTable::parse(r#"<LLSymbolTable isBigEndian="true"/>"#).is_err());
        assert!(SymTable::parse(r#"<LLSymbolTable DataRelocation="patch"/>"#).is_err());
    }
}
