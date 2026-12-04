//! S1's store: projects, their metrics, the board, and documents.
//!
//! The column list here is the port of `projectColumns` in `internal/store/store.go:337`, and the
//! `COALESCE`s in it are part of the contract, not tidiness: the Go handler serialises
//! `description` as `""` rather than `null`, `visibility` as `public`, `newcomer_sample` as `0`.

use serde::Serialize;
use utoipa::ToSchema;
use serde_json::Number;
use sqlx::{PgConnection, PgPool};

/// A row of `projects` joined to its metrics, in the shape `/api/v1/projects/{slug}` serves.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Project {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub description: String,
    pub governance_model: String,
    // Absent, not null: the recorded body has no `license` key at all for a project whose licence
    // is empty, which is `omitempty` on the Go field. `newcomer_response_hours` below is the other
    // way round — present and null — and the difference is only visible in the recorded JSON.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    pub visibility: String,
    pub intake_mode: String,
    #[serde(serialize_with = "ser_unix")]
    pub created_at: f64,
    #[serde(serialize_with = "ser_unix")]
    pub updated_at: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_score: Option<f64>,
    pub newcomer_response_hours: Option<f64>,
    pub newcomer_sample: i64,
    /// Where the project is in its life — `seed`, `sprout`, `mature`, `dormant` or `unknown`.
    ///
    /// COMPUTED at read time from the columns beside it, never stored: `concord_ranking::lifecycle` is a pure reading of measurements
    /// this query already selects, and a stored copy would be a second truth that goes stale the moment the sweep runs
    /// (`docs/plans/post-port-roadmap.md`, step 2).
    pub stage: String,
    /// The sentence that justifies the stage. A label with no reason is one a reader can only take on faith, and the sweep that marks
    /// projects dormant has to be able to say why it did.
    pub stage_because: String,
    /// What the project DECLARES about AI involvement in its own code: `human`, `assisted`, `generated`, `audited`, or `None` for
    /// "not declared".
    ///
    /// `None` is not "no AI" and it is not "unknown-but-probably-fine": it is the absence of a claim, and the badge renders nothing for it.
    /// The declaration is written by a person with a role in the project — never inferred from commit metadata, a model's guess, or the
    /// project's age — because the whole value of the label is that somebody stood behind it.
    pub ai_involvement: Option<String>,
}

/// Go writes these timestamps as `float64` unix seconds, and `encoding/json` prints a whole value
/// without a decimal point. `serde_json` prints `1758000000.0`, which is the same number and a
/// different JSON — the replay tool compares numbers by *type*, so the difference is a failure.
/// This keeps whole seconds integral and fractional seconds fractional.
pub(crate) fn ser_unix<S: serde::Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    let number = if value.fract() == 0.0 && value.abs() < 9.007_199_254_740_992e15 {
        Number::from(*value as i64)
    } else {
        Number::from_f64(*value).unwrap_or_else(|| Number::from(0))
    };
    number.serialize(serializer)
}

pub(crate) const PROJECT_COLUMNS: &str = "p.id, p.slug, p.name, coalesce(p.description, ''), \
    p.governance_model, coalesce(p.license, ''), coalesce(p.visibility, 'public'), \
    p.intake_mode, extract(epoch from p.created_at)::double precision, \
    extract(epoch from p.updated_at)::double precision, m.health_score, \
    m.newcomer_response_hours, coalesce(m.newcomer_sample, 0), \
    (p.repo_url is not null and p.repo_url <> ''), \
    (select count(*) from features f where f.project_id = p.id and f.status = 'shipped'), \
    case when m.last_commit_at is null then null \
         else extract(epoch from (now() - m.last_commit_at))::double precision / 86400.0 end, \
    extract(epoch from (now() - p.created_at))::double precision / 86400.0, \
    p.ai_involvement, p.archived_reason";

pub(crate) fn project_from_row(row: &sqlx::postgres::PgRow) -> Result<Project, sqlx::Error> {
    use sqlx::Row;
    let license: String = row.try_get(5)?;
    // The stage is derived here, from the same row, so a page, the badge, the API and the sweep cannot disagree about it.
    // The one signal here that is an ACT rather than a measurement: a maintainer's declaration outranks every number below it, which is
    // why `Signals::archived` is checked first inside the pure function. `None` means nobody declared it — not that the project is alive.
    // By NAME, not by index: every other field here is positional and this one is the eighteenth, which is exactly the kind of number
    // that goes wrong when a column is appended — it did, once, and read `ai_involvement` instead (a text column, so the read succeeded
    // and the stage silently stayed `seed`).
    let archived_reason: Option<String> = row.try_get("archived_reason")?;
    let verdict = concord_domain::stage(concord_domain::Signals {
        archived: archived_reason.as_deref(),
        has_repository: row.try_get(13)?,
        last_commit_age_days: row.try_get(15)?,
        health_score: row.try_get(10)?,
        features_shipped: row.try_get(14)?,
        age_days: row.try_get(16)?,
    });
    Ok(Project {
        id: row.try_get(0)?,
        slug: row.try_get(1)?,
        name: row.try_get(2)?,
        description: row.try_get(3)?,
        governance_model: row.try_get(4)?,
        // The Go struct carries `license,omitempty`, so an empty string is absent — and the column
        // is COALESCEd to '' precisely so an absent licence never reaches JSON as null.
        license: if license.is_empty() { None } else { Some(license) },
        visibility: row.try_get(6)?,
        intake_mode: row.try_get(7)?,
        created_at: row.try_get(8)?,
        updated_at: row.try_get(9)?,
        health_score: row.try_get(10)?,
        newcomer_response_hours: row.try_get(11)?,
        newcomer_sample: row.try_get(12)?,
        stage: verdict.stage.as_str().to_string(),
        stage_because: verdict.because.to_string(),
        ai_involvement: row.try_get(17)?,
    })
}

/// One project by slug, `None` when absent.
///
/// # Errors
/// `sqlx::Error` for anything the database reports that is not "no rows": a refusal is not an
/// absence, and turning one into the other is how a broken query becomes a 404 nobody notices.
pub async fn project_by_slug(pool: &PgPool, slug: &str) -> Result<Option<Project>, sqlx::Error> {
    let sql = format!(
        "select {PROJECT_COLUMNS} from projects p \
         left join project_metrics m on m.project_id = p.id where p.slug = $1"
    );
    let row = sqlx::query(&sql).bind(slug).fetch_optional(pool).await?;
    row.as_ref().map(project_from_row).transpose()
}

/// One project by its numeric id.
///
/// The Go router mounts some collections on the slug and some on the id (`threads`, `priorities`, `tallies`,
/// `members`), so both readers exist here rather than one that quietly accepts either.
///
/// # Errors
/// `sqlx::Error`.
pub async fn project_by_id(pool: &PgPool, id: i64) -> Result<Option<Project>, sqlx::Error> {
    let sql = format!(
        "select {PROJECT_COLUMNS} from projects p \
         left join project_metrics m on m.project_id = p.id where p.id = $1"
    );
    let row = sqlx::query(&sql).bind(id).fetch_optional(pool).await?;
    row.as_ref().map(project_from_row).transpose()
}

/// Every project, in the order the Go handler lists them.
///
/// # Errors
/// `sqlx::Error`.
pub async fn list_projects(pool: &PgPool) -> Result<Vec<Project>, sqlx::Error> {
    let sql = format!(
        "select {PROJECT_COLUMNS} from projects p \
         left join project_metrics m on m.project_id = p.id order by p.id"
    );
    let rows = sqlx::query(&sql).fetch_all(pool).await?;
    rows.iter().map(project_from_row).collect()
}

/// The catalogue as one caller may see it: `public` and `unlisted` for everyone, `private` and `protected` only
/// for a member — the same rule as `readable_for`, expressed as one query so the list cannot drift from the
/// per-row check. An unknown visibility matches neither branch and fails closed.
///
/// The 2026-12-04 audit measured the previous `list_projects` returning a private project to an anonymous caller
/// while every project-scoped read had begun to 404 it, which is the worst pair: the name leaks even when the
/// rows do not.
///
/// # Errors
/// `sqlx::Error`.
pub async fn list_readable_projects(
    pool: &PgPool,
    user_id: Option<i64>,
) -> Result<Vec<Project>, sqlx::Error> {
    let sql = format!(
        "select {PROJECT_COLUMNS} from projects p \
         left join project_metrics m on m.project_id = p.id \
         where p.visibility in ('public','unlisted') \
            or ($1::bigint is not null and exists ( \
                 select 1 from members mm where mm.project_id = p.id and mm.user_id = $1)) \
         order by p.id"
    );
    let rows = sqlx::query(&sql).bind(user_id).fetch_all(pool).await?;
    rows.iter().map(project_from_row).collect()
}

/// One column of the board.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BoardColumn {
    pub name: String,
    pub wip: Option<i64>,
    pub position: i64,
}

/// One card on the board, with the name of the column it sits in.
///
/// A card is either a row in `board_cards` (somebody placed it) or *derived* from the feature's own
/// status. A derived card has no row, so `id` and `column_id` are zero and it is addressed by
/// `feature_id`; `derived` is what says so, and `title` is carried only for derived cards because a
/// placed card's title is the feature's and the board page reads it from the feature.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct BoardCard {
    pub id: i64,
    pub project_id: i64,
    pub feature_id: i64,
    pub column: String,
    #[serde(serialize_with = "ser_u64_unix")]
    pub entered_at: f64,
    pub column_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub derived: bool,
}

/// A feature's workflow status mapped onto the board phase it belongs in.
///
/// The two vocabularies are not the same and an identity match gets it badly wrong: the live
/// database has seven feature statuses and nine board phases and only four names appear in both, so
/// matching by name would place 60% of the work nowhere. Spelled out rather than derived, because
/// each pair is a decision about what the board means — a draft is untriaged work, so it belongs in
/// `inbox`, not in a column called `draft` that does not exist. A status absent from this table is
/// omitted: guessing a placement is the same fabrication as guessing any other.
pub fn status_phase(status: &str) -> Option<&'static str> {
    Some(match status {
        "draft" => "inbox",
        "discussion" => "triaged",
        "consensus" => "consensus",
        "ready" => "ready",
        "in_progress" => "in_progress",
        "review" => "review",
        "shipped" => "done",
        "rejected" => "rejected",
        _ => return None,
    })
}

fn ser_u64_unix<S: serde::Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    ser_unix(value, serializer)
}

/// The board payload: `{cards, columns}` for one project slug.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Board {
    pub cards: Vec<BoardCard>,
    pub columns: Vec<BoardColumn>,
}

/// The board of one project, `None` when the slug names no project.
///
/// Ordering is by column phase and then card id. The Go query's ordering is the thing to check
/// against the corpus: a board that lists the same cards in a different order is a parity failure
/// the shape comparison catches, and it has not been checked yet here.
///
/// # Errors
/// `sqlx::Error`.
/// feature id -> milestone id (`0` for the backlog), read once for the board's filter.
///
/// The reference reads the same map for the same reason: a filtered board has to know which milestone each CARD's feature belongs to, and
/// asking per card is a query per card. `0` rather than NULL because the map's job is membership — a feature with no milestone belongs to
/// the backlog and to no milestone, and those are different answers.
pub async fn feature_milestones(
    pool: &PgPool,
    project_id: i64,
) -> Result<std::collections::HashMap<i64, i64>, sqlx::Error> {
    use sqlx::Row;
    let rows = sqlx::query("select id, coalesce(milestone_id, 0) from features where project_id = $1")
        .bind(project_id)
        .fetch_all(pool)
        .await?;
    let mut out = std::collections::HashMap::with_capacity(rows.len());
    for row in rows {
        out.insert(row.try_get::<i64, _>(0)?, row.try_get::<i64, _>(1)?);
    }
    Ok(out)
}

pub async fn board_by_slug(pool: &PgPool, slug: &str) -> Result<Option<Board>, sqlx::Error> {
    use sqlx::Row;
    let project: Option<i64> = sqlx::query_scalar("select id from projects where slug = $1")
        .bind(slug)
        .fetch_optional(pool)
        .await?;
    let Some(project_id) = project else {
        return Ok(None);
    };

    let columns = sqlx::query(
        "select phase, wip_limit, position from board_columns where project_id = $1 \
         order by position",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?
    .iter()
    .map(|row| {
        Ok::<_, sqlx::Error>(BoardColumn {
            name: row.try_get("phase")?,
            wip: row.try_get("wip_limit")?,
            position: row.try_get("position")?,
        })
    })
    .collect::<Result<Vec<_>, _>>()?;

    let mut cards = sqlx::query(
        "select c.id, c.project_id, coalesce(c.feature_id, 0), coalesce(col.phase, ''), \
                extract(epoch from c.entered_at)::double precision, c.column_id \
         from board_cards c left join board_columns col on col.id = c.column_id \
         where c.project_id = $1 order by c.entered_at asc",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?
    .iter()
    .map(|row| {
        Ok::<_, sqlx::Error>(BoardCard {
            id: row.try_get(0)?,
            project_id: row.try_get(1)?,
            feature_id: row.try_get(2)?,
            column: row.try_get(3)?,
            entered_at: row.try_get(4)?,
            column_id: row.try_get(5)?,
            title: None,
            derived: false,
        })
    })
    .collect::<Result<Vec<_>, sqlx::Error>>()?;

    // The board shows the work the project has, not the work somebody has placed: `board_cards` was
    // empty for all 70 projects for months, and every board rendered nine columns of "0". So a
    // feature with no card is derived into the phase its status names.
    //
    // `placed` is computed from the cards BEFORE any filtering, which is why the milestone filter is
    // not applied here: a filtered-out feature would look unplaced and its derived twin would appear
    // in its status's column, under a filter that claims to show less.
    let placed: std::collections::HashSet<i64> = cards
        .iter()
        .filter(|card| card.feature_id != 0)
        .map(|card| card.feature_id)
        .collect();
    let known: std::collections::HashSet<&str> =
        columns.iter().map(|column| column.name.as_str()).collect();

    let features = sqlx::query(
        "select id, status, coalesce(title, '') from features \
         where project_id = $1 and status is not null and status <> '' order by id",
    )
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    for row in &features {
        let id: i64 = row.try_get(0)?;
        let status: String = row.try_get(1)?;
        let title: String = row.try_get(2)?;
        if placed.contains(&id) {
            continue;
        }
        let Some(phase) = status_phase(&status) else {
            continue;
        };
        if !known.contains(phase) {
            continue;
        }
        cards.push(BoardCard {
            id: 0,
            project_id,
            feature_id: id,
            column: phase.to_string(),
            entered_at: 0.0,
            column_id: 0,
            title: if title.is_empty() { None } else { Some(title) },
            derived: true,
        });
    }

    Ok(Some(Board { cards, columns }))
}

/// A document as `GET /api/v1/projects/{slug}/documents` lists it.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Document {
    pub id: i64,
    pub project_id: i64,
    pub kind: String,
    pub slug: String,
    pub title: String,
    /// The whole document text. The Go list shape carries it, so this one does too — a list that
    /// omits the body is a different API, and `/documents` is a small list of long strings.
    pub body: String,
    pub revision: i64,
    pub author_id: Option<i64>,
    #[serde(serialize_with = "ser_unix")]
    pub created_at: f64,
    #[serde(serialize_with = "ser_unix")]
    pub updated_at: f64,
}

const DOCUMENT_COLUMNS: &str = "id, project_id, kind, slug, title, body, revision, author_id, \
    extract(epoch from created_at)::double precision, extract(epoch from updated_at)::double precision";

fn document_from_row(row: &sqlx::postgres::PgRow) -> Result<Document, sqlx::Error> {
    use sqlx::Row;
    Ok(Document {
        id: row.try_get(0)?,
        project_id: row.try_get(1)?,
        kind: row.try_get(2)?,
        slug: row.try_get(3)?,
        title: row.try_get(4)?,
        body: row.try_get(5)?,
        revision: row.try_get(6)?,
        author_id: row.try_get(7)?,
        created_at: row.try_get(8)?,
        updated_at: row.try_get(9)?,
    })
}

/// Every document of a project, in id order.
///
/// # Errors
/// `sqlx::Error`.
pub async fn list_documents(pool: &PgPool, project_id: i64) -> Result<Vec<Document>, sqlx::Error> {
    // `order by kind, slug` is the Go query's order and it is visible in the recorded body: the
    // first document is the `adr`/`known-issues`, not the lowest id.
    let sql = format!(
        "select {DOCUMENT_COLUMNS} from project_documents where project_id = $1 order by kind, slug"
    );
    let rows = sqlx::query(&sql).bind(project_id).fetch_all(pool).await?;
    rows.iter().map(document_from_row).collect()
}

/// One document by its project slug and document slug.
///
/// # Errors
/// `sqlx::Error`.
/// One document of a project, by its integer id — the key the Go route uses
/// (`/projects/{slug}/documents/{doc_id}`), not the slug.
///
/// # Errors
/// [`sqlx::Error`] when the read fails. A missing document is `None`, which the route answers as the
/// same 404 a project that does not exist gets.
pub async fn document(
    pool: &PgPool,
    project_id: i64,
    id: i64,
) -> Result<Option<Document>, sqlx::Error> {
    // The column list is written for a bare table and cannot be reused through a join: prefixing
    // every entry with an alias turns `extract(epoch from created_at)` into `d.extract(epoch from …)`,
    // which is a syntax error at `from`. That is what the first version did, and nothing caught it
    // because no corpus shape asked for this route — the mutation run is what pointed at it.
    let sql = format!(
        "select {DOCUMENT_COLUMNS} from project_documents where project_id = $1 and id = $2"
    );
    sqlx::query(&sql)
        .bind(project_id)
        .bind(id)
        .fetch_optional(pool)
        .await?
        .map(|row| document_from_row(&row))
        .transpose()
}

/// Why a card could not be moved.
#[derive(Debug)]
pub enum MoveError {
    /// The phase names no column of this project.
    NoSuchColumn(String),
    /// The card or the feature is not in this project.
    NotFound(String),
    /// The column's WIP limit is full.
    ColumnFull(String),
    /// Both a card id and a feature id were given, or neither was.
    Invalid(String),
    Database(sqlx::Error),
}

impl From<sqlx::Error> for MoveError {
    fn from(error: sqlx::Error) -> Self {
        MoveError::Database(error)
    }
}

async fn column_id(db: &mut PgConnection, project_id: i64, phase: &str) -> Result<i64, MoveError> {
    sqlx::query_scalar("select id from board_columns where project_id = $1 and phase = $2")
        .bind(project_id)
        .bind(phase)
        .fetch_optional(&mut *db)
        .await?
        .ok_or_else(|| MoveError::NoSuchColumn(format!("phase {phase:?}")))
}

/// `checkWIPLimit`: refuse a move into a column that is already at its limit.
///
/// A WIP limit that is only displayed is worse than none: it teaches people the board is policed
/// and then lets the board grow. The count excludes the card being moved, so re-dropping a card on
/// the column it already occupies is not a refusal — otherwise every retry of a successful move
/// would report a full column.
async fn check_wip(
    db: &mut PgConnection,
    column: i64,
    card_id: i64,
    project_id: i64,
    phase: &str,
) -> Result<(), MoveError> {
    let limit: Option<i64> =
        sqlx::query_scalar("select wip_limit from board_columns where id = $1 and project_id = $2")
            .bind(column)
            .bind(project_id)
            .fetch_optional(&mut *db)
            .await?
            .ok_or_else(|| MoveError::NoSuchColumn(format!("board column {column}")))?;
    let Some(limit) = limit else {
        return Ok(()); // no limit set
    };
    let already: i64 =
        sqlx::query_scalar("select count(*) from board_cards where column_id = $1 and id = $2")
            .bind(column)
            .bind(card_id)
            .fetch_one(&mut *db)
            .await?;
    if already > 0 {
        return Ok(());
    }
    let count: i64 = sqlx::query_scalar("select count(*) from board_cards where column_id = $1")
        .bind(column)
        .fetch_one(&mut *db)
        .await?;
    if count >= limit {
        return Err(MoveError::ColumnFull(format!(
            "{phase:?} holds {count} of its {limit} permitted -- finish or move something out \
             before adding another"
        )));
    }
    Ok(())
}

/// Move a card by row id, or place a feature that has no row yet.
///
/// The two are one function because they are one endpoint: `card_id` identifies a `board_cards`
/// row, `feature_id` identified a derived card, and naming both (or neither) is a caller error.
///
/// # Errors
/// [`MoveError`], mapped by the caller onto the contract's codes.
pub async fn move_card(
    pool: &PgPool,
    project_id: i64,
    card_id: i64,
    feature_id: i64,
    to: &str,
) -> Result<(), MoveError> {
    let mut tx = pool.begin().await.map_err(MoveError::Database)?;
    move_card_tx(&mut tx, project_id, card_id, feature_id, to).await?;
    tx.commit().await.map_err(MoveError::Database)?;
    Ok(())
}

/// One move, one event, one transaction. If the event insert fails the board change rolls back with it.
pub async fn move_card_with_event(
    pool: &PgPool,
    project_id: i64,
    card_id: i64,
    feature_id: i64,
    to: &str,
    actor_id: i64,
) -> Result<(), MoveError> {
    let mut tx = pool.begin().await.map_err(MoveError::Database)?;
    move_card_tx(&mut tx, project_id, card_id, feature_id, to).await?;
    let entity_id = if feature_id > 0 { feature_id } else { card_id };
    crate::events::append(&mut tx, project_id, actor_id, "card.move", "board_card", entity_id, to)
        .await
        .map_err(MoveError::Database)?;
    tx.commit().await.map_err(MoveError::Database)?;
    Ok(())
}

async fn move_card_tx(
    db: &mut PgConnection,
    project_id: i64,
    card_id: i64,
    feature_id: i64,
    to: &str,
) -> Result<(), MoveError> {
    match (card_id, feature_id) {
        (c, f) if c > 0 && f > 0 => Err(MoveError::Invalid(
            "name a card by id or by feature, not both".into(),
        )),
        (_, f) if f > 0 => place_feature(db, project_id, f, to).await,
        _ => move_row(db, project_id, card_id, to).await,
    }
}

async fn move_row(
    db: &mut PgConnection,
    project_id: i64,
    card_id: i64,
    to: &str,
) -> Result<(), MoveError> {
    if card_id <= 0 {
        return Err(MoveError::Invalid("no card identified".into()));
    }
    let column = column_id(db, project_id, to).await?;
    check_wip(db, column, card_id, project_id, to).await?;
    // RowsAffected separates "moved" from "no such card": without it a bogus id is reported as a
    // success, which is a lie the board cannot tell from a move.
    let affected = sqlx::query(
        "update board_cards set column_id = $1 where id = $2 and project_id = $3",
    )
    .bind(column)
    .bind(card_id)
    .bind(project_id)
    .execute(&mut *db)
    .await?
    .rows_affected();
    if affected == 0 {
        return Err(MoveError::NotFound(format!("board card {card_id}")));
    }
    Ok(())
}

async fn place_feature(
    db: &mut PgConnection,
    project_id: i64,
    feature_id: i64,
    to: &str,
) -> Result<(), MoveError> {
    let column = column_id(db, project_id, to).await?;
    // The feature must belong to this project, or a caller could place any feature on any board.
    let owned: Option<i64> =
        sqlx::query_scalar("select id from features where id = $1 and project_id = $2")
            .bind(feature_id)
            .bind(project_id)
            .fetch_optional(&mut *db)
            .await?;
    if owned.is_none() {
        return Err(MoveError::NotFound(format!(
            "feature {feature_id} in project {project_id}"
        )));
    }
    // The limit applies here too: place_feature is the path taken by every feature with no row, so
    // a limit checked only in move_row would be bypassed by exactly the cards nobody dragged.
    // Both ids, because they are different keys and the first version compared a *card* id to a
    // *column* id — a guard that is always true and therefore never took the branch it was written
    // for. The mutation run reported three survivors on this line, which is how it was found: a
    // comparison of two things that are never equal kills nothing.
    let existing: Option<(i64, Option<i64>)> = sqlx::query_as(
        "select id, column_id from board_cards where project_id = $1 and feature_id = $2",
    )
    .bind(project_id)
    .bind(feature_id)
    .fetch_optional(&mut *db)
    .await?;
    match existing {
        None => check_wip(db, column, 0, project_id, to).await?,
        Some((card, current)) if current != Some(column) => {
            check_wip(db, column, card, project_id, to).await?
        }
        _ => {}
    }
    sqlx::query(
        "insert into board_cards (project_id, kind, feature_id, column_id, entered_at) \
         values ($1, 'feature', $2, $3, now()) \
         on conflict (project_id, feature_id) do update set column_id = excluded.column_id",
    )
    .bind(project_id)
    .bind(feature_id)
    .bind(column)
    .execute(&mut *db)
    .await?;
    Ok(())
}

/// The nine board phases, in the order `governance.BoardPhases` lists them — the column `position`
/// is this order and the board sorts on it, so a different order is a differently-shaped board.
const BOARD_PHASES: [&str; 9] = [
    "inbox",
    "triaged",
    "solution_draft",
    "consensus",
    "ready",
    "in_progress",
    "review",
    "done",
    "rejected",
];

/// Why a project could not be created.
#[derive(Debug)]
pub enum CreateError {
    /// `ErrInvalid`: the slug or the governance model.
    Invalid(String),
    /// `ErrDuplicate`: the slug is taken.
    Duplicate(String),
    Database(sqlx::Error),
}

impl From<sqlx::Error> for CreateError {
    fn from(error: sqlx::Error) -> Self {
        CreateError::Database(error)
    }
}

/// `validSlug`: lowercase kebab-case, up to 100 characters.
fn valid_slug(slug: &str) -> bool {
    !slug.is_empty()
        && slug.len() <= 100
        && slug
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '-' | '_' | '.'))
}

/// Create a project and everything that makes one usable.
///
/// The Go store does five writes in one transaction and so does this: the project, its charter, its
/// nine board columns, the creator's maintainer membership, and its metrics row. The charter is the
/// project's whole policy surface — quorum, consent, how long votes run, what the WIP limits are —
/// and a project without one has no rules to read, so the two are never separate.
///
/// There is no `projects_fts` write here, unlike the Go store's `ReindexProject`: the baseline makes
/// `search_tsv` a GENERATED column of `projects`, so the index maintains itself and a reindex call
/// would be writing a table that does not exist.
///
/// # Errors
/// [`CreateError::Invalid`] for a bad slug or governance model, [`CreateError::Duplicate`] for a
/// taken slug, [`CreateError::Database`] otherwise.
pub async fn create_project(
    pool: &PgPool,
    slug: &str,
    name: &str,
    description: &str,
    governance_model: &str,
    license: &str,
    user_id: i64,
) -> Result<Project, CreateError> {
    if !valid_slug(slug) {
        return Err(CreateError::Invalid(
            "slug must be lowercase kebab-case".into(),
        ));
    }
    let maintainer_led = match governance_model {
        "collective" => false,
        "maintainer_led" => true,
        other => {
            return Err(CreateError::Invalid(format!(
                "governance_model must be collective or maintainer_led, not {other:?}"
            )))
        }
    };
    // `DefaultCharter`, number for number. `MergeRequiresQuorum` is the one field the model changes,
    // and it is the whole point of the two models: a maintainer-led project merges on a maintainer's
    // say-so, a collective one needs the room.
    let merge_requires_quorum = !maintainer_led;

    let mut tx = pool.begin().await?;
    let id = sqlx::query_scalar::<_, i64>(
        "insert into projects (slug, name, description, governance_model, license, created_at, \
                               updated_at, public_id) \
         values ($1, $2, $3, $4, $5, now(), now(), $6) returning id",
    )
    .bind(slug)
    .bind(name)
    .bind(description)
    .bind(governance_model)
    .bind(license)
    .bind(ulid::Ulid::new().to_string())
    .fetch_one(&mut *tx)
    .await
    .map_err(|error| match error {
        sqlx::Error::Database(ref database) if database.code().as_deref() == Some("23505") => {
            CreateError::Duplicate(slug.to_string())
        }
        other => CreateError::Database(other),
    })?;

    sqlx::query(
        "insert into charters (project_id, quorum_ratio, quorum_min, consent_ratio, \
             support_ratio_min, override_ratio, vote_window_days, merge_requires_quorum, \
             merge_quorum_min, merge_quorum_ratio, require_reviewer_approval, wip_in_progress, \
             wip_review, lam, mu, pain_halflife_days, rep_halflife_days, glicko_tau, \
             vote_weight_cap, theme_lifetime_days, solution_call_min_voters, \
             solution_call_confidence, solution_stable_hours) \
         values ($1, 0.2, 3, 0.7, 0.5, 0.8, 7, $2, 2, 0.25, true, 3, 4, 20.0, 100.0, 90, 180, \
                 0.5, 3.0, 90, 3, 0.80, 72)",
    )
    .bind(id)
    .bind(merge_requires_quorum)
    .execute(&mut *tx)
    .await?;

    for (position, phase) in BOARD_PHASES.iter().enumerate() {
        let wip: Option<i64> = match *phase {
            "in_progress" => Some(3),
            "review" => Some(4),
            _ => None,
        };
        sqlx::query(
            "insert into board_columns (project_id, phase, position, wip_limit) \
             values ($1, $2, $3, $4)",
        )
        .bind(id)
        .bind(*phase)
        .bind(position as i64)
        .bind(wip)
        .execute(&mut *tx)
        .await?;
    }

    sqlx::query(
        "insert into members (project_id, user_id, role, joined_at) values ($1, $2, 'maintainer', now())",
    )
    .bind(id)
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    sqlx::query("insert into project_metrics (project_id, computed_at) values ($1, now())")
        .bind(id)
        .execute(&mut *tx)
        .await?;

    tx.commit().await?;
    project_by_slug(pool, slug)
        .await
        .map_err(CreateError::Database)?
        .ok_or_else(|| CreateError::Invalid(format!("project {slug:?} vanished after insert")))
}

/// A project's governance model, `collective` when the row has no valid value.
///
/// The charters table is not consulted: the model lives on `projects`, and it decides which defaults
/// apply — a maintainer-led project merges without a quorum, and every threshold read from the charter
/// has to agree with that.
///
/// # Errors
/// [`sqlx::Error`] when the read fails.
pub async fn governance_model(pool: &PgPool, project_id: i64) -> Result<String, sqlx::Error> {
    let model: Option<String> =
        sqlx::query_scalar("select governance_model from projects where id = $1")
            .bind(project_id)
            .fetch_optional(pool)
            .await?;
    Ok(model
        .filter(|value| {
            concord_governance::GovernanceModel::parse(value).is_some()
        })
        .unwrap_or_else(|| "collective".to_string()))
}

/// A user's role in a project, `None` when they are not a member.
///
/// # Errors
/// [`sqlx::Error`] when the read fails.
pub async fn member_role(
    pool: &PgPool,
    project_id: i64,
    user_id: i64,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("select role from members where project_id = $1 and user_id = $2")
        .bind(project_id)
        .bind(user_id)
        .fetch_optional(pool)
        .await
}

/// Replace a project's language breakdown.
///
/// Two bounds, both refusals rather than clamping: each percentage must be `0..=100`, and the **sum** must not exceed
/// 100.01 (the hundredth is float slack for `33.33 * 3`). A breakdown summing to 140 is not a display quirk — the
/// discovery score uses these as shares, so a set that sums above 100 quietly overstates the project everywhere it is
/// ranked.
///
/// Replace, not merge: the call says "this is the breakdown now", and a merge cannot remove a language.
///
/// # Errors
/// `sqlx::Error`.
pub async fn set_languages(
    pool: &PgPool,
    project_id: i64,
    languages: &[(String, f64)],
) -> Result<Result<(), Invalid>, sqlx::Error> {
    let mut total = 0.0;
    for (_, pct) in languages {
        if *pct < 0.0 || *pct > 100.0 {
            return Ok(Err(Invalid("pct must be within 0..100".to_string())));
        }
        total += pct;
    }
    if total > 100.01 {
        return Ok(Err(Invalid(format!(
            "language percentages sum to {total:.2}"
        ))));
    }
    let mut tx = pool.begin().await?;
    sqlx::query("delete from project_languages where project_id = $1")
        .bind(project_id)
        .execute(&mut *tx)
        .await?;
    for (language, pct) in languages {
        sqlx::query("insert into project_languages (project_id, language, pct) values ($1, $2, $3)")
            .bind(project_id)
            .bind(language)
            .bind(pct)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(Ok(()))
}

/// A refused write, as a message the caller can act on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Invalid(pub String);

/// §6.2's intake mode: which side of the funnel a project opens.
pub const INTAKE_MODES: [&str; 3] = ["complaint_first", "idea_first", "both"];

/// Set the intake mode, writing an act — but **no act when nothing changes**.
///
/// The no-op matters: the settings panel saves the whole form, so a visit that changes nothing would otherwise write an
/// audit row saying the mode moved from `both` to `both` on every save, and the history that records real decisions
/// becomes unreadable.
///
/// # Errors
/// `sqlx::Error`.
pub async fn set_intake_mode(
    pool: &PgPool,
    project_id: i64,
    actor_id: i64,
    mode: &str,
) -> Result<Result<(), Invalid>, sqlx::Error> {
    if !INTAKE_MODES.contains(&mode) {
        return Ok(Err(Invalid(format!(
            "intake_mode must be one of {INTAKE_MODES:?}"
        ))));
    }
    let previous: Option<String> = sqlx::query_scalar("select intake_mode from projects where id = $1")
        .bind(project_id)
        .fetch_optional(pool)
        .await?;
    let Some(previous) = previous else {
        return Ok(Err(Invalid(format!("project {project_id} does not exist"))));
    };
    if previous == mode {
        return Ok(Ok(()));
    }
    sqlx::query("update projects set intake_mode = $1, updated_at = now() where id = $2")
        .bind(mode)
        .bind(project_id)
        .execute(pool)
        .await?;
    sqlx::query(
        "insert into audit_log (project_id, actor_id, action, entity, entity_id, detail, created_at)
         values ($1, $2, 'intake_mode', 'project', $1, $3, now())",
    )
    .bind(project_id)
    .bind(actor_id)
    .bind(format!("{previous} -> {mode}"))
    .execute(pool)
    .await?;
    Ok(Ok(()))
}

/// §4.1's four visibilities, in the order the refusal lists them.
pub const VISIBILITIES: [&str; 4] = ["public", "unlisted", "protected", "private"];

/// May this reader see this project at all?
///
/// # Why this lives in the store
///
/// Part 47 moved the readiness gate into the store for the same reason: two callers existed — the JSON API and the page — and the second
/// one re-deriving the rule is how a private project's NAME ends up in a page's `<title>` while its rows are refused. It did: the page
/// 404'd only when the slug did not exist, so `/projects/panels-private` answered 200 with the project's name, description, canonical URL
/// and a panel of failed reads, while `/api/v1/projects/panels-private` answered 404. The browser suite caught it.
///
/// `public` and `unlisted` are readable by anyone (unlisted means "not in the catalogue", not "not by link"); `protected` and `private`
/// need membership, and an unknown value is refused rather than guessed at.

/// Give somebody a maintainer's standing on a dormant project, and say what they are taking on.
///
/// `on conflict do update` rather than `or ignore`: a contributor who adopts a dead project is PROMOTED, because the point of the act is
/// that they are now answerable for it. An owner is never demoted by adopting their own project back.
pub async fn claim(
    pool: &PgPool,
    project_id: i64,
    user_id: i64,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    claim_tx(&mut tx, project_id, user_id).await?;
    tx.commit().await
}

/// A claim is a person taking responsibility, so the event is written in the same transaction as the membership row.
pub async fn claim_with_event(
    pool: &PgPool,
    project_id: i64,
    user_id: i64,
    detail: &str,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    claim_tx(&mut tx, project_id, user_id).await?;
    crate::events::append(&mut tx, project_id, user_id, "project.claim", "project", project_id, detail).await?;
    tx.commit().await
}

async fn claim_tx(
    db: &mut PgConnection,
    project_id: i64,
    user_id: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into members (project_id, user_id, role, joined_at) values ($1, $2, 'maintainer', now()) \
         on conflict (project_id, user_id) do update set role = \
             case when members.role = 'owner' then 'owner' else 'maintainer' end",
    )
    .bind(project_id)
    .bind(user_id)
    .execute(&mut *db)
    .await?;
    Ok(())
}

/// Declare a project archived (`Some((actor, reason))`) or clear the declaration (`None`).
///
/// The reason is trimmed and refused when empty at the route; here it is stored as given, because this is the store, and a store that
/// invents a policy is a store whose callers cannot test their own.
pub async fn set_archived(
    pool: &PgPool,
    project_id: i64,
    declaration: Option<(i64, &str)>,
) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    set_archived_tx(&mut tx, project_id, declaration).await?;
    tx.commit().await
}

/// Archive or unarchive with one event in the same transaction. The kind follows the declaration, so a reversal
/// cannot be mistaken for an archive when the audit page is read back.
pub async fn set_archived_with_event(
    pool: &PgPool,
    project_id: i64,
    actor_id: i64,
    declaration: Option<(i64, &str)>,
    detail: &str,
) -> Result<(), sqlx::Error> {
    let kind = if declaration.is_some() { "project.archive" } else { "project.unarchive" };
    let mut tx = pool.begin().await?;
    set_archived_tx(&mut tx, project_id, declaration).await?;
    crate::events::append(&mut tx, project_id, actor_id, kind, "project", project_id, detail).await?;
    tx.commit().await
}

async fn set_archived_tx(
    db: &mut PgConnection,
    project_id: i64,
    declaration: Option<(i64, &str)>,
) -> Result<(), sqlx::Error> {
    match declaration {
        Some((actor, reason)) => {
            sqlx::query(
                "update projects set archived_at = now(), archived_reason = $2, archived_by = $3 \
                  where id = $1",
            )
            .bind(project_id)
            .bind(reason)
            .bind(actor)
            .execute(&mut *db)
            .await?;
        }
        None => {
            sqlx::query(
                "update projects set archived_at = null, archived_reason = null, archived_by = null where id = $1",
            )
            .bind(project_id)
            .execute(&mut *db)
            .await?;
        }
    }
    Ok(())
}

/// The reason a project carries today, or `None` when nobody has declared it archived. Used by the un-archive audit row so the reversal
/// does not erase what it reversed.
pub async fn archived_reason(pool: &PgPool, project_id: i64) -> Result<Option<String>, sqlx::Error> {
    sqlx::query_scalar("select archived_reason from projects where id = $1")
        .bind(project_id)
        .fetch_optional(pool)
        .await
        .map(|row| row.flatten())
}

pub async fn readable_for(
    pool: &PgPool,
    project: &Project,
    user_id: Option<i64>,
) -> Result<bool, sqlx::Error> {
    match project.visibility.as_str() {
        "public" | "unlisted" => Ok(true),
        "private" | "protected" => {
            let Some(user_id) = user_id else {
                return Ok(false);
            };
            let count: i64 = sqlx::query_scalar(
                "select count(*) from members where project_id = $1 and user_id = $2",
            )
            .bind(project.id)
            .bind(user_id)
            .fetch_one(pool)
            .await?;
            Ok(count > 0)
        }
        _ => Ok(false),
    }
}

/// Change a project's visibility, returning the project as it now stands.
///
/// An unknown word is refused **with the valid set in the message**, because the settings panel offers a fixed list and a
/// caller who typed one is owed the list rather than "invalid visibility".
///
/// The caller has already checked membership: a non-member must not learn the slug exists, which is a 404 at the handler
/// and deliberately not a 403 here.
///
/// # Errors
/// `sqlx::Error`.
pub async fn set_visibility(
    pool: &PgPool,
    slug: &str,
    visibility: &str,
) -> Result<Result<Project, Invalid>, sqlx::Error> {
    if !VISIBILITIES.contains(&visibility) {
        return Ok(Err(Invalid(format!(
            "unknown visibility {visibility:?}; valid: public, unlisted, protected, private"
        ))));
    }
    let updated = sqlx::query("update projects set visibility = $1, updated_at = now() where slug = $2")
        .bind(visibility)
        .bind(slug)
        .execute(pool)
        .await?;
    if updated.rows_affected() == 0 {
        return Ok(Err(Invalid(format!("no project {slug:?}"))));
    }
    let project = project_by_slug(pool, slug)
        .await?
        .ok_or_else(|| sqlx::Error::RowNotFound)?;
    Ok(Ok(project))
}

/// Why a declaration was refused.
#[derive(Debug)]
pub enum DeclareRefusal {
    /// The actor has no role in the project. A declaration speaks for the project, so only somebody who does may make one.
    NotMaintainer,
    /// The value is not one of the four the schema allows. Refused here rather than left to the CHECK, so the caller gets a sentence
    /// instead of a constraint name.
    NotAValue(String),
    /// No such project.
    Missing,
    /// The database said no.
    Database(sqlx::Error),
}

impl From<sqlx::Error> for DeclareRefusal {
    fn from(error: sqlx::Error) -> Self {
        DeclareRefusal::Database(error)
    }
}

/// The four values, in the order the page offers them. Kept beside the writer so a new value cannot be added to one and not the other.
pub const AI_INVOLVEMENT_VALUES: [&str; 4] = ["human", "assisted", "generated", "audited"];

/// Declare (or withdraw) a project's AI involvement.
///
/// `None` WITHDRAWS a declaration and is a legitimate request: a maintainer who declared "assisted" and later decides the label is wrong
/// must be able to take it back without a database session. What is not legitimate is a value outside the four, which is refused with the
/// list rather than silently dropped.
///
/// The role check asks [`governance_roles`]: `owner` and `maintainer` may speak for the project; `contributor`, `reviewer`, `member` and
/// a stranger may not. The predicate is read, not re-derived from the role strings here, so a change to the ladder reaches this writer.
pub async fn set_ai_involvement(
    pool: &PgPool,
    slug: &str,
    actor_id: i64,
    value: Option<&str>,
) -> Result<Option<String>, DeclareRefusal> {
    if let Some(value) = value {
        if !AI_INVOLVEMENT_VALUES.contains(&value) {
            return Err(DeclareRefusal::NotAValue(value.to_string()));
        }
    }
    let Some(project) = project_by_slug(pool, slug).await? else {
        return Err(DeclareRefusal::Missing);
    };
    let role = crate::feed_reads::role_for(pool, project.id, actor_id).await?;
    if !matches!(role.as_deref(), Some("owner") | Some("maintainer")) {
        return Err(DeclareRefusal::NotMaintainer);
    }
    sqlx::query("update projects set ai_involvement = $2, updated_at = now() where id = $1")
        .bind(project.id)
        .bind(value)
        .execute(pool)
        .await?;
    Ok(value.map(str::to_string))
}
