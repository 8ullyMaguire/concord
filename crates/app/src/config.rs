//! Instance participation policy, read once at startup from a tracked TOML file.
//!
//! The rule itself lives in `concord-domain`. This module owns only the file shape, validation at
//! load, and the path from `CONCORD_CONFIG` to a shared `ParticipationState`. A switch whose value
//! nobody reads is not a control: every handler asks the shared state, never this file again.

use anyhow::anyhow;
use concord_domain::{
    ActivityMetric, Hysteresis, ParticipationConfig, ParticipationMode, ParticipationState,
    ParticipationTier, TierRule,
};
use serde::Deserialize;
use std::sync::Arc;

fn default_mode() -> String {
    "graduated".to_string()
}

fn default_metric() -> String {
    "mau_window".to_string()
}

fn default_window_days() -> i64 {
    30
}

fn default_overview_card() -> bool {
    true
}

fn default_hysteresis() -> HysteresisFile {
    HysteresisFile { drop: 0, samples: 1 }
}

fn default_tiers() -> TiersFile {
    TiersFile {
        open: TierFile { up_to: 25, guests_allowed: true, guest_floor: Some(1.0) },
        guarded: TierFile { up_to: 100, guests_allowed: true, guest_floor: Some(0.5) },
        established: TierFile { up_to: 500, guests_allowed: false, guest_floor: None },
        mature: TierFile { up_to: i64::MAX, guests_allowed: false, guest_floor: None },
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
struct TierFile {
    up_to: i64,
    guests_allowed: bool,
    guest_floor: Option<f64>,
}

impl Default for TierFile {
    fn default() -> Self {
        Self {
            up_to: i64::MAX,
            guests_allowed: false,
            guest_floor: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
struct HysteresisFile {
    drop: u8,
    samples: u8,
}

impl Default for HysteresisFile {
    fn default() -> Self {
        default_hysteresis()
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
struct TiersFile {
    open: TierFile,
    guarded: TierFile,
    established: TierFile,
    mature: TierFile,
}

impl Default for TiersFile {
    fn default() -> Self {
        default_tiers()
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
struct FileConfig {
    mode: String,
    activity_metric: String,
    activity_window_days: i64,
    tiers: TiersFile,
    hysteresis: HysteresisFile,
    overview_card: bool,
}

impl Default for FileConfig {
    fn default() -> Self {
        Self {
            mode: default_mode(),
            activity_metric: default_metric(),
            activity_window_days: default_window_days(),
            tiers: default_tiers(),
            hysteresis: default_hysteresis(),
            overview_card: default_overview_card(),
        }
    }
}

fn parse_mode(raw: &str) -> Result<ParticipationMode, String> {
    match raw {
        "graduated" => Ok(ParticipationMode::Graduated),
        "legacy" => Ok(ParticipationMode::Legacy),
        other => Err(format!("unknown mode \"{other}\"; known: graduated, legacy")),
    }
}

fn parse_metric(raw: &str) -> Result<ActivityMetric, String> {
    match raw {
        "mau_window" => Ok(ActivityMetric::MauWindow),
        "accounts_total" => Ok(ActivityMetric::AccountsTotal),
        other => Err(format!(
            "unknown activity_metric \"{other}\"; known: mau_window, accounts_total"
        )),
    }
}

/// Parse and validate a file's text. `source` is the path, shown in every refusal so an operator
/// knows which file to edit.
pub fn parse_participation(
    raw: &str,
    source: impl Into<String>,
) -> Result<Arc<ParticipationState>, String> {
    let source = source.into();
    let file: FileConfig = toml::from_str(raw)
        .map_err(|error| format!("participation config {source} is malformed: {error}"))?;
    let config = ParticipationConfig {
        mode: parse_mode(&file.mode)?,
        metric: parse_metric(&file.activity_metric)?,
        window_days: file.activity_window_days,
        tiers: std::array::from_fn(|index| {
            let tier = match index {
                0 => &file.tiers.open,
                1 => &file.tiers.guarded,
                2 => &file.tiers.established,
                _ => &file.tiers.mature,
            };
            TierRule {
                up_to: tier.up_to,
                guests_allowed: tier.guests_allowed,
                guest_floor: tier.guest_floor,
            }
        }),
        hysteresis: Hysteresis {
            drop: file.hysteresis.drop,
            samples: file.hysteresis.samples,
        },
        overview_card: file.overview_card,
    };
    config
        .validate()
        .map_err(|error| format!("participation config {source}: {error}"))?;
    Ok(Arc::new(ParticipationState::new(config, source)))
}

/// `CONCORD_CONFIG` names the file. Unset is a declared default, not a silent posture; set but
/// unreadable or invalid is a startup refusal naming the path.
pub fn participation_from_env() -> anyhow::Result<Arc<ParticipationState>> {
    match std::env::var("CONCORD_CONFIG") {
        Ok(path) if !path.trim().is_empty() => {
            let raw = std::fs::read_to_string(&path)
                .map_err(|error| anyhow!("CONCORD_CONFIG={path} could not be read: {error}"))?;
            parse_participation(&raw, path.clone()).map_err(anyhow::Error::msg)
        }
        _ => {
            eprintln!(
                "WARNING: CONCORD_CONFIG is unset; participation uses compiled defaults \
                 (graduated, 25/100/500, 30-day mau_window). Set it to a tracked TOML file to configure this instance."
            );
            Ok(Arc::new(ParticipationState::default()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_partial_file_changes_only_the_named_values() {
        let raw = r#"
mode = "graduated"
activity_window_days = 7

[tiers.open]
up_to = 10
"#;
        let state = parse_participation(raw, "test.toml").expect("valid file");
        assert_eq!(state.config().window_days, 7);
        assert_eq!(state.config().tiers[0].up_to, 10);
        assert_eq!(state.config().tiers[1].up_to, 100);
        assert!(state.config().overview_card);
        assert_eq!(state.decision(12).tier, ParticipationTier::Guarded);
    }

    #[test]
    fn an_unknown_mode_names_the_bad_and_known_values() {
        let error = parse_participation("mode = \"wide_open\"", "test.toml").unwrap_err();
        assert!(error.contains("wide_open"), "{error}");
        assert!(error.contains("graduated"), "{error}");
        assert!(error.contains("legacy"), "{error}");
    }

    #[test]
    fn an_unknown_metric_names_the_bad_and_known_values() {
        let error =
            parse_participation("activity_metric = \"writers_30d\"", "test.toml").unwrap_err();
        assert!(error.contains("writers_30d"), "{error}");
        assert!(error.contains("mau_window"), "{error}");
    }

    #[test]
    fn non_increasing_bounds_are_a_load_error() {
        let raw = r#"
[tiers.open]
up_to = 100
"#;
        let error = parse_participation(raw, "test.toml").unwrap_err();
        assert!(error.contains("strictly increase"), "{error}");
    }

    #[test]
    fn the_shipped_example_file_parses_to_the_documented_defaults() {
        let raw = include_str!("../../../deploy/participation.toml.example");
        let state = parse_participation(raw, "deploy/participation.toml.example").expect("example");
        assert_eq!(state.config().tiers[0].up_to, 25);
        assert_eq!(state.config().tiers[1].guest_floor, Some(0.5));
        assert_eq!(state.config().tiers[2].guest_floor, None);
        assert_eq!(state.config().window_days, 30);
        assert!(state.overview_card());
    }

    #[test]
    fn a_legacy_file_removes_refusals_and_floors() {
        let state = parse_participation("mode = \"legacy\"", "test.toml").expect("valid file");
        let decision = state.decision(900);
        assert!(decision.guests_allowed);
        assert_eq!(decision.guest_floor, None);
        assert!(!decision.enforce);
    }
}
