//! Curation core: scoring + greedy diverse selection.

use crate::json::{escape, Json};
use std::collections::BTreeSet;

pub const DEMO_JSON: &str = r#"{"limit": 6, "pieces": [{"name": "Panela de Barro Preto", "technique": "ceramics", "material": "clay", "region": "Southeast", "year": 1988, "condition": 92, "rarity": 78, "story": 90}, {"name": "Rede de Renda de Bilro", "technique": "lace", "material": "cotton thread", "region": "Northeast", "year": 1975, "condition": 84, "rarity": 88, "story": 95}, {"name": "Cesto de Palha Trancada", "technique": "basketry", "material": "straw", "region": "North", "year": 2001, "condition": 96, "rarity": 55, "story": 70}, {"name": "Viola de Cocho", "technique": "luthiery", "material": "wood", "region": "Midwest", "year": 1962, "condition": 71, "rarity": 93, "story": 97}, {"name": "Manto de Penas Cerimonial", "technique": "featherwork", "material": "feathers", "region": "North", "year": 1948, "condition": 63, "rarity": 99, "story": 98}, {"name": "Azulejo Pintado a Mao", "technique": "ceramics", "material": "glazed clay", "region": "South", "year": 1995, "condition": 98, "rarity": 60, "story": 66}, {"name": "Boneca de Pano da Feira", "technique": "dollmaking", "material": "fabric", "region": "Northeast", "year": 2010, "condition": 99, "rarity": 40, "story": 58}, {"name": "Escultura em Pedra-Sabao", "technique": "stone carving", "material": "soapstone", "region": "Southeast", "year": 1979, "condition": 88, "rarity": 82, "story": 84}]}"#;
pub const REFERENCE_YEAR: i64 = 2026;

#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    pub name: String,
    pub technique: String,
    pub material: String,
    pub region: String,
    pub year: i64,
    pub condition: f64,
    pub rarity: f64,
    pub story: f64,
}

#[derive(Debug, Clone)]
pub struct Selected {
    pub piece: Piece,
    pub score: f64,
    pub effective: f64,
}

#[derive(Debug, Clone)]
pub struct Curation {
    pub selected: Vec<Selected>,
    pub total_pieces: usize,
    pub avg_score: f64,
    pub techniques: usize,
}

fn clamp100(v: f64) -> f64 { v.clamp(0.0, 100.0) }

/// Base score: condition 35%, rarity 30%, story 20%, age 15%.
pub fn base_score(p: &Piece) -> f64 {
    let age = (REFERENCE_YEAR - p.year).clamp(0, 150) as f64;
    let age_score = (age / 1.5).min(100.0);
    clamp100(0.35 * clamp100(p.condition) + 0.30 * clamp100(p.rarity)
        + 0.20 * clamp100(p.story) + 0.15 * age_score)
}

pub fn parse_input(input: &Json) -> Result<(usize, Vec<Piece>), String> {
    let arr = input.get("pieces").and_then(|v| v.as_arr())
        .ok_or_else(|| "expected {\"pieces\":[...]}".to_string())?;
    if arr.is_empty() { return Err("pieces must not be empty".to_string()); }
    let limit = input.get("limit").and_then(|v| v.as_f64()).unwrap_or(6.0);
    if limit < 1.0 { return Err("limit must be at least 1".to_string()); }
    let mut pieces = Vec::new();
    for (i, item) in arr.iter().enumerate() {
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        let technique = item.get("technique").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        if name.is_empty() || technique.is_empty() {
            return Err(format!("piece {} needs a non-empty name and technique", i + 1));
        }
        pieces.push(Piece {
            name,
            technique,
            material: item.get("material").and_then(|v| v.as_str()).unwrap_or("").trim().to_string(),
            region: item.get("region").and_then(|v| v.as_str()).unwrap_or("").trim().to_string(),
            year: item.get("year").and_then(|v| v.as_f64()).unwrap_or(REFERENCE_YEAR as f64) as i64,
            condition: item.get("condition").and_then(|v| v.as_f64()).unwrap_or(50.0),
            rarity: item.get("rarity").and_then(|v| v.as_f64()).unwrap_or(50.0),
            story: item.get("story").and_then(|v| v.as_f64()).unwrap_or(50.0),
        });
    }
    Ok(((limit as usize).min(pieces.len()), pieces))
}

/// Greedy selection with diversity bonuses: new technique +8,
/// new region +5, new material +3 over the base score.
pub fn curate(limit: usize, pieces: &[Piece]) -> Curation {
    let mut remaining: Vec<usize> = (0..pieces.len()).collect();
    let mut selected: Vec<Selected> = Vec::new();
    let mut techniques: BTreeSet<String> = BTreeSet::new();
    let mut regions: BTreeSet<String> = BTreeSet::new();
    let mut materials: BTreeSet<String> = BTreeSet::new();
    while selected.len() < limit.min(pieces.len()) && !remaining.is_empty() {
        let mut best: Option<(usize, f64, f64)> = None; // (index in remaining, effective, base)
        for (pos, &idx) in remaining.iter().enumerate() {
            let p = &pieces[idx];
            let base = base_score(p);
            let mut eff = base;
            if !techniques.contains(&p.technique) { eff += 8.0; }
            if !p.region.is_empty() && !regions.contains(&p.region) { eff += 5.0; }
            if !p.material.is_empty() && !materials.contains(&p.material) { eff += 3.0; }
            let better = match best {
                None => true,
                Some((bpos, beff, bbase)) => {
                    eff > beff + 1e-9
                        || ((eff - beff).abs() <= 1e-9
                            && (base > bbase + 1e-9
                                || ((base - bbase).abs() <= 1e-9
                                    && p.name < pieces[remaining[bpos]].name)))
                }
            };
            if better { best = Some((pos, eff, base)); }
        }
        let (pos, eff, base) = best.unwrap();
        let idx = remaining.remove(pos);
        let p = pieces[idx].clone();
        techniques.insert(p.technique.clone());
        if !p.region.is_empty() { regions.insert(p.region.clone()); }
        if !p.material.is_empty() { materials.insert(p.material.clone()); }
        selected.push(Selected { piece: p, score: base, effective: eff });
    }
    let avg = if selected.is_empty() { 0.0 }
        else { selected.iter().map(|s| s.score).sum::<f64>() / selected.len() as f64 };
    Curation { techniques: techniques.len(), avg_score: avg, total_pieces: pieces.len(), selected }
}

pub fn note_key(score: f64) -> &'static str {
    if score >= 78.0 { "note_a" } else if score >= 65.0 { "note_b" } else { "note_c" }
}

pub fn result_json(curation: &Curation, input: &Json) -> String {
    let items: Vec<String> = curation.selected.iter().map(|s| {
        let p = &s.piece;
        format!("{{\"title\":\"{}\",\"meta\":\"{} · {} · {} · {}\",\"value\":\"{:.1}\",\"note\":\"{}\"}}",
            escape(&p.name), escape(&p.technique), escape(&p.material), escape(&p.region),
            p.year, s.score, note_key(s.score))
    }).collect();
    format!("{{\"ok\":true,\"agente\":\"ara1355\",\"metrics\":[\"{}\",\"{:.1}\",\"{}\"],\"items\":[{}],\"input\":{}}}",
        curation.selected.len(), curation.avg_score, curation.techniques,
        items.join(","), input.to_string_compact())
}

pub fn demo() -> Result<(Curation, Json), String> {
    let input = crate::json::parse(DEMO_JSON)?;
    let (limit, pieces) = parse_input(&input)?;
    Ok((curate(limit, &pieces), input))
}

pub fn report(curation: &Curation, lang: &str, demo: bool) -> String {
    let header = match (lang, demo) {
        ("pt", true) => "ARA 1355 — Curador de Artesanato (demonstração, 2026-12-17)",
        ("es", true) => "ARA 1355 — Curador de Artesanía (demostración, 2026-12-17)",
        ("pt", false) => "ARA 1355 — Curador de Artesanato",
        ("es", false) => "ARA 1355 — Curador de Artesanía",
        (_, true) => "ARA 1355 — Craft Curator (demo, 2026-12-17)",
        _ => "ARA 1355 — Craft Curator",
    };
    let mut out = format!("{header}\n");
    for s in &curation.selected {
        let p = &s.piece;
        out.push_str(&format!("- {:<28} {:<14} {:<10} {}  score {:.1}\n",
            p.name, p.technique, p.region, p.year, s.score));
    }
    out.push_str(&format!("{} of {} pieces selected · avg score {:.1} · {} techniques represented\n",
        curation.selected.len(), curation.total_pieces, curation.avg_score, curation.techniques));
    out
}
