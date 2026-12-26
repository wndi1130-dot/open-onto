//! Offline v1.1 regression measurements. Takes only copied vaults. Replay
//! writes into a fresh output vault, never back into the input ledger.
#![forbid(unsafe_code)]
use onto_core::{extract, model::*, state, store::Store, view};
use serde::Deserialize;
use serde_json::json;
use std::{collections::BTreeSet, error::Error, fs, hint::black_box, path::Path, time::Instant};

#[derive(Deserialize)]
struct Question {
    id: String,
    query: String,
    gold_docs: BTreeSet<String>,
}

fn replay(source: &Path, dest: &Path) -> Result<(), Box<dyn Error>> {
    if dest.exists() {
        return Err("replay destination must be new".into());
    }
    let raw = source.join("raw");
    let batches = fs::read_to_string(source.join("ledger/events.jsonl"))?;
    let output = Store::open(dest)?;
    let mut s = State::default();
    let mut merged = Vec::new();
    let mut entity_count = 0;
    for line in batches.lines().filter(|line| !line.is_empty()) {
        let mut batch: Batch = serde_json::from_str(line)?;
        for event in &batch.events {
            match event {
                Event::Source(src) => {
                    let hash = &src.text_sha256;
                    if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                        return Err("bad text hash".into());
                    }
                    let path = format!("{hash}.txt");
                    let body = fs::read(raw.join(&path))?;
                    if onto_core::store::sha256_hex(&body) != *hash {
                        return Err("text hash mismatch".into());
                    }
                    fs::write(dest.join("raw").join(path), body)?;
                }
                Event::Entity(_) => entity_count += 1,
                _ => {}
            }
        }
        extract::link_existing_entities(&s, &mut batch.events);
        state::apply(&mut s, &batch)?;
        merged.push(batch);
    }
    output.append_fast(&merged)?;
    println!(
        "{}",
        json!({"before":entity_count,"after":s.entities.len(),"statements":s.statements.len(),"links":s.links.len()})
    );
    Ok(())
}

fn recall(root: &Path, file: &Path) -> Result<(), Box<dyn Error>> {
    let store = Store::open_existing(root)?;
    let s = store.load_state()?;
    let questions: Vec<Question> = serde_json::from_slice(&fs::read(file)?)?;
    for (mode, hop, ppr) in [
        ("bm25", false, false),
        ("one_hop", true, false),
        ("ppr", false, true),
    ] {
        for q in &questions {
            let hits = store.search_ranked(&q.query, 5, hop, ppr)?;
            let mut docs = Vec::new();
            for hit in &hits {
                if let Some(src) = hit.source_id.as_ref().and_then(|id| s.sources.get(id)) {
                    docs.push(src.title.clone());
                }
            }
            let matched = q.gold_docs.iter().filter(|doc| docs.contains(doc)).count();
            println!(
                "{}",
                json!({"mode":mode,"id":q.id,"hits":docs,"matched":matched,"n":q.gold_docs.len()})
            );
        }
    }
    Ok(())
}

fn timing(root: &Path, query: &str) -> Result<(), Box<dyn Error>> {
    let store = Store::open_existing(root)?;
    for mode in ["bm25", "ppr", "view"] {
        for iteration in 0..=10 {
            let prior = store.timings();
            let start = Instant::now();
            if mode == "view" {
                let (s, hits) = view::context(&store, query, None, false)?;
                let dossier = view::expert(&s, query, None, &hits);
                black_box(serde_json::to_vec(&dossier)?);
            } else {
                let hits = store.search_ranked(query, 10, false, mode == "ppr")?;
                if hits.is_empty() {
                    return Err("benchmark query returned no hits".into());
                }
                black_box(hits);
            }
            let elapsed = start.elapsed().as_micros();
            let t = store.timings();
            println!(
                "{}",
                json!({"mode":mode,"i":iteration,"elapsed_us":elapsed,
                "fts_us":t.fts_us-prior.fts_us,"graph_us":t.graph_us-prior.graph_us,
                "nodes":t.graph_nodes,"folds":t.folded_batches-prior.folded_batches})
            );
        }
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [mode, path, input] = args.as_slice() else {
        return Err(
            "expected replay INPUT NEW_VAULT, recall VAULT QUESTIONS, or timing VAULT QUERY".into(),
        );
    };
    match mode.as_str() {
        "replay" => replay(Path::new(path), Path::new(input)),
        "recall" => recall(Path::new(path), Path::new(input)),
        "timing" => timing(Path::new(path), input),
        _ => Err("unknown measurement".into()),
    }
}
