use ara1091::grafico::chart_svg;
use ara1091::json::parse_cases;
use ara1091::nucleo::{
    demo_cases, escalation, guide, level, priority, responsible, steps_for, summary_json, Case,
};
use ara1091::web::PAGE;

fn case(category: &str, severity: f64, people: f64, days: f64) -> Case {
    Case { name: "x".into(), category: category.into(), severity, people, days }
}

#[test]
fn demo_ranking() {
    let s = guide(&demo_cases()).unwrap();
    assert_eq!(s.count, 5);
    assert_eq!(s.worst, "No water - Block A");
    assert!(s.ranking[0].priority > s.ranking[4].priority);
    assert_eq!(s.call_now, 3);
}

#[test]
fn priority_formula_and_levels() {
    // severity 10, 500 people, 30 days -> 5.5 + 2.5 + 2.0 = 10
    assert_eq!(priority(&case("water", 10.0, 500.0, 30.0)), 10.0);
    assert_eq!(priority(&case("water", 0.0, 0.0, 0.0)), 0.0);
    assert_eq!(level(8.0), "critical");
    assert_eq!(level(6.0), "high");
    assert_eq!(level(4.0), "moderate");
    assert_eq!(level(1.0), "low");
}

#[test]
fn escalation_and_responsible() {
    // sewage near people escalates fast, health authority at high severity
    assert_eq!(escalation(&case("sewage", 7.5, 10.0, 0.0)), "call_now");
    assert_eq!(responsible(&case("sewage", 9.0, 10.0, 0.0)), "health_authority");
    assert_eq!(responsible(&case("water", 9.0, 10.0, 0.0)), "utility");
    assert_eq!(responsible(&case("drainage", 9.0, 10.0, 0.0)), "municipality");
    assert_eq!(escalation(&case("water", 2.0, 5.0, 1.0)), "act_locally");
    assert_eq!(escalation(&case("drainage", 3.0, 10.0, 9.0)), "file_request");
}

#[test]
fn steps_per_category() {
    assert!(steps_for("water").contains(&"boil_if_cloudy"));
    assert!(steps_for("sewage").contains(&"do_not_open_manhole"));
    assert!(steps_for("drainage").contains(&"never_walk_in_floodwater"));
    for cat in ["water", "sewage", "drainage"] {
        assert_eq!(steps_for(cat).len(), 4);
    }
}

#[test]
fn errors() {
    assert!(guide(&[]).is_err());
    assert!(guide(&[case("gas", 5.0, 1.0, 1.0)]).is_err());
    assert!(guide(&[case("water", 11.0, 1.0, 1.0)]).is_err());
    assert!(guide(&[case("water", 5.0, -1.0, 1.0)]).is_err());
    assert!(parse_cases("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/casos.json").unwrap();
    let cases = parse_cases(&raw).unwrap();
    assert_eq!(cases.len(), 5);
    let s = guide(&cases).unwrap();
    assert!(summary_json(&s).contains("\"worst\":\"No water - Block A\""));
    assert!(summary_json(&s).contains("\"call_now\":3"));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_cases()), chart_svg(&demo_cases()));
    assert!(chart_svg(&demo_cases()).contains("No water - Block A"));
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1091-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "#4da3ff"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // every i18n key appears exactly once per language (3 total)
    for key in ["title", "subtitle", "guide", "water", "sewage", "drainage",
                "steps", "when_call", "call_water", "call_sewage", "call_drainage",
                "ranking", "analyze", "limits", "call_now", "utility",
                "municipality", "health_authority", "boil_if_cloudy",
                "do_not_open_manhole", "never_walk_in_floodwater",
                "note_protocol_number", "ok", "err"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif",
                     "assets/print.png", "assets/grafico.svg", "10910"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
