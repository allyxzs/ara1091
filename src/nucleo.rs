//! Core of ARA 1091 Sanitation Guide: prioritise sanitation cases
//! (water, sewage, drainage), give practical steps per problem and say
//! clearly when to call the utility, the municipality or health authority.

#[derive(Debug, Clone, PartialEq)]
pub struct Case {
    pub name: String,
    pub category: String, // water | sewage | drainage
    pub severity: f64,    // 0..10, how bad the problem is right now
    pub people: f64,      // people affected
    pub days: f64,        // days the problem has lasted
}

#[derive(Debug, Clone, PartialEq)]
pub struct Guidance {
    pub name: String,
    pub category: String,
    pub severity: f64,
    pub people: f64,
    pub days: f64,
    pub priority: f64, // 0..10
    pub level: &'static str,      // low|moderate|high|critical
    pub escalation: &'static str, // act_locally|file_request|call_now
    pub responsible: &'static str, // utility|municipality|health_authority
    pub steps: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean_priority: f64,
    pub call_now: usize,
    pub worst: String,
    pub ranking: Vec<Guidance>,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Priority 0..10: severity dominates, then people affected, then duration.
pub fn priority(c: &Case) -> f64 {
    let people_factor = (c.people.min(500.0) / 50.0).clamp(0.0, 10.0);
    let days_factor = (c.days.min(30.0) / 3.0).clamp(0.0, 10.0);
    round2(c.severity * 0.55 + people_factor * 0.25 + days_factor * 0.20)
}

pub fn level(score: f64) -> &'static str {
    if score >= 7.5 {
        "critical"
    } else if score >= 5.5 {
        "high"
    } else if score >= 3.0 {
        "moderate"
    } else {
        "low"
    }
}

/// When to stop handling it yourself and call someone official.
/// Sewage in contact with people or drinking-water risk escalates fastest.
pub fn escalation(c: &Case) -> &'static str {
    let score = priority(c);
    let health_risk = c.category == "sewage" && c.severity >= 7.0;
    if health_risk || c.severity >= 8.5 || c.people >= 300.0 || score >= 7.5 {
        "call_now"
    } else if score >= 4.0 || c.days >= 7.0 || c.people >= 50.0 {
        "file_request"
    } else {
        "act_locally"
    }
}

/// Who is normally responsible for each kind of problem.
pub fn responsible(c: &Case) -> &'static str {
    match c.category.as_str() {
        "drainage" => "municipality",
        "sewage" if c.severity >= 8.0 => "health_authority",
        _ => "utility", // water and sewage networks: the concessionaire
    }
}

/// Practical first steps per problem category (i18n keys for the UI).
pub fn steps_for(category: &str) -> Vec<&'static str> {
    match category {
        "water" => vec![
            "check_meter_and_taps",
            "store_safe_water",
            "boil_if_cloudy",
            "note_protocol_number",
        ],
        "sewage" => vec![
            "avoid_contact",
            "keep_children_away",
            "do_not_open_manhole",
            "note_protocol_number",
        ],
        _ => vec![
            "clear_grate_safely",
            "move_belongings_up",
            "never_walk_in_floodwater",
            "note_protocol_number",
        ],
    }
}

pub fn guide(cases: &[Case]) -> Result<Summary, String> {
    if cases.is_empty() {
        return Err("no cases".into());
    }
    let mut ranking = Vec::new();
    for c in cases {
        if c.name.is_empty() {
            return Err("case without name".into());
        }
        if !["water", "sewage", "drainage"].contains(&c.category.as_str()) {
            return Err(format!("unknown category in {}", c.name));
        }
        if !(0.0..=10.0).contains(&c.severity) {
            return Err(format!("severity out of 0..10 in {}", c.name));
        }
        if c.people < 0.0 || c.days < 0.0 {
            return Err(format!("negative people/days in {}", c.name));
        }
        let score = priority(c);
        ranking.push(Guidance {
            name: c.name.clone(),
            category: c.category.clone(),
            severity: c.severity,
            people: c.people,
            days: c.days,
            priority: score,
            level: level(score),
            escalation: escalation(c),
            responsible: responsible(c),
            steps: steps_for(&c.category),
        });
    }
    ranking.sort_by(|a, b| b.priority.partial_cmp(&a.priority).unwrap());
    let mean = round2(ranking.iter().map(|g| g.priority).sum::<f64>() / ranking.len() as f64);
    Ok(Summary {
        count: ranking.len(),
        mean_priority: mean,
        call_now: ranking.iter().filter(|g| g.escalation == "call_now").count(),
        worst: ranking[0].name.clone(),
        ranking,
    })
}

pub fn demo_cases() -> Vec<Case> {
    vec![
        Case { name: "No water - Block A".into(), category: "water".into(), severity: 8.6, people: 340.0, days: 2.0 },
        Case { name: "Sewage overflow - Market St".into(), category: "sewage".into(), severity: 9.1, people: 180.0, days: 1.0 },
        Case { name: "Flooded drain - School gate".into(), category: "drainage".into(), severity: 7.4, people: 420.0, days: 4.0 },
        Case { name: "Low pressure - Hilltop".into(), category: "water".into(), severity: 4.8, people: 90.0, days: 6.0 },
        Case { name: "Clogged ditch - Riverside".into(), category: "drainage".into(), severity: 3.9, people: 35.0, days: 12.0 },
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|g| {
            let steps: Vec<String> = g.steps.iter().map(|x| format!("\"{}\"", x)).collect();
            format!(
                "{{\"case\":\"{}\",\"category\":\"{}\",\"severity\":{},\"people\":{},\"days\":{},\"priority\":{},\"level\":\"{}\",\"escalation\":\"{}\",\"responsible\":\"{}\",\"steps\":[{}]}}",
                crate::json::escape(&g.name), g.category, g.severity, g.people, g.days,
                g.priority, g.level, g.escalation, g.responsible, steps.join(",")
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1091\",\"date\":\"2026-12-17\",\"count\":{},\"mean_priority\":{},\"call_now\":{},\"worst\":\"{}\",\"ranking\":[{}]}}",
        s.count, s.mean_priority, s.call_now, crate::json::escape(&s.worst), items.join(",")
    )
}
