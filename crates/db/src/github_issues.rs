//! Writes for mirrored GitHub issues.
//!
//! The row is a verified draft, not a contribution: it keeps the issue's own identity and source URL,
//! gets a machine author with no trust, and carries no audit row that would make the import look like a
//! person filing a feature. Closed issues move to `done`, which is outside the comparison statuses.

use sqlx::PgPool;

/// Find-or-create the instance's GitHub mirror identity.
///
/// A fixed username is deliberate: the importer must always write as the same machine, and a conflict
/// means the identity already exists, not that a human account was hijacked.
///
/// # Errors
/// `sqlx::Error` when the identity cannot be ensured.
pub async fn ensure_system_author(pool: &PgPool) -> Result<i64, sqlx::Error> {
    sqlx::query(
        "insert into users (username, public_id, created_at) values ('system.github', $1, now()) \
         on conflict (username) do nothing",
    )
    .bind(ulid::Ulid::new().to_string())
    .execute(pool)
    .await?;
    sqlx::query_scalar("select id from users where username = 'system.github'")
        .fetch_one(pool)
        .await
}

/// What the mirror currently holds for one issue, for `--dry-run` previews.
///
/// # Errors
/// `sqlx::Error` when the read fails.
pub async fn issue_state(
    pool: &PgPool,
    public_id: &str,
) -> Result<Option<(String, String, String)>, sqlx::Error> {
    sqlx::query_as("select title, body, status from features where public_id = $1")
        .bind(public_id)
        .fetch_optional(pool)
        .await
}

/// Upsert one mirrored issue keyed by its namespaced `public_id`.
///
/// Returns `true` only when a row was inserted or actually changed, so a second identical sync can
/// report `unchanged` instead of claiming it wrote N rows again.
///
/// # Errors
/// `sqlx::Error` when the write fails.
pub async fn upsert_issue(
    pool: &PgPool,
    project_id: i64,
    author_id: i64,
    public_id: &str,
    title: &str,
    body: &str,
    status: &str,
) -> Result<bool, sqlx::Error> {
    let existing: Option<i64> = sqlx::query_scalar("select id from features where public_id = $1")
        .bind(public_id)
        .fetch_optional(pool)
        .await?;
    match existing {
        Some(id) => {
            let result = sqlx::query(
                "update features set title = $2, body = $3, status = $4, updated_at = now() \
                 where id = $1 and (title, body, status) is distinct from ($2, $3, $4)",
            )
            .bind(id)
            .bind(title)
            .bind(body)
            .bind(status)
            .execute(pool)
            .await?;
            Ok(result.rows_affected() == 1)
        }
        None => {
            sqlx::query(
                "insert into features (project_id, author_id, title, body, effort, status, \
                 elo_r, elo_rd, elo_vol, strategic_weight, created_at, updated_at, public_id, origin) \
                 values ($1, $2, $3, $4, 'M', $5, 1500, 350, 0.06, 1.0, now(), now(), $6, 'import.github')",
            )
            .bind(project_id)
            .bind(author_id)
            .bind(title)
            .bind(body)
            .bind(status)
            .bind(public_id)
            .execute(pool)
            .await?;
            Ok(true)
        }
    }
}
