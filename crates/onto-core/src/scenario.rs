//! Declarative one-level what-if overlays. There is deliberately no writer or merge operation.
use crate::{model::*, score, units};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scenario {
    pub inquiry: InquiryId,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub set: Vec<Set>,
    #[serde(default)]
    pub weight: Vec<Weight>,
    #[serde(default)]
    pub link: Vec<Toggle>,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Set {
    pub option: ItemId,
    pub criterion: ItemId,
    pub value: toml::Value,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Weight {
    pub criterion: ItemId,
    pub value: f64,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Toggle {
    pub id: LinkId,
    pub active: bool,
}
#[derive(Debug, Serialize)]
pub struct Difference {
    pub inquiry: InquiryId,
    pub note: String,
    pub changed: Vec<(RankRange, RankRange)>,
    pub disabled_links: Vec<LinkId>,
    pub chains_before: usize,
    pub chains_after: usize,
}

pub fn parse_file(raw: &str) -> Result<Scenario, String> {
    let s: Scenario = toml::from_str(raw).map_err(|e| e.to_string())?;
    if s.set.len() + s.weight.len() + s.link.len() > 12 {
        return Err("at most 12 overrides".into());
    }
    Ok(s)
}
pub fn evaluate(base: &State, s: &Scenario) -> Result<Difference, String> {
    if !base.inquiries.contains_key(&s.inquiry) {
        return Err(format!("missing inquiry {}", s.inquiry));
    }
    if s.set.len() + s.weight.len() + s.link.len() > 12 {
        return Err("at most 12 overrides".into());
    }
    let mut state = base.clone();
    let check = |id: &ItemId| -> Result<(), String> {
        if !base.items.get(id).is_some_and(|i| i.inquiry == s.inquiry)
            || !base.criteria.contains_key(id)
        {
            return Err(format!("missing criterion {id}"));
        }
        Ok(())
    };
    for o in &s.set {
        check(&o.criterion)?;
        if !base
            .items
            .get(&o.option)
            .is_some_and(|it| it.slot == "option" && it.inquiry == s.inquiry)
        {
            return Err(format!("missing option {}", o.option));
        }
        let value = match &o.value {
            toml::Value::Integer(v) => CellValue::Number { v: *v as f64 },
            toml::Value::Float(v) if v.is_finite() => CellValue::Number { v: *v },
            toml::Value::String(t) if t == "unknown" => CellValue::Unknown,
            toml::Value::String(t) => units::parse_measure(t).map_err(|e| e.to_string())?,
            _ => return Err("invalid set value".into()),
        };
        if matches!(value, CellValue::Measure { .. })
            && score::numeric(&value, &state.criteria[&o.criterion]).is_none()
        {
            return Err("unit mismatch".into());
        }
        state.cells.insert(
            (o.option.clone(), o.criterion.clone()),
            Cell {
                option: o.option.clone(),
                criterion: o.criterion.clone(),
                value,
                statement: None,
            },
        );
    }
    for w in &s.weight {
        check(&w.criterion)?;
        if !w.value.is_finite() || w.value < 0. {
            return Err("invalid weight".into());
        }
        if let Some(c) = state.criteria.get_mut(&w.criterion) {
            c.weight = w.value;
        }
    }
    for t in &s.link {
        let link = base
            .links
            .get(&t.id)
            .ok_or_else(|| format!("missing link {}", t.id))?;
        if t.active {
            state.links.insert(t.id.clone(), link.clone());
        } else {
            state.links.remove(&t.id);
        }
    }
    let before = score::rank(base, &s.inquiry, &[]);
    let after = score::rank(&state, &s.inquiry, &[]);
    let changed = before
        .into_iter()
        .filter_map(|a| {
            after
                .iter()
                .find(|b| b.option == a.option && **b != a)
                .cloned()
                .map(|b| (a, b))
        })
        .collect();
    Ok(Difference {
        inquiry: s.inquiry.clone(),
        note: s.note.clone(),
        changed,
        disabled_links: base
            .links
            .keys()
            .filter(|k| !state.links.contains_key(*k))
            .cloned()
            .collect(),
        chains_before: crate::causal::report(base).chains.len(),
        chains_after: crate::causal::report(&state).chains.len(),
    })
}
pub fn named(root: &Path, base: &State, name: &str) -> Result<Difference, String> {
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
    {
        return Err("invalid scenario name".into());
    }
    let dir = root.join("scenarios");
    let read = |p: &Path| -> Result<Scenario, String> {
        let meta = fs::symlink_metadata(p).map_err(|e| e.to_string())?;
        if !meta.is_file() || meta.len() > 65536 {
            return Err("scenario must be a regular TOML file under 64 KiB".into());
        }
        parse_file(&fs::read_to_string(p).map_err(|e| e.to_string())?)
    };
    if fs::symlink_metadata(&dir)
        .map_err(|e| e.to_string())?
        .file_type()
        .is_symlink()
    {
        return Err("symlinked scenario directory".into());
    }
    let scenario = read(&dir.join(format!("{name}.toml")))?;
    let mut n = 0;
    for entry in fs::read_dir(dir).map_err(|e| e.to_string())? {
        let p = entry.map_err(|e| e.to_string())?.path();
        if p.extension().is_some_and(|x| x == "toml") && read(&p)?.inquiry == scenario.inquiry {
            n += 1;
            if n > 5 {
                return Err("at most five scenarios per inquiry".into());
            }
        }
    }
    evaluate(base, &scenario)
}
