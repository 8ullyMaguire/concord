//! Pair priors stored on the existing `feature_evidence` table.
//!
//! A prior is a hint about which close pair a human should see first. It never changes an Elo rating,
//! never enters `pairwise_votes`, and never earns trust. Winner, loser, judge, confidence and prompt
//! version are all stored so the hint can be attributed and later removed.

use sqlx::PgPool;

/// Reduce the effective Elo distance of a pair by at most half, scaled by confidence.
///
/// No prior, or an unusable confidence, leaves the old distance untouched. This is the only place
/// the prior's strength is decided, so `/votes/next` cannot silently re-derive it.
#[must_use]
pub fn adjusted_distance(distance: f64, confidence: Option<f64>) -> f64 {
    match confidence {
        Some(c) if c.is_finite() && (0.0..=1.0).contains(&c) => distance * (1.0 - 0.5 * c),
        _ => distance,
    }
}

/// Store or refresh one labelled prior. The natural key is `(winner, loser, kind)`.
///
/// # Errors
/// `sqlx::Error` when the write fails.
pub async fn write_prior(
    pool: &PgPool,
    winner: i64,
    loser: i64,
    judge: &str,
    confidence: f64,
    prompt_version: &str,
) -> Result<(), sqlx::Error> {
    let detail = serde_json::json!({
        "judge": judge,
        "confidence": confidence,
        "prompt_version": prompt_version,
    });
    sqlx::query(
        "insert into feature_evidence (feature_id, kind, ref_id, detail, created_at) \
         values ($1, 'model_prior', $2, $3, now()) \
         on conflict (feature_id, kind, ref_id) do update set detail = excluded.detail",
    )
    .bind(winner)
    .bind(loser)
    .bind(detail)
    .execute(pool)
    .await?;
    Ok(())
}

/// A deterministic adjacent pair from the comparable rows, ordered by rating.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CandidatePair {
    pub a_id: i64,
    pub a_title: String,
    pub b_id: i64,
    pub b_title: String,
}

/// Bounded pool of close pairs for a local judge. At most `limit` features, paired adjacently;
/// this is a seed queue, not a second arena ranking implementation.
///
/// # Errors
/// `sqlx::Error` when the read fails.
pub async fn candidate_pairs(
    pool: &PgPool,
    project_id: i64,
    limit: i64,
) -> Result<Vec<CandidatePair>, sqlx::Error> {
    let rows: Vec<(i64, String)> = sqlx::query_as(
        "select id, title from features \
         where project_id = $1 \
           and status in ('draft','discussion','consensus','ready','in_progress') \
         order by elo_r desc, id \
         limit $2",
    )
    .bind(project_id)
    .bind(limit)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .windows(2)
        .map(|pair| CandidatePair {
            a_id: pair[0].0,
            a_title: pair[0].1.clone(),
            b_id: pair[1].0,
            b_title: pair[1].1.clone(),
        })
        .collect())
}

/// Confidence of an existing prior, normalized to the smaller id first.
///
/// # Errors
/// `sqlx::Error` when the read fails.
pub async fn prior_confidence(pool: &PgPool, a: i64, b: i64) -> Result<Option<f64>, sqlx::Error> {
    let detail: Option<serde_json::Value> = sqlx::query_scalar(
        "select detail from feature_evidence \
         where kind = 'model_prior' \
           and ((feature_id = $1 and ref_id = $2) or (feature_id = $2 and ref_id = $1)) \
         order by created_at desc limit 1",
    )
    .bind(a.min(b))
    .bind(a.max(b))
    .fetch_optional(pool)
    .await?;
    Ok(detail.and_then(|value| value.get("confidence")?.as_f64()))
}

/// Every stored prior as `(a, b, confidence)`, normalized so `a < b`.
///
/// # Errors
/// `sqlx::Error` when the read fails.
pub async fn all_confidences(pool: &PgPool) -> Result<Vec<(i64, i64, f64)>, sqlx::Error> {
    let rows: Vec<(i64, i64, serde_json::Value)> = sqlx::query_as(
        "select feature_id, ref_id, detail from feature_evidence where kind = 'model_prior'",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(winner, loser, detail)| {
            let confidence = detail.get("confidence")?.as_f64()?;
            Some((winner.min(loser), winner.max(loser), confidence))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_prior_leaves_distance_untouched() {
        assert_eq!(adjusted_distance(10.0, None), 10.0);
    }

    #[test]
    fn full_confidence_halves_distance() {
        assert_eq!(adjusted_distance(10.0, Some(1.0)), 5.0);
        assert_eq!(adjusted_distance(10.0, Some(0.5)), 7.5);
    }

    #[test]
    fn unusable_confidence_is_ignored() {
        assert_eq!(adjusted_distance(10.0, Some(1.5)), 10.0);
        assert_eq!(adjusted_distance(10.0, Some(f64::NAN)), 10.0);
    }
}
