//! Concord's product rules, as pure functions. No database, no HTTP, no I/O.
//!
//! The store remains the adapter: it reads rows and calls these rules. A rule that spans aggregates belongs here,
//! where it can be enumerated exhaustively instead of inferred from a query's shape.

pub use concord_ranking::lifecycle::{stage, Signals, Verdict};

use concord_governance::ConsensusCounts;
use std::sync::Mutex;

/// Why a project may not be adopted. The strings live with the rule so the API and the tests cannot invent different
/// reasons for the same refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimRefusal {
    Guest,
    Archived(String),
    Unknown(String),
    NotDormant(String, String),
}

impl ClaimRefusal {
    pub fn message(&self) -> String {
        match self {
            ClaimRefusal::Guest => "a guest cannot adopt: the record must name somebody".to_string(),
            ClaimRefusal::Archived(slug) => {
                format!("{slug} was declared archived by its maintainer")
            }
            ClaimRefusal::Unknown(slug) => format!(
                "{slug} names no repository this instance can read, so its silence has not been measured — it cannot be offered for adoption on the strength of a number nobody took"
            ),
            ClaimRefusal::NotDormant(slug, stage) => {
                format!("{slug} is {stage}, not dormant")
            }
        }
    }
}

/// The adoption rule: only a non-guest may claim a project the lifecycle has measured dormant.
///
/// The reason sentence is returned separately by the caller when it builds the refusal, because the store owns that
/// sentence and the domain owns the decision.
pub fn claim_eligible(is_guest: bool, stage: &str) -> Result<(), ClaimRefusal> {
    if is_guest {
        return Err(ClaimRefusal::Guest);
    }
    match stage {
        "dormant" => Ok(()),
        "archived" => Err(ClaimRefusal::Archived(String::new())),
        "unknown" => Err(ClaimRefusal::Unknown(String::new())),
        other => Err(ClaimRefusal::NotDormant(other.to_string(), String::new())),
    }
}

/// Cast positions become counts. One row is one participant even when its stance is unrecognised; only known stances
/// increment a stance counter. Objections and the eligible population are measurements supplied by the store.
#[must_use]
pub fn tally_counts(positions: &[&str], open_objections: i64, eligible: i64) -> ConsensusCounts {
    let mut counts = ConsensusCounts::default();
    for position in positions {
        counts.participants += 1;
        match *position {
            "consent" => counts.consent += 1,
            "stand_aside" => counts.stand_aside += 1,
            "block" => counts.block += 1,
            "abstain" => counts.abstain += 1,
            _ => {}
        }
    }
    counts.open_objections = open_objections;
    counts.eligible = eligible;
    counts
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticipationMode {
    Graduated,
    Legacy,
}

impl ParticipationMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Graduated => "graduated",
            Self::Legacy => "legacy",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityMetric {
    MauWindow,
    AccountsTotal,
}

impl ActivityMetric {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MauWindow => "mau_window",
            Self::AccountsTotal => "accounts_total",
        }
    }
}

/// One tier's rule. Every field is instance data; none of it is recomputed at a call site.
#[derive(Debug, Clone, Copy)]
pub struct TierRule {
    /// Inclusive upper bound on the activity input.
    pub up_to: i64,
    /// Whether a guest may enter the arena while this tier is active.
    pub guests_allowed: bool,
    /// A floor applied after the age gate, never a bonus and never for accounts.
    pub guest_floor: Option<f64>,
}

#[derive(Debug, Clone, Copy)]
pub struct Hysteresis {
    /// How many tier levels below the current one count as a leave signal. Zero means immediate.
    pub drop: u8,
    /// Consecutive leave readings required before adopting the looser tier.
    pub samples: u8,
}

/// The whole instance policy. Loaded once at startup, never re-derived by a surface.
#[derive(Debug, Clone)]
pub struct ParticipationConfig {
    pub mode: ParticipationMode,
    pub metric: ActivityMetric,
    pub window_days: i64,
    pub tiers: [TierRule; 4],
    pub hysteresis: Hysteresis,
    pub overview_card: bool,
}

impl Default for ParticipationConfig {
    fn default() -> Self {
        Self {
            mode: ParticipationMode::Graduated,
            metric: ActivityMetric::MauWindow,
            window_days: 30,
            tiers: [
                TierRule { up_to: 25, guests_allowed: true, guest_floor: Some(1.0) },
                TierRule { up_to: 100, guests_allowed: true, guest_floor: Some(0.5) },
                TierRule { up_to: 500, guests_allowed: false, guest_floor: None },
                TierRule { up_to: i64::MAX, guests_allowed: false, guest_floor: None },
            ],
            hysteresis: Hysteresis { drop: 0, samples: 1 },
            overview_card: true,
        }
    }
}

impl ParticipationConfig {
    /// Refuse an impossible policy at load time, naming the invariant that failed.
    pub fn validate(&self) -> Result<(), String> {
        if self.window_days <= 0 {
            return Err(format!(
                "activity_window_days must be positive, got {}",
                self.window_days
            ));
        }
        for pair in self.tiers.windows(2) {
            if pair[0].up_to >= pair[1].up_to {
                return Err(format!(
                    "tier upper bounds must strictly increase, got {} then {}",
                    pair[0].up_to, pair[1].up_to
                ));
            }
        }
        for (index, tier) in self.tiers.iter().enumerate() {
            if let Some(floor) = tier.guest_floor {
                if !floor.is_finite() || floor < 0.0 {
                    return Err(format!(
                        "tier {index} guest_floor must be finite and non-negative, got {floor}"
                    ));
                }
            }
        }
        if self.hysteresis.samples == 0 {
            return Err("hysteresis.samples must be at least 1".to_string());
        }
        Ok(())
    }
}

/// How open this instance is. The tier is a named index into the configured rules, so its meaning
/// cannot be hardcoded at a call site.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParticipationTier {
    Open,
    Guarded,
    Established,
    Mature,
}

impl ParticipationTier {
    /// A wire-safe name; `concord-domain` has no `serde` dependency on purpose.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Guarded => "guarded",
            Self::Established => "established",
            Self::Mature => "mature",
        }
    }

    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Open => 0,
            Self::Guarded => 1,
            Self::Established => 2,
            Self::Mature => 3,
        }
    }

    #[must_use]
    pub const fn from_index(index: usize) -> Self {
        match index {
            0 => Self::Open,
            1 => Self::Guarded,
            2 => Self::Established,
            _ => Self::Mature,
        }
    }
}

/// The single mapping from activity input to tier. Every reader calls this through the state.
#[must_use]
pub fn tier_index_for(input: i64, tiers: &[TierRule; 4]) -> usize {
    let input = input.max(0); // impossible negative input clamps down, never panics
    tiers.iter().position(|rule| input <= rule.up_to).unwrap_or(3)
}

#[must_use]
pub fn tier_from_index(index: usize) -> ParticipationTier {
    ParticipationTier::from_index(index)
}

/// The resolved decision one request acts on.
#[derive(Debug, Clone, Copy)]
pub struct TierDecision {
    pub input: i64,
    pub tier: ParticipationTier,
    pub guests_allowed: bool,
    pub guest_floor: Option<f64>,
    /// Legacy mode reports a tier for observability but refuses nothing.
    pub enforce: bool,
}

/// Config plus process-local hysteresis state. A restart resets the current tier, which is the
/// documented cost of keeping the rule in the lowest crate.
#[derive(Debug)]
pub struct ParticipationState {
    config: ParticipationConfig,
    source: String,
    current: Mutex<(Option<ParticipationTier>, u8)>,
}

impl Default for ParticipationState {
    fn default() -> Self {
        Self::new(ParticipationConfig::default(), "compiled_defaults")
    }
}

impl ParticipationState {
    #[must_use]
    pub fn new(config: ParticipationConfig, source: impl Into<String>) -> Self {
        Self {
            config,
            source: source.into(),
            current: Mutex::new((None, 0)),
        }
    }

    #[must_use]
    pub fn config(&self) -> &ParticipationConfig {
        &self.config
    }

    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    #[must_use]
    pub fn overview_card(&self) -> bool {
        self.config.overview_card
    }

    /// Stricter tiers are entered immediately; leaving one needs a consecutive run of readings
    /// far enough below it. A poisoned mutex is recovered, never allowed to become a refusal.
    #[must_use]
    pub fn decision(&self, input: i64) -> TierDecision {
        let raw = tier_index_for(input, &self.config.tiers);
        let tier = tier_from_index(raw);
        if self.config.mode == ParticipationMode::Legacy {
            return TierDecision {
                input,
                tier,
                guests_allowed: true,
                guest_floor: None,
                enforce: false,
            };
        }
        let mut current = self
            .current
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let chosen = match current.0 {
            None => {
                current.0 = Some(tier);
                current.1 = 0;
                tier
            }
            Some(previous) => {
                let previous_index = previous.index();
                if raw > previous_index {
                    current.0 = Some(tier);
                    current.1 = 0;
                    tier
                } else if raw < previous_index
                    && previous_index - raw >= usize::from(self.config.hysteresis.drop)
                {
                    current.1 += 1;
                    if current.1 >= self.config.hysteresis.samples.max(1) {
                        current.0 = Some(tier);
                        current.1 = 0;
                        tier
                    } else {
                        previous
                    }
                } else {
                    current.1 = 0;
                    previous
                }
            }
        };
        let rule = self.config.tiers[chosen.index()];
        TierDecision {
            input,
            tier: chosen,
            guests_allowed: rule.guests_allowed,
            guest_floor: rule.guest_floor,
            enforce: true,
        }
    }
}

/// Apply the guest weight floor after the age gate, without ever raising an account's weight or
/// exceeding the charter cap. The floor is a property of the tier, not a client-supplied number.
#[must_use]
pub fn apply_guest_weight_floor(weight: f64, guest: bool, floor: Option<f64>, cap: f64) -> f64 {
    if guest {
        if let Some(floor) = floor {
            return weight.max(floor).min(cap);
        }
    }
    weight.clamp(0.0, cap)
}

#[cfg(test)]
mod tests {
    #[test]
    fn participation_tiers_have_no_gaps_at_the_boundaries() {
        let config = ParticipationConfig::default();
        for (mau, expected) in [
            (0, ParticipationTier::Open),
            (25, ParticipationTier::Open),
            (26, ParticipationTier::Guarded),
            (100, ParticipationTier::Guarded),
            (101, ParticipationTier::Established),
            (500, ParticipationTier::Established),
            (501, ParticipationTier::Mature),
            (-1, ParticipationTier::Open), // impossible input clamps down, never panics
        ] {
            let tier = tier_from_index(tier_index_for(mau, &config.tiers));
            assert_eq!(tier, expected, "mau {mau}");
        }
    }

    #[test]
    fn guest_floor_lifts_only_guest_weights_and_respects_the_cap() {
        assert_eq!(apply_guest_weight_floor(0.0, true, Some(1.0), 3.0), 1.0);
        assert_eq!(apply_guest_weight_floor(0.0, true, Some(0.5), 3.0), 0.5);
        // An account never receives a guest floor, and no floor means the age gate stands.
        assert_eq!(apply_guest_weight_floor(0.0, false, Some(1.0), 3.0), 0.0);
        assert_eq!(apply_guest_weight_floor(0.0, true, None, 3.0), 0.0);
        // A floor is a floor, not a ceiling: the charter cap still wins.
        assert_eq!(apply_guest_weight_floor(4.0, true, Some(1.0), 3.0), 3.0);
    }

    #[test]
    fn only_open_tiers_let_a_guest_vote_and_only_they_have_a_floor() {
        let state = ParticipationState::default();
        let open = state.decision(12);
        let guarded = state.decision(60);
        let established = state.decision(101);
        assert!(open.guests_allowed);
        assert_eq!(open.guest_floor, Some(1.0));
        assert!(guarded.guests_allowed);
        assert_eq!(guarded.guest_floor, Some(0.5));
        assert!(!established.guests_allowed);
        assert_eq!(established.guest_floor, None);
        assert_eq!(open.tier.as_str(), "open");
    }

    #[test]
    fn legacy_mode_removes_refusals_and_floors() {
        let mut config = ParticipationConfig::default();
        config.mode = ParticipationMode::Legacy;
        let state = ParticipationState::new(config, "test");
        let decision = state.decision(900);
        assert!(decision.guests_allowed);
        assert_eq!(decision.guest_floor, None);
        assert!(!decision.enforce);
    }

    #[test]
    fn hysteresis_holds_a_stricter_tier_until_enough_low_readings() {
        let mut config = ParticipationConfig::default();
        config.hysteresis = Hysteresis { drop: 1, samples: 2 };
        let state = ParticipationState::new(config, "test");
        assert_eq!(state.decision(120).tier, ParticipationTier::Established);
        // One level down and one reading is not enough to leave.
        assert_eq!(state.decision(60).tier, ParticipationTier::Established);
        assert_eq!(state.decision(60).tier, ParticipationTier::Guarded);
    }

    #[test]
    fn config_validation_refuses_impossible_policies() {
        let mut config = ParticipationConfig::default();
        config.tiers[0].up_to = 100; // equal to the next bound
        assert!(config.validate().is_err());
        let mut config = ParticipationConfig::default();
        config.tiers[0].guest_floor = Some(-1.0);
        assert!(config.validate().is_err());
        let mut config = ParticipationConfig::default();
        config.window_days = 0;
        assert!(config.validate().is_err());
        assert!(ParticipationConfig::default().validate().is_ok());
    }

    use super::*;
    use concord_ranking::lifecycle::Stage;

    #[test]
    fn claim_eligibility_is_exhaustive_over_its_small_domain() {
        let stages = ["dormant", "archived", "unknown", "mature", "seed"];
        for is_guest in [false, true] {
            for name in stages {
                let result = claim_eligible(is_guest, name);
                if is_guest {
                    assert_eq!(result, Err(ClaimRefusal::Guest), "guest beats {name}");
                } else if name == "dormant" {
                    assert_eq!(result, Ok(()));
                } else {
                    assert!(result.is_err(), "{name} must not be adoptable");
                }
            }
        }
    }

    #[test]
    fn every_stance_and_an_unknown_one_are_counted_once() {
        let counts = tally_counts(&["consent", "consent", "abstain", "stand_aside", "block", "odd"], 2, 9);
        assert_eq!(counts.participants, 6);
        assert_eq!(counts.consent, 2);
        assert_eq!(counts.abstain, 1);
        assert_eq!(counts.stand_aside, 1);
        assert_eq!(counts.block, 1);
        assert_eq!(counts.open_objections, 2);
        assert_eq!(counts.eligible, 9);
    }

    #[test]
    fn stage_inference_keeps_the_act_first_and_the_unmeasured_honest() {
        let base = Signals {
            has_repository: true,
            archived: None,
            last_commit_age_days: None,
            health_score: None,
            features_shipped: 0,
            age_days: 10.0,
        };
        assert_eq!(stage(Signals { archived: Some("done upstream"), ..base }).stage, Stage::Archived);
        assert_eq!(stage(Signals { last_commit_age_days: Some(120.0), ..base }).stage, Stage::Dormant);
        assert_eq!(stage(base).stage, Stage::Unknown);
    }
}
