//! Claimable complaints: an open complaint is work somebody can pick up to validate.
//!
//! Mirrors the feature lease rules in [`crate::feature_work`]: one live claim, a project-set
//! lease length, idempotent renewal for the holder, and lazy expiry via `sweep_leases`.
//! Claiming never changes the complaint's status; validation is a separate act.

use sqlx::PgPool;

use crate::feature_work::{lease_days_for, variant_for, Refused};

/// Take the single live claim on an open complaint.
///
/// # Errors
/// `sqlx::Error`.
pub async fn claim(
    pool: &PgPool,
    project_id: i64,
    complaint_id: i64,
    user_id: i64,
) -> Result<Result<(), Refused>, sqlx::Error> {
    crate::feature_work::sweep_leases(pool).await?;
    let status: Option<String> =
        sqlx::query_scalar("select status from complaints where id = $1 and project_id = $2")
            .bind(complaint_id)
            .bind(project_id)
            .fetch_optional(pool)
            .await?;
    let Some(status) = status else {
        return Ok(Err(Refused::NotFound));
    };
    if status != "open" {
        return Ok(Err(Refused::Invalid(format!(
            "a {status} complaint cannot be claimed; only open complaints can be picked up for validation"
        ))));
    }
    let lease_days = lease_days_for(pool, project_id).await?;
    let variant = variant_for(Some(user_id));
    let holder: Option<i64> = sqlx::query_scalar(
        "select user_id from complaint_claims
          where complaint_id = $1 and released_at is null and expires_at > now()",
    )
    .bind(complaint_id)
    .fetch_optional(pool)
    .await?;
    match holder {
        Some(existing) if existing == user_id => {
            sqlx::query(
                "update complaint_claims
                    set expires_at = now() + make_interval(days => $2::int),
                        reminded_at = null, variant = $4
                  where complaint_id = $1 and user_id = $3 and released_at is null",
            )
            .bind(complaint_id)
            .bind(lease_days)
            .bind(user_id)
            .bind(variant)
            .execute(pool)
            .await?;
            return Ok(Ok(()));
        }
        Some(_) => {
            return Ok(Err(Refused::Held(format!(
                "another contributor holds the claim on complaint {complaint_id}"
            ))));
        }
        None => {}
    }
    let inserted = sqlx::query(
        "insert into complaint_claims (complaint_id, user_id, claimed_at, released_at, expires_at, reminded_at, variant)
         values ($1, $2, now(), null, now() + make_interval(days => $3::int), null, $4)
         on conflict (complaint_id, user_id) do update
           set claimed_at = now(), released_at = null, expires_at = excluded.expires_at,
               reminded_at = null, variant = excluded.variant",
    )
    .bind(complaint_id)
    .bind(user_id)
    .bind(lease_days)
    .bind(variant)
    .execute(pool)
    .await;
    if let Err(error) = inserted {
        if matches!(&error, sqlx::Error::Database(db) if db.code().as_deref() == Some("23505")) {
            return Ok(Err(Refused::Held(format!(
                "another contributor holds the claim on complaint {complaint_id}"
            ))));
        }
        return Err(error);
    }
    Ok(Ok(()))
}

/// Extend a complaint lease you hold.
///
/// # Errors
/// `sqlx::Error`.
pub async fn renew(
    pool: &PgPool,
    project_id: i64,
    complaint_id: i64,
    user_id: i64,
) -> Result<Result<(), Refused>, sqlx::Error> {
    crate::feature_work::sweep_leases(pool).await?;
    let lease_days = lease_days_for(pool, project_id).await?;
    let renewed = sqlx::query(
        "update complaint_claims
            set expires_at = now() + make_interval(days => $3::int), reminded_at = null
          where complaint_id = $1 and user_id = $2 and released_at is null
            and complaint_id in (select id from complaints where project_id = $4)",
    )
    .bind(complaint_id)
    .bind(user_id)
    .bind(lease_days)
    .bind(project_id)
    .execute(pool)
    .await?;
    if renewed.rows_affected() == 0 {
        return Ok(Err(Refused::NotFound));
    }
    Ok(Ok(()))
}

/// Withdraw a complaint claim.
///
/// # Errors
/// `sqlx::Error`.
pub async fn release(
    pool: &PgPool,
    project_id: i64,
    complaint_id: i64,
    user_id: i64,
) -> Result<Result<(), Refused>, sqlx::Error> {
    crate::feature_work::sweep_leases(pool).await?;
    let released = sqlx::query(
        "update complaint_claims set released_at = now()
          where complaint_id = $1 and user_id = $2 and released_at is null
            and complaint_id in (select id from complaints where project_id = $3)",
    )
    .bind(complaint_id)
    .bind(user_id)
    .bind(project_id)
    .execute(pool)
    .await?;
    if released.rows_affected() == 0 {
        return Ok(Err(Refused::NotFound));
    }
    Ok(Ok(()))
}

/// When the caller's live lease on this complaint ends, as Unix seconds.
///
/// # Errors
/// `sqlx::Error`.
pub async fn active_claim_until(
    pool: &PgPool,
    complaint_id: i64,
    user_id: i64,
) -> Result<Option<f64>, sqlx::Error> {
    sqlx::query_scalar(
        "select extract(epoch from expires_at)::double precision from complaint_claims
          where complaint_id = $1 and user_id = $2 and released_at is null and expires_at > now()",
    )
    .bind(complaint_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await
}
