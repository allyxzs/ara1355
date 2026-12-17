use ara1355::grafico::grafico_svg;
use ara1355::json::{parse, Json};
use ara1355::nucleo::{base_score, curate, demo, parse_input, Piece};
use ara1355::web::{route, PAGINA};

fn piece(name: &str, technique: &str, condition: f64, rarity: f64, story: f64) -> Piece {
    Piece { name: name.into(), technique: technique.into(), material: "clay".into(),
        region: "North".into(), year: 2000, condition, rarity, story }
}

#[test]
fn base_score_rewards_condition_rarity_story() {
    let strong = piece("A", "ceramics", 100.0, 100.0, 100.0);
    let weak = piece("B", "ceramics", 10.0, 10.0, 10.0);
    assert!(base_score(&strong) > base_score(&weak));
    assert!(base_score(&strong) <= 100.0);
}

#[test]
fn demo_curates_six_with_diverse_techniques() {
    let (curation, _) = demo().expect("demo");
    assert_eq!(curation.selected.len(), 6);
    assert_eq!(curation.total_pieces, 8);
    assert!(curation.techniques >= 5, "techniques: {}", curation.techniques);
    assert!(curation.avg_score > 60.0);
}

#[test]
fn diversity_bonus_prefers_new_technique() {
    let pieces = vec![
        piece("First Ceramic", "ceramics", 90.0, 90.0, 90.0),
        piece("Second Ceramic", "ceramics", 89.0, 89.0, 89.0),
        piece("Lace Piece", "lace", 85.0, 85.0, 85.0),
    ];
    let curation = curate(2, &pieces);
    let names: Vec<&str> = curation.selected.iter().map(|s| s.piece.name.as_str()).collect();
    assert_eq!(names, vec!["First Ceramic", "Lace Piece"]);
}

#[test]
fn invalid_input_is_rejected() {
    assert!(parse_input(&parse("{}").unwrap()).is_err());
    assert!(parse_input(&parse("{\"pieces\":[]}").unwrap()).is_err());
    assert!(parse_input(&parse("{\"pieces\":[{\"name\":\"\",\"technique\":\"x\"}]}").unwrap()).is_err());
    assert!(parse("not json").is_err());
}

#[test]
fn json_roundtrip() {
    let v = parse("{\"a\":[1,2.5,\"três\"],\"b\":true}").unwrap();
    assert_eq!(parse(&v.to_string_compact()).unwrap(), v);
    assert!(matches!(v.get("b"), Some(Json::Bool(true))));
}

#[test]
fn grafico_is_deterministic_svg() {
    let (curation, _) = demo().unwrap();
    let a = grafico_svg(&curation);
    assert_eq!(a, grafico_svg(&curation));
    assert!(a.starts_with("<svg"));
    assert!(a.contains("#e2725b"));
}

#[test]
fn health_and_demo_routes() {
    let (status, _, body) = route("GET", "/api/health", "");
    assert_eq!(status, 200);
    assert_eq!(body, "{\"ok\":true,\"agente\":\"ara1355\",\"porta\":13550}");
    let (status, _, body) = route("GET", "/api/demo", "");
    assert_eq!(status, 200);
    let v = parse(&body).unwrap();
    assert_eq!(v.get("items").and_then(|i| i.as_arr()).map(|a| a.len()), Some(6));
    assert!(v.get("input").is_some());
}

#[test]
fn curate_route_and_errors() {
    let (status, _, _) = route("POST", "/api/curate",
        "{\"limit\":1,\"pieces\":[{\"name\":\"Vaso\",\"technique\":\"ceramics\",\"condition\":90,\"rarity\":80,\"story\":70}]}");
    assert_eq!(status, 200);
    let (status, _, body) = route("POST", "/api/curate", "{}");
    assert_eq!(status, 400);
    assert!(body.contains("error"));
    assert_eq!(route("GET", "/nope", "").0, 404);
}

#[test]
fn page_is_trilingual_with_equal_keys() {
    for key in ["title","subtitle","demo","run","input","results","empty","metric1",
                "metric2","metric3","value","note","footer","loading","error","hero",
                "note_a","note_b","note_c"] {
        let needle = format!("\"{key}\":");
        assert_eq!(PAGINA.matches(&needle).count(), 3, "key {key} must exist in en/pt/es");
    }
    assert!(PAGINA.contains("data-lang=\"en\""));
    assert!(PAGINA.contains("data-lang=\"pt\""));
    assert!(PAGINA.contains("data-lang=\"es\""));
    assert!(PAGINA.contains("localStorage"));
    assert!(PAGINA.contains("ara1355-lang"));
}

#[test]
fn readmes_exist_and_cross_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{root}/{name}")).expect(name);
        assert!(text.contains("README.pt-BR.md"), "{name}");
        assert!(text.contains("README.es.md"), "{name}");
        assert!(text.contains("assets/demo.gif"), "{name}");
    }
}
