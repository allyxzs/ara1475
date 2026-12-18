//! Core of ARA 1475 Globular Cluster Explorer.
//! Catalog values are approximate published figures; derived quantities use
//! deliberately simple, documented formulas (see README honest limits).
use crate::json::escape;
use std::f64::consts::PI;

/// Gravitational constant in pc * (km/s)^2 / Msun.
pub const G_PC: f64 = 4.3009e-3;
/// Light-years per parsec.
pub const LY_PER_PC: f64 = 3.26156;

#[derive(Clone, Debug)]
pub struct Cluster {
    pub name: String,
    pub constellation: String,
    pub distance_kly: f64,     // thousand light-years
    pub magnitude: f64,        // apparent visual magnitude
    pub diameter_arcmin: f64,  // apparent angular diameter
    pub concentration: u8,     // Shapley-Sawyer class 1 (I, densest core) .. 12 (XII)
    pub half_light_pc: f64,    // half-light radius, parsecs
    pub mass_msun: f64,        // total mass, solar masses
    pub age_gyr: f64,          // age, billions of years
}

#[derive(Clone, Debug)]
pub struct Explored {
    pub cluster: Cluster,
    pub linear_diameter_pc: f64,
    pub mean_density: f64, // Msun/pc^3 inside the half-light radius (half the mass)
    pub escape_kms: f64,   // sqrt(2 G M / r_h), km/s
    pub high_concentration: bool,
}

#[derive(Clone, Debug)]
pub struct Summary {
    pub count: usize,
    pub nearest: String,
    pub most_massive: String,
    pub densest: String,
    pub mean_age_gyr: f64,
    pub ranking: Vec<Explored>,
}

pub fn roman(class: u8) -> &'static str {
    match class {
        1 => "I", 2 => "II", 3 => "III", 4 => "IV", 5 => "V", 6 => "VI",
        7 => "VII", 8 => "VIII", 9 => "IX", 10 => "X", 11 => "XI", _ => "XII",
    }
}

pub fn parse_roman(s: &str) -> Option<u8> {
    match s.trim().to_ascii_uppercase().as_str() {
        "I" => Some(1), "II" => Some(2), "III" => Some(3), "IV" => Some(4),
        "V" => Some(5), "VI" => Some(6), "VII" => Some(7), "VIII" => Some(8),
        "IX" => Some(9), "X" => Some(10), "XI" => Some(11), "XII" => Some(12),
        _ => None,
    }
}

/// Linear diameter in parsecs from distance and angular diameter (small angle).
pub fn linear_diameter_pc(distance_kly: f64, diameter_arcmin: f64) -> f64 {
    let dist_pc = distance_kly * 1000.0 / LY_PER_PC;
    dist_pc * (diameter_arcmin / 60.0) * (PI / 180.0)
}

/// Mean density (Msun/pc^3) inside the half-light radius, holding half the mass.
pub fn mean_density(mass_msun: f64, half_light_pc: f64) -> f64 {
    (0.5 * mass_msun) / (4.0 / 3.0 * PI * half_light_pc.powi(3))
}

/// Escape-velocity estimate sqrt(2 G M / r_h) in km/s.
pub fn escape_kms(mass_msun: f64, half_light_pc: f64) -> f64 {
    (2.0 * G_PC * mass_msun / half_light_pc).sqrt()
}

/// Shapley-Sawyer classes I-III count as highly concentrated.
pub fn high_concentration(class: u8) -> bool {
    class <= 3
}

fn validate(c: &Cluster) -> Result<(), String> {
    if c.name.trim().is_empty() {
        return Err("cluster name is empty".into());
    }
    if !(1..=12).contains(&c.concentration) {
        return Err(format!("{}: concentration class must be I-XII", c.name));
    }
    for (label, v) in [
        ("distance_kly", c.distance_kly),
        ("diameter_arcmin", c.diameter_arcmin),
        ("half_light_pc", c.half_light_pc),
        ("mass_msun", c.mass_msun),
        ("age_gyr", c.age_gyr),
    ] {
        if !v.is_finite() || v <= 0.0 {
            return Err(format!("{}: {} must be > 0", c.name, label));
        }
    }
    if !c.magnitude.is_finite() {
        return Err(format!("{}: magnitude must be a number", c.name));
    }
    Ok(())
}

pub fn explore_one(c: &Cluster) -> Result<Explored, String> {
    validate(c)?;
    Ok(Explored {
        linear_diameter_pc: linear_diameter_pc(c.distance_kly, c.diameter_arcmin),
        mean_density: mean_density(c.mass_msun, c.half_light_pc),
        escape_kms: escape_kms(c.mass_msun, c.half_light_pc),
        high_concentration: high_concentration(c.concentration),
        cluster: c.clone(),
    })
}

/// Filter (max distance in kly, min mass in Msun; 0 disables) and rank.
/// sort: "distance" (nearest first), "mass", "density", "escape" (largest first).
pub fn explore(
    clusters: &[Cluster],
    sort: &str,
    max_distance_kly: f64,
    min_mass_msun: f64,
) -> Result<Summary, String> {
    if clusters.is_empty() {
        return Err("no clusters".into());
    }
    let mut ranking: Vec<Explored> = Vec::new();
    for c in clusters {
        if max_distance_kly > 0.0 && c.distance_kly > max_distance_kly {
            continue;
        }
        if min_mass_msun > 0.0 && c.mass_msun < min_mass_msun {
            continue;
        }
        ranking.push(explore_one(c)?);
    }
    if ranking.is_empty() {
        return Err("no clusters match the filters".into());
    }
    match sort {
        "mass" => ranking.sort_by(|a, b| b.cluster.mass_msun.partial_cmp(&a.cluster.mass_msun).unwrap()),
        "density" => ranking.sort_by(|a, b| b.mean_density.partial_cmp(&a.mean_density).unwrap()),
        "escape" => ranking.sort_by(|a, b| b.escape_kms.partial_cmp(&a.escape_kms).unwrap()),
        _ => ranking.sort_by(|a, b| a.cluster.distance_kly.partial_cmp(&b.cluster.distance_kly).unwrap()),
    }
    let nearest = ranking.iter()
        .min_by(|a, b| a.cluster.distance_kly.partial_cmp(&b.cluster.distance_kly).unwrap())
        .unwrap().cluster.name.clone();
    let most_massive = ranking.iter()
        .max_by(|a, b| a.cluster.mass_msun.partial_cmp(&b.cluster.mass_msun).unwrap())
        .unwrap().cluster.name.clone();
    let densest = ranking.iter()
        .max_by(|a, b| a.mean_density.partial_cmp(&b.mean_density).unwrap())
        .unwrap().cluster.name.clone();
    let mean_age_gyr = ranking.iter().map(|e| e.cluster.age_gyr).sum::<f64>() / ranking.len() as f64;
    Ok(Summary { count: ranking.len(), nearest, most_massive, densest, mean_age_gyr, ranking })
}

/// Built-in catalog of real globular clusters (approximate published values,
/// fixed reference date 2026-12-18; see README honest limits).
pub fn catalog() -> Vec<Cluster> {
    let c = |name: &str, con: &str, d: f64, mag: f64, dia: f64, class: u8, rh: f64, m: f64, age: f64| Cluster {
        name: name.into(), constellation: con.into(), distance_kly: d, magnitude: mag,
        diameter_arcmin: dia, concentration: class, half_light_pc: rh, mass_msun: m, age_gyr: age,
    };
    vec![
        c("Omega Centauri", "Centaurus", 15.8, 3.7, 36.3, 8, 7.0, 4_000_000.0, 12.0),
        c("47 Tucanae", "Tucana", 13.0, 4.1, 30.9, 3, 3.2, 700_000.0, 11.5),
        c("M13", "Hercules", 22.2, 5.8, 20.0, 5, 3.0, 600_000.0, 11.7),
        c("M22", "Sagittarius", 10.6, 5.1, 24.0, 7, 3.3, 500_000.0, 12.0),
        c("M5", "Serpens", 24.5, 5.7, 17.4, 5, 2.8, 500_000.0, 11.0),
        c("M3", "Canes Venatici", 33.9, 6.2, 18.0, 6, 3.0, 500_000.0, 11.4),
        c("M92", "Hercules", 26.7, 6.3, 14.0, 4, 1.9, 330_000.0, 12.0),
        c("M15", "Pegasus", 33.6, 6.2, 18.0, 11, 1.1, 560_000.0, 12.0),
        c("M2", "Aquarius", 37.5, 6.5, 13.0, 2, 1.7, 900_000.0, 13.0),
        c("M4", "Scorpius", 7.2, 5.6, 26.3, 9, 3.8, 100_000.0, 12.2),
        c("NGC 6397", "Ara", 7.8, 5.3, 25.3, 9, 2.9, 80_000.0, 12.0),
        c("M30", "Capricornus", 27.1, 7.2, 11.0, 5, 0.9, 160_000.0, 12.9),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s.ranking.iter().map(|e| {
        let c = &e.cluster;
        format!(
            "{{\"name\":\"{}\",\"constellation\":\"{}\",\"distance_kly\":{:.2},\"magnitude\":{:.2},\"diameter_arcmin\":{:.2},\"concentration\":\"{}\",\"concentration_class\":{},\"half_light_pc\":{:.3},\"mass_msun\":{:.0},\"age_gyr\":{:.2},\"linear_diameter_pc\":{:.2},\"mean_density\":{:.1},\"escape_kms\":{:.2},\"high_concentration\":{}}}",
            escape(&c.name), escape(&c.constellation), c.distance_kly, c.magnitude,
            c.diameter_arcmin, roman(c.concentration), c.concentration, c.half_light_pc,
            c.mass_msun, c.age_gyr, e.linear_diameter_pc, e.mean_density, e.escape_kms,
            e.high_concentration
        )
    }).collect();
    format!(
        "{{\"count\":{},\"nearest\":\"{}\",\"most_massive\":\"{}\",\"densest\":\"{}\",\"mean_age_gyr\":{:.2},\"ranking\":[{}]}}",
        s.count, escape(&s.nearest), escape(&s.most_massive), escape(&s.densest),
        s.mean_age_gyr, items.join(",")
    )
}
