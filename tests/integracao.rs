use ara1475::grafico::chart_svg;
use ara1475::health_json;
use ara1475::json::{parse_clusters, parse_options};
use ara1475::nucleo::{
    catalog, escape_kms, explore, high_concentration, linear_diameter_pc, mean_density,
    parse_roman, roman, summary_json,
};
use ara1475::web::PAGE;

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() < tol, "{a} vs {b}");
}

#[test]
fn catalog_and_demo_summary() {
    let s = explore(&catalog(), "distance", 0.0, 0.0).unwrap();
    assert_eq!(s.count, 12);
    assert_eq!(s.nearest, "M4");
    assert_eq!(s.most_massive, "Omega Centauri");
    assert_eq!(s.ranking[0].cluster.name, "M4"); // nearest first
    assert!(s.mean_age_gyr > 11.0 && s.mean_age_gyr < 13.0);
    let json = summary_json(&s);
    assert!(json.contains("\"most_massive\":\"Omega Centauri\""));
    assert!(json.contains("\"concentration\":\"VIII\""));
}

#[test]
fn derived_quantities() {
    // Omega Centauri: 15.8 kly, 36.3 arcmin -> ~51.2 pc across.
    close(linear_diameter_pc(15.8, 36.3), 51.2, 0.3);
    // Half of 4e6 Msun inside r_h=7 pc -> ~1393 Msun/pc^3.
    close(mean_density(4_000_000.0, 7.0), 1393.0, 5.0);
    // sqrt(2 G M / r_h) for the same -> ~70.1 km/s.
    close(escape_kms(4_000_000.0, 7.0), 70.1, 0.3);
    // Density grows when the same mass is packed tighter.
    assert!(mean_density(1e6, 1.0) > mean_density(1e6, 3.0));
    assert!(escape_kms(1e6, 1.0) > escape_kms(1e6, 3.0));
}

#[test]
fn concentration_classes() {
    assert_eq!(roman(1), "I");
    assert_eq!(roman(8), "VIII");
    assert_eq!(roman(12), "XII");
    assert_eq!(parse_roman("iii"), Some(3));
    assert_eq!(parse_roman("XIII"), None);
    assert!(high_concentration(3));
    assert!(!high_concentration(8));
    let s = explore(&catalog(), "distance", 0.0, 0.0).unwrap();
    let tuc = s.ranking.iter().find(|e| e.cluster.name == "47 Tucanae").unwrap();
    assert!(tuc.high_concentration);
}

#[test]
fn ranking_and_filters() {
    let by_mass = explore(&catalog(), "mass", 0.0, 0.0).unwrap();
    assert_eq!(by_mass.ranking[0].cluster.name, "Omega Centauri");
    let by_density = explore(&catalog(), "density", 0.0, 0.0).unwrap();
    assert_eq!(by_density.ranking[0].cluster.name, by_density.densest);
    let near = explore(&catalog(), "distance", 15.0, 0.0).unwrap();
    assert!(near.ranking.iter().all(|e| e.cluster.distance_kly <= 15.0));
    assert_eq!(near.count, 4); // M4, NGC 6397, M22, 47 Tucanae
    let heavy = explore(&catalog(), "mass", 0.0, 600_000.0).unwrap();
    assert!(heavy.ranking.iter().all(|e| e.cluster.mass_msun >= 600_000.0));
    assert!(explore(&catalog(), "distance", 1.0, 0.0).is_err());
    assert!(explore(&[], "distance", 0.0, 0.0).is_err());
}

#[test]
fn parse_example_and_options() {
    let raw = std::fs::read_to_string("exemplo/clusters.json").unwrap();
    let clusters = parse_clusters(&raw).unwrap();
    assert_eq!(clusters.len(), 5);
    assert_eq!(clusters[3].concentration, 2); // numeric class accepted
    let (sort, max_d, min_m) = parse_options(&raw);
    assert_eq!(sort, "escape");
    assert_eq!(max_d, 40.0);
    assert_eq!(min_m, 0.0);
    let s = explore(&clusters, &sort, max_d, min_m).unwrap();
    assert_eq!(s.ranking[0].cluster.name, "Omega Centauri"); // highest escape estimate
    assert!(parse_clusters("{}").is_err());
    assert!(parse_clusters("{\"clusters\":[{\"name\":\"x\"}]}").is_err());
}

#[test]
fn health_and_chart() {
    assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1475\",\"porta\":14750}");
    assert_eq!(chart_svg(&catalog()), chart_svg(&catalog()));
    assert!(chart_svg(&catalog()).contains("Omega Centauri"));
    assert!(chart_svg(&catalog()).contains("#fcd34d"));
}

fn dict_keys(lang: &str) -> Vec<String> {
    let start = PAGE.find(&format!("\n{lang}:{{")).unwrap() + lang.len() + 3;
    let rest = &PAGE[start..];
    let end = rest.find("\n}").unwrap();
    let mut keys: Vec<String> = rest[..end]
        .lines()
        .filter_map(|l| l.split(':').next())
        .map(|k| k.trim().to_string())
        .filter(|k| !k.is_empty())
        .collect();
    keys.sort();
    keys
}

#[test]
fn trilingual_page() {
    for needle in ["localStorage", "ara1475-lang", "data-lang=\"en\"",
                   "data-lang=\"pt\"", "data-lang=\"es\"", "#fcd34d", "id=\"ball\""] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    let en = dict_keys("en");
    assert!(en.len() >= 30, "only {} keys", en.len());
    assert_eq!(en, dict_keys("pt"), "pt keys differ from en");
    assert_eq!(en, dict_keys("es"), "es keys differ from en");
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md",
                     "assets/demo.gif", "assets/print.png", "assets/grafico.svg",
                     "127.0.0.1:14750", "MIT"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
