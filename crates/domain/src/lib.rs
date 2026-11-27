//! Concord's product rules, as pure functions. No database, no HTTP, no I/O.
//!
//! The store remains the adapter: it reads rows and calls these rules. A rule that spans aggregates belongs here,
//! where it can be enumerated exhaustively instead of inferred from a query's shape.

pub use concord_ranking::lifecycle::{stage, Signals, Verdict};

use concord_governance::ConsensusCounts;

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

/// How open this instance is, from its 30-day distinct non-guest account count.
///
/// The count is the one `concord_db::identity::monthly_active_users` already computes; this rule is
/// deliberately pure so the boundary can be tested without a database and every reader agrees.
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
    pub const fn guest_can_vote(self) -> bool {
        matches!(self, Self::Open | Self::Guarded)
    }

    /// A floor, never a bonus: `None` means the account age gate applies unchanged.
    #[must_use]
    pub const fn guest_weight_floor(self) -> Option<f64> {
        match self {
            Self::Open => Some(1.0),
            Self::Guarded => Some(0.5),
            Self::Established | Self::Mature => None,
        }
    }
}

/// Map a MAU count to the tier that governs participation on this instance.
#[must_use]
pub fn tier_for_mau(mau: i64) -> ParticipationTier {
    match mau.max(0) {
        0..=25 => ParticipationTier::Open,
        26..=100 => ParticipationTier::Guarded,
        101..=500 => ParticipationTier::Established,
        _ => ParticipationTier::Mature,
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
            assert_eq!(tier_for_mau(mau), expected, "mau {mau}");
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
        assert!(tier_for_mau(12).guest_can_vote());
        assert_eq!(tier_for_mau(12).guest_weight_floor(), Some(1.0));
        assert_eq!(tier_for_mau(60).guest_weight_floor(), Some(0.5));
        assert!(!tier_for_mau(101).guest_can_vote());
        assert_eq!(tier_for_mau(101).guest_weight_floor(), None);
        assert_eq!(tier_for_mau(12).as_str(), "open");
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
