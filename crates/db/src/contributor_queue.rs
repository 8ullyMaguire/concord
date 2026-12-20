//! The contributor queue: claimable work ranked by usefulness to more people.
//!
//! Ranking is a pure function (`score` / `rank`) over facts the database already stores, so the
//! policy can be tested without a database and the explanation quotes the same numbers that
//! ordered the list. The SQL side only fetches candidates, applies viewer preferences and
//! excludes items somebody holds.
//!
//! V2 adds: open complaints as claimable work, project lease lengths, personal interests /
//! languages (with a first-contribution boost), a deterministic `balanced` / `issue_first` A/B
//! preset recorded on claims, active leases, and a retention report.

use std::collections::HashSet;

use sqlx::postgres::PgRow;
use sqlx::{PgPool, Row};

/// The deterministic preset for a viewer; mirrors `concord_db::feature_work::variant_for`.
fn variant_for(user_id: Option<i64>) -> String {
    crate::feature_work::variant_for(user_id).to_string()
}

/// Ranking weights. `BALANCED` is the v1 formula; `ISSUE_FIRST` amplifies demand/pain.
#[derive(Debug, Clone, Copy)]
pub struct Weights {
    /// Stars term in audience.
    pub audience_stars: f64,
    /// Forks term.
    pub audience_forks: f64,
    /// Contributors term.
    pub audience_contributors: f64,
    /// Concord members term.
    pub audience_members: f64,
    /// Validated complaint demand term.
    pub demand: f64,
    /// Health openness floor (the rest is scaled by health).
    pub openness_floor: f64,
    /// Complaint pain term.
    pub issue_pain: f64,
    /// Complaint breadth term.
    pub issue_breadth: f64,
    /// Effort divisor for S.
    pub effort_s: f64,
    /// Effort divisor for L.
    pub effort_l: f64,
    /// Extra divisor for <= 15 minute work.
    pub quick15: f64,
    /// Extra divisor for <= 60 minute work.
    pub quick60: f64,
}

/// The v1 people-first weights.
pub const BALANCED: Weights = Weights {
    audience_stars: 0.8,
    audience_forks: 0.4,
    audience_contributors: 0.3,
    audience_members: 0.4,
    demand: 0.6,
    openness_floor: 0.5,
    issue_pain: 1.0,
    issue_breadth: 0.1,
    effort_s: 0.8,
    effort_l: 1.35,
    quick15: 0.9,
    quick60: 0.95,
};

/// Issue-first preset for the A/B split: demand and pain matter more, raw audience less.
pub const ISSUE_FIRST: Weights = Weights {
    audience_stars: 0.55,
    audience_forks: 0.25,
    audience_contributors: 0.2,
    audience_members: 0.3,
    demand: 0.9,
    openness_floor: 0.5,
    issue_pain: 1.2,
    issue_breadth: 0.14,
    effort_s: 0.85,
    effort_l: 1.3,
    quick15: 0.9,
    quick60: 0.95,
};

/// Which preset a variant name selects.
#[must_use]
pub fn weights_for(variant: &str) -> Weights {
    if variant == "issue_first" { ISSUE_FIRST } else { BALANCED }
}

/// A contributor's stated interests and language preferences.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Preferences {
    /// Project tag names the contributor wants to see.
    pub interests: Vec<String>,
    /// Language names (lowercase compared) the contributor prefers.
    pub languages: Vec<String>,
}

/// Read a contributor's preferences; missing row means empty.
///
/// # Errors
/// `sqlx::Error`.
pub async fn preferences(pool: &PgPool, user_id: i64) -> Result<Preferences, sqlx::Error> {
    let row = sqlx::query_as::<_, (Vec<String>, Vec<String>)>(
        "select interests, languages from contributor_preferences where user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row
        .map(|(interests, languages)| Preferences { interests, languages })
        .unwrap_or_default())
}

/// Store a contributor's preferences.
///
/// # Errors
/// `sqlx::Error`.
pub async fn set_preferences(
    pool: &PgPool,
    user_id: i64,
    interests: &[String],
    languages: &[String],
) -> Result<Preferences, sqlx::Error> {
    sqlx::query(
        "insert into contributor_preferences (user_id, interests, languages, updated_at)
         values ($1, $2, $3, now())
         on conflict (user_id) do update
           set interests = excluded.interests, languages = excluded.languages, updated_at = now()",
    )
    .bind(user_id)
    .bind(interests.to_vec())
    .bind(languages.to_vec())
    .execute(pool)
    .await?;
    Ok(Preferences {
        interests: interests.to_vec(),
        languages: languages.to_vec(),
    })
}

/// One claimable work item with the signals its score is made from.
#[derive(Debug, Clone)]
pub struct Candidate {
    /// Feature or complaint id.
    pub id: i64,
    /// `feature` or `complaint`.
    pub kind: String,
    /// Owning project id.
    pub project_id: i64,
    /// Project slug.
    pub project_slug: String,
    /// Project name.
    pub project_name: String,
    /// Feature/complaint title.
    pub title: String,
    /// Board/complaint status.
    pub status: String,
    /// `S`, `M`, `L`, or empty.
    pub difficulty: String,
    /// Time budget in minutes, if labelled.
    pub time_budget_minutes: Option<i64>,
    /// Whether a mentor is offered.
    pub needs_mentor: bool,
    /// Impact / effort ratio, when computed.
    pub impact_ratio: f64,
    /// GitHub-style stars from `project_metrics`.
    pub stars: i64,
    /// Forks from `project_metrics`.
    pub forks: i64,
    /// Contributors from `project_metrics`.
    pub contributors: i64,
    /// Members on Concord.
    pub members: i64,
    /// Validated non-synthetic complaints on the project.
    pub validated_complaints: i64,
    /// Stored health score, `None` when unmeasured.
    pub health: Option<f64>,
    /// Pain over linked validated non-synthetic complaints (or the complaint's own pain).
    pub issue_pain: f64,
    /// Count of linked validated non-synthetic complaints.
    pub linked_complaints: i64,
    /// Whether the viewer has claimed this item before and the lease ended.
    pub previously_claimed: bool,
    /// The project's lease length in days.
    pub lease_days: i64,
    /// Project tag names.
    pub tags: Vec<String>,
    /// Project languages.
    pub languages: Vec<String>,
    /// Viewer's stated interests.
    pub interests: Vec<String>,
    /// Viewer's preferred languages.
    pub preferred_languages: Vec<String>,
    /// Whether the viewer has no claim history on the instance.
    pub first_time: bool,
    /// Ranking preset (`balanced` or `issue_first`).
    pub variant: String,
}

/// A ranked queue row, serialisable as the API response item.
#[derive(Debug, Clone, serde::Serialize)]
pub struct QueueItem {
    /// `feature` or `complaint`.
    pub kind: String,
    /// Feature/complaint id.
    pub id: i64,
    /// Project id.
    pub project_id: i64,
    /// Project slug.
    pub project_slug: String,
    /// Project name.
    pub project_name: String,
    /// Title.
    pub title: String,
    /// Status.
    pub status: String,
    /// `S`, `M`, `L`, or empty.
    pub difficulty: String,
    /// Minutes, if labelled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time_budget_minutes: Option<i64>,
    /// Mentor offered.
    pub needs_mentor: bool,
    /// Impact ratio.
    pub impact_ratio: f64,
    /// Whether this is a returning item for the viewer.
    pub previously_claimed: bool,
    /// The project's lease length in days.
    pub lease_days: i64,
    /// Ranking preset used for this viewer.
    pub variant: String,
    /// Multiplier from preferences / first contribution (1.0 when neutral).
    pub personal_boost: f64,
    /// Project-level relevance factor.
    pub project_relevance: f64,
    /// Issue-level relevance factor.
    pub issue_relevance: f64,
    /// Effort divisor (lower is cheaper).
    pub effort_divisor: f64,
    /// Final score: project × issue / effort × personal_boost.
    pub score: f64,
    /// Plain-English account of the factors.
    pub why: String,
}

/// One candidate's score, before ordering.
#[derive(Debug, Clone)]
pub struct Scored {
    /// The candidate.
    pub candidate: Candidate,
    /// Project relevance.
    pub project_relevance: f64,
    /// Issue relevance.
    pub issue_relevance: f64,
    /// Effort divisor.
    pub effort_divisor: f64,
    /// Base score before the personal multiplier.
    pub base_score: f64,
    /// Personal multiplier.
    pub personal_boost: f64,
    /// Matched preference labels, for the explanation.
    pub matched: Vec<String>,
    /// Whether the first-contribution starter boost applied.
    pub starter_boost: bool,
    /// Final score used for ordering.
    pub score: f64,
}

fn ln1(x: f64) -> f64 {
    x.max(0.0).ln_1p()
}

fn project_relevance_with(c: &Candidate, w: &Weights) -> f64 {
    let audience = 1.0
        + w.audience_stars * ln1(c.stars as f64)
        + w.audience_forks * ln1(c.forks as f64)
        + w.audience_contributors * ln1(c.contributors as f64)
        + w.audience_members * ln1(c.members as f64);
    let demand = 1.0 + w.demand * ln1(c.validated_complaints as f64);
    let openness = w.openness_floor + (1.0 - w.openness_floor) * c.health.unwrap_or(0.6);
    audience * demand * openness
}

fn issue_relevance_with(c: &Candidate, w: &Weights) -> f64 {
    (1.0 + w.issue_pain * ln1(c.issue_pain))
        * (1.0 + w.issue_breadth * ln1(c.linked_complaints as f64))
}

fn effort_divisor_with(c: &Candidate, w: &Weights) -> f64 {
    let mut effort = match c.difficulty.trim().to_uppercase().as_str() {
        "S" => w.effort_s,
        "L" => w.effort_l,
        _ => 1.0,
    };
    if let Some(minutes) = c.time_budget_minutes {
        if minutes <= 15 {
            effort *= w.quick15;
        } else if minutes <= 60 {
            effort *= w.quick60;
        }
    }
    effort
}

/// Relevance of the project to more people, balanced preset.
#[must_use]
pub fn project_relevance(c: &Candidate) -> f64 {
    project_relevance_with(c, &BALANCED)
}

/// Relevance of the issue to more people, balanced preset.
#[must_use]
pub fn issue_relevance(c: &Candidate) -> f64 {
    issue_relevance_with(c, &BALANCED)
}

/// How much a first-time contribution on this item costs, balanced preset.
#[must_use]
pub fn effort_divisor(c: &Candidate) -> f64 {
    effort_divisor_with(c, &BALANCED)
}

fn personal_boost(c: &Candidate) -> (f64, Vec<String>, bool) {
    let interests: HashSet<String> = c
        .interests
        .iter()
        .map(|item| item.trim().to_lowercase())
        .filter(|item| !item.is_empty())
        .collect();
    let languages: HashSet<String> = c
        .preferred_languages
        .iter()
        .map(|item| item.trim().to_lowercase())
        .filter(|item| !item.is_empty())
        .collect();
    let mut matched: Vec<String> = Vec::new();
    for tag in &c.tags {
        if interests.contains(&tag.trim().to_lowercase()) {
            matched.push(format!("tag:{tag}"));
        }
    }
    for language in &c.languages {
        if languages.contains(&language.trim().to_lowercase()) {
            matched.push(format!("language:{language}"));
        }
    }
    let mut boost = 1.0 + 0.15 * matched.len().min(4) as f64;
    if boost > 1.6 {
        boost = 1.6;
    }
    let starter = c.first_time
        && (c.difficulty.eq_ignore_ascii_case("S")
            || c.time_budget_minutes.is_some_and(|minutes| minutes <= 60));
    if starter {
        boost *= 1.15;
    }
    (boost, matched, starter)
}

/// Score one candidate using its variant preset and viewer context.
#[must_use]
pub fn score(c: &Candidate) -> Scored {
    let weights = weights_for(&c.variant);
    let project_relevance = project_relevance_with(c, &weights);
    let issue_relevance = issue_relevance_with(c, &weights);
    let effort_divisor = effort_divisor_with(c, &weights);
    let base_score = project_relevance * issue_relevance / effort_divisor;
    let (personal_boost, matched, starter_boost) = personal_boost(c);
    Scored {
        candidate: c.clone(),
        project_relevance,
        issue_relevance,
        effort_divisor,
        base_score,
        personal_boost,
        matched,
        starter_boost,
        score: base_score * personal_boost,
    }
}

/// The explanation shown under an item, built only from the numbers that scored it.
#[must_use]
pub fn why(s: &Scored) -> String {
    let c = &s.candidate;
    let health = match c.health {
        Some(value) => format!("health {}%", (value * 100.0).round() as i64),
        None => "health unmeasured".to_string(),
    };
    let effort = match c.difficulty.trim() {
        "" => "unlabelled effort".to_string(),
        other => format!("effort {other}"),
    };
    let mut text = format!(
        "Useful to more people: project relevance {:.2} ({} members, {} validated complaints, {}); issue relevance {:.2} ({} linked complaints, pain {:.1}); {}.",
        s.project_relevance, c.members, c.validated_complaints, health,
        s.issue_relevance, c.linked_complaints, c.issue_pain, effort
    );
    if !s.matched.is_empty() {
        let pref_factor = if s.starter_boost {
            s.personal_boost / 1.15
        } else {
            s.personal_boost
        };
        text.push_str(&format!(
            " Matches your preferences ({}): +{:.0}%.",
            s.matched.join(", "),
            (pref_factor - 1.0) * 100.0
        ));
    }
    if s.starter_boost {
        text.push_str(" Starter-sized for a first contribution: +15%.");
    }
    if c.variant == "issue_first" {
        text.push_str(" Issue-first ranking variant.");
    }
    text
}

/// Order scored candidates by final score desc, project relevance desc, then id desc.
pub fn ordered(scored: &mut [Scored]) {
    scored.sort_by(|a, b| {
        b.score
            .partial_cmp(&a.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| {
                b.project_relevance
                    .partial_cmp(&a.project_relevance)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| b.candidate.id.cmp(&a.candidate.id))
    });
}

/// Rank candidates and cut the result to `limit`, with at most `max_per_project` per project.
#[must_use]
pub fn rank(candidates: Vec<Candidate>, limit: usize, max_per_project: usize) -> Vec<QueueItem> {
    let mut scored: Vec<Scored> = candidates.iter().map(score).collect();
    ordered(&mut scored);
    let mut counts = std::collections::HashMap::<i64, usize>::new();
    let mut items = Vec::with_capacity(limit.min(scored.len()));
    for s in scored {
        let count = counts.entry(s.candidate.project_id).or_insert(0);
        if *count >= max_per_project {
            continue;
        }
        *count += 1;
        items.push(QueueItem {
            kind: s.candidate.kind.clone(),
            id: s.candidate.id,
            project_id: s.candidate.project_id,
            project_slug: s.candidate.project_slug.clone(),
            project_name: s.candidate.project_name.clone(),
            title: s.candidate.title.clone(),
            status: s.candidate.status.clone(),
            difficulty: s.candidate.difficulty.clone(),
            time_budget_minutes: s.candidate.time_budget_minutes,
            needs_mentor: s.candidate.needs_mentor,
            impact_ratio: s.candidate.impact_ratio,
            previously_claimed: s.candidate.previously_claimed,
            lease_days: s.candidate.lease_days,
            variant: s.candidate.variant.clone(),
            personal_boost: s.personal_boost,
            project_relevance: s.project_relevance,
            issue_relevance: s.issue_relevance,
            effort_divisor: s.effort_divisor,
            score: s.score,
            why: why(&s),
        });
        if items.len() >= limit {
            break;
        }
    }
    items
}

struct ViewerContext {
    interests: Vec<String>,
    preferred_languages: Vec<String>,
    first_time: bool,
    variant: String,
}

fn split_list(raw: String) -> Vec<String> {
    raw.split('\u{1f}')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}

fn row_to_candidate(row: &PgRow, kind: &str, ctx: &ViewerContext) -> Candidate {
    Candidate {
        id: row.get("id"),
        kind: kind.to_string(),
        project_id: row.get("project_id"),
        project_slug: row.get("slug"),
        project_name: row.get("name"),
        title: row.get("title"),
        status: row.get("status"),
        difficulty: row.get("difficulty"),
        time_budget_minutes: row.get("time_budget_minutes"),
        needs_mentor: row.get("needs_mentor"),
        impact_ratio: row.get("impact_ratio"),
        stars: row.get("stars"),
        forks: row.get("forks"),
        contributors: row.get("contributors"),
        members: row.get("members"),
        validated_complaints: row.get("validated_complaints"),
        health: row.get("health"),
        issue_pain: row.get("issue_pain"),
        linked_complaints: row.get("linked_complaints"),
        previously_claimed: row.get("previously_claimed"),
        lease_days: row.get("lease_days"),
        tags: split_list(row.get("tags")),
        languages: split_list(row.get("languages")),
        interests: ctx.interests.clone(),
        preferred_languages: ctx.preferred_languages.clone(),
        first_time: ctx.first_time,
        variant: ctx.variant.clone(),
    }
}

const PROJECT_SIGNALS: &str = "\
    coalesce(m.stars, 0) as stars, coalesce(m.forks, 0) as forks,
    coalesce(m.contributors, 0) as contributors,
    (select count(*) from members mem where mem.project_id = p.id) as members,
    (select count(*) from complaints c
      where c.project_id = p.id and c.status = 'validated' and c.origin <> 'seed') as validated_complaints,
    m.health_score::double precision as health,
    p.claim_lease_days::bigint as lease_days,
    coalesce((select string_agg(t.name, chr(31)) from project_tags pt join tags t on t.id = pt.tag_id
               where pt.project_id = p.id), '') as tags,
    coalesce((select string_agg(pl.language, chr(31)) from project_languages pl
               where pl.project_id = p.id), '') as languages";

/// Fetch and rank the contributor queue.
///
/// `viewer` is `None` for an anonymous visitor (no previously-claimed flag, no personal
/// boost, `balanced`). Every live claim — the caller's included — removes the item from this
/// list; expired leases are released first.
///
/// # Errors
/// `sqlx::Error`.
pub async fn queue(
    pool: &PgPool,
    viewer: Option<i64>,
    limit: usize,
) -> Result<(Vec<QueueItem>, usize), sqlx::Error> {
    crate::feature_work::sweep_leases(pool).await?;
    let limit = limit.clamp(1, 200);
    let prefs = match viewer {
        Some(id) => preferences(pool, id).await?,
        None => Preferences::default(),
    };
    let first_time = match viewer {
        Some(id) => sqlx::query_scalar::<_, bool>(
            "select not exists(select 1 from work_item_claims where user_id = $1)
                and not exists(select 1 from complaint_claims where user_id = $1)",
        )
        .bind(id)
        .fetch_one(pool)
        .await?,
        None => false,
    };
    let ctx = ViewerContext {
        interests: prefs.interests,
        preferred_languages: prefs.languages,
        first_time,
        variant: variant_for(viewer),
    };
    let feature_sql = format!(
        "select f.id as id, f.project_id as project_id, p.slug as slug, p.name as name,
                f.title as title, f.status as status,
                coalesce(f.difficulty, '')::text as difficulty,
                f.time_budget_minutes as time_budget_minutes,
                coalesce(f.needs_mentor, false) as needs_mentor,
                coalesce(f.impact_ratio, 0)::double precision as impact_ratio,
                {PROJECT_SIGNALS},
                coalesce((select sum(c.severity * c.frequency * c.strategic_multiplier)
                            from feature_complaints fc
                            join complaints c on c.id = fc.complaint_id
                           where fc.feature_id = f.id and c.status = 'validated'
                             and c.origin <> 'seed'), 0)::double precision as issue_pain,
                (select count(*)
                   from feature_complaints fc
                   join complaints c on c.id = fc.complaint_id
                  where fc.feature_id = f.id and c.status = 'validated'
                    and c.origin <> 'seed') as linked_complaints,
                ($1::bigint is not null and exists(
                    select 1 from work_item_claims h
                     where h.feature_id = f.id and h.user_id = $1)) as previously_claimed
           from features f
           join projects p on p.id = f.project_id
           left join project_metrics m on m.project_id = p.id
          where f.status in ('ready', 'in_progress')
            and p.visibility = 'public' and p.archived_at is null
            and not exists (
                select 1 from work_item_claims wc
                 where wc.feature_id = f.id and wc.released_at is null and wc.expires_at > now())"
    );
    let complaint_sql = format!(
        "select c.id as id, c.project_id as project_id, p.slug as slug, p.name as name,
                c.title as title, c.status as status,
                ''::text as difficulty, null::bigint as time_budget_minutes,
                false as needs_mentor, 0::double precision as impact_ratio,
                {PROJECT_SIGNALS},
                (c.severity * c.frequency * c.strategic_multiplier)::double precision as issue_pain,
                0::bigint as linked_complaints,
                ($1::bigint is not null and exists(
                    select 1 from complaint_claims h
                     where h.complaint_id = c.id and h.user_id = $1)) as previously_claimed
           from complaints c
           join projects p on p.id = c.project_id
           left join project_metrics m on m.project_id = p.id
          where c.status = 'open'
            and p.visibility = 'public' and p.archived_at is null
            and not exists (
                select 1 from complaint_claims cc
                 where cc.complaint_id = c.id and cc.released_at is null and cc.expires_at > now())"
    );
    let mut candidates: Vec<Candidate> = Vec::new();
    for row in sqlx::query(&feature_sql).bind(viewer).fetch_all(pool).await? {
        candidates.push(row_to_candidate(&row, "feature", &ctx));
    }
    for row in sqlx::query(&complaint_sql).bind(viewer).fetch_all(pool).await? {
        candidates.push(row_to_candidate(&row, "complaint", &ctx));
    }
    let total = candidates.len();
    Ok((rank(candidates, limit, 3), total))
}

/// A live lease the viewer holds, for the "Your active leases" section.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ActiveLease {
    /// `feature` or `complaint`.
    pub kind: String,
    /// Feature/complaint id.
    pub id: i64,
    /// Project id.
    pub project_id: i64,
    /// Project slug.
    pub project_slug: String,
    /// Project name.
    pub project_name: String,
    /// Title.
    pub title: String,
    /// When the lease ends, Unix seconds.
    pub expires_at: f64,
}

/// Every live lease the viewer holds, soonest expiry first.
///
/// # Errors
/// `sqlx::Error`.
pub async fn active_leases(pool: &PgPool, viewer: i64) -> Result<Vec<ActiveLease>, sqlx::Error> {
    crate::feature_work::sweep_leases(pool).await?;
    let rows = sqlx::query_as::<_, (String, i64, i64, String, String, String, f64)>(
        "select kind, id, project_id, slug, name, title, expires_at from (
            select 'feature'::text as kind, f.id as id, f.project_id as project_id,
                   p.slug as slug, p.name as name, f.title as title,
                   extract(epoch from wc.expires_at)::double precision as expires_at
              from work_item_claims wc
              join features f on f.id = wc.feature_id
              join projects p on p.id = f.project_id
             where wc.user_id = $1 and wc.released_at is null and wc.expires_at > now()
            union all
            select 'complaint'::text, c.id, c.project_id, p.slug, p.name, c.title,
                   extract(epoch from cc.expires_at)::double precision
              from complaint_claims cc
              join complaints c on c.id = cc.complaint_id
              join projects p on p.id = c.project_id
             where cc.user_id = $1 and cc.released_at is null and cc.expires_at > now()
         ) live order by expires_at asc",
    )
    .bind(viewer)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(kind, id, project_id, project_slug, project_name, title, expires_at)| ActiveLease {
            kind,
            id,
            project_id,
            project_slug,
            project_name,
            title,
            expires_at,
        })
        .collect())
}

/// One project's claim outcomes.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ProjectRetention {
    /// Project id.
    pub project_id: i64,
    /// Project slug.
    pub project_slug: String,
    /// Project name.
    pub project_name: String,
    /// Claim episodes.
    pub claims: i64,
    /// Live leases.
    pub active: i64,
    /// Feature now shipped.
    pub converted: i64,
    /// Lease expired while the feature remained open.
    pub expired_unused: i64,
    /// Released by the holder before expiry.
    pub released: i64,
}

/// One ranking variant's outcomes.
#[derive(Debug, Clone, serde::Serialize)]
pub struct VariantRetention {
    /// `balanced` or `issue_first`.
    pub variant: String,
    /// Claim episodes.
    pub claims: i64,
    /// Live leases.
    pub active: i64,
    /// Feature now shipped.
    pub converted: i64,
    /// Expired unused.
    pub expired_unused: i64,
    /// Manually released.
    pub released: i64,
}

/// Aggregate claim outcomes for the queue.
#[derive(Debug, Clone, serde::Serialize)]
pub struct RetentionReport {
    /// Total feature claim episodes.
    pub claims_total: i64,
    /// Live leases.
    pub active: i64,
    /// Features now shipped.
    pub converted: i64,
    /// Expired while still open.
    pub expired_unused: i64,
    /// Released manually before expiry.
    pub released: i64,
    /// converted / claims_total.
    pub conversion_rate: f64,
    /// expired_unused / claims_total.
    pub expiry_rate: f64,
    /// Per-project rows.
    pub by_project: Vec<ProjectRetention>,
    /// Per-variant rows.
    pub by_variant: Vec<VariantRetention>,
    /// Total complaint claim episodes.
    pub complaint_claims_total: i64,
    /// Live complaint leases.
    pub complaint_claims_active: i64,
    /// Complaints that left `open` after being claimed.
    pub complaint_claims_resolved: i64,
}

/// Retention report over all feature claims and complaint claims.
///
/// # Errors
/// `sqlx::Error`.
pub async fn retention(pool: &PgPool) -> Result<RetentionReport, sqlx::Error> {
    crate::feature_work::sweep_leases(pool).await?;
    let rows = sqlx::query_as::<_, (i64, String, String, String, i64, i64, i64, i64, i64)>(
        "select p.id, p.slug, p.name, wc.variant,
                count(*)::bigint as claims,
                count(*) filter (where wc.released_at is null and wc.expires_at > now())::bigint as active,
                count(*) filter (where f.status = 'shipped')::bigint as converted,
                count(*) filter (where wc.released_at is not null and wc.released_at >= wc.expires_at
                                   and f.status in ('ready', 'in_progress'))::bigint as expired_unused,
                count(*) filter (where wc.released_at is not null and wc.released_at < wc.expires_at)::bigint as released
           from work_item_claims wc
           join features f on f.id = wc.feature_id
           join projects p on p.id = f.project_id
          group by p.id, p.slug, p.name, wc.variant
          order by p.slug, wc.variant",
    )
    .fetch_all(pool)
    .await?;

    let mut by_project: Vec<ProjectRetention> = Vec::new();
    let mut by_variant: Vec<VariantRetention> = Vec::new();
    let (mut claims_total, mut active, mut converted, mut expired_unused, mut released) = (0, 0, 0, 0, 0);
    for (project_id, project_slug, project_name, variant, claims, row_active, row_converted, row_expired, row_released) in rows {
        claims_total += claims;
        active += row_active;
        converted += row_converted;
        expired_unused += row_expired;
        released += row_released;
        if let Some(project) = by_project.iter_mut().find(|item| item.project_id == project_id) {
            project.claims += claims;
            project.active += row_active;
            project.converted += row_converted;
            project.expired_unused += row_expired;
            project.released += row_released;
        } else {
            by_project.push(ProjectRetention {
                project_id,
                project_slug,
                project_name,
                claims,
                active: row_active,
                converted: row_converted,
                expired_unused: row_expired,
                released: row_released,
            });
        }
        if let Some(item) = by_variant.iter_mut().find(|item| item.variant == variant) {
            item.claims += claims;
            item.active += row_active;
            item.converted += row_converted;
            item.expired_unused += row_expired;
            item.released += row_released;
        } else {
            by_variant.push(VariantRetention {
                variant,
                claims,
                active: row_active,
                converted: row_converted,
                expired_unused: row_expired,
                released: row_released,
            });
        }
    }
    by_project.sort_by(|a, b| b.claims.cmp(&a.claims).then_with(|| a.project_slug.cmp(&b.project_slug)));
    by_variant.sort_by(|a, b| a.variant.cmp(&b.variant));

    let (complaint_claims_total, complaint_claims_active, complaint_claims_resolved) =
        sqlx::query_as::<_, (i64, i64, i64)>(
            "select count(*)::bigint,
                    count(*) filter (where cc.released_at is null and cc.expires_at > now())::bigint,
                    count(*) filter (where c.status <> 'open')::bigint
               from complaint_claims cc
               join complaints c on c.id = cc.complaint_id",
        )
        .fetch_one(pool)
        .await?;

    let rate = |part: i64| if claims_total > 0 { part as f64 / claims_total as f64 } else { 0.0 };
    Ok(RetentionReport {
        claims_total,
        active,
        converted,
        expired_unused,
        released,
        conversion_rate: rate(converted),
        expiry_rate: rate(expired_unused),
        by_project,
        by_variant,
        complaint_claims_total,
        complaint_claims_active,
        complaint_claims_resolved,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(id: i64, project_id: i64) -> Candidate {
        Candidate {
            id,
            kind: "feature".to_string(),
            project_id,
            project_slug: format!("p{project_id}"),
            project_name: format!("Project {project_id}"),
            title: format!("Item {id}"),
            status: "ready".to_string(),
            difficulty: "M".to_string(),
            time_budget_minutes: None,
            needs_mentor: false,
            impact_ratio: 1.0,
            stars: 0,
            forks: 0,
            contributors: 0,
            members: 1,
            validated_complaints: 0,
            health: None,
            issue_pain: 0.0,
            linked_complaints: 0,
            previously_claimed: false,
            lease_days: 14,
            tags: Vec::new(),
            languages: Vec::new(),
            interests: Vec::new(),
            preferred_languages: Vec::new(),
            first_time: false,
            variant: "balanced".to_string(),
        }
    }

    #[test]
    fn validated_complaint_demand_lifts_an_issue() {
        let quiet = candidate(1, 1);
        let painful = Candidate {
            issue_pain: 90.0,
            linked_complaints: 6,
            ..candidate(2, 1)
        };
        assert!(score(&painful).issue_relevance > score(&quiet).issue_relevance);
    }

    #[test]
    fn more_audience_lifts_a_project() {
        let small = candidate(1, 1);
        let big = Candidate {
            stars: 500,
            forks: 80,
            contributors: 20,
            members: 12,
            validated_complaints: 10,
            ..candidate(2, 2)
        };
        assert!(project_relevance(&big) > project_relevance(&small));
    }

    #[test]
    fn unmeasured_health_is_neutral_not_dead() {
        let unmeasured = candidate(1, 1);
        let measured_zero = Candidate { health: Some(0.0), ..candidate(1, 1) };
        let measured_full = Candidate { health: Some(1.0), ..candidate(1, 1) };
        assert!(project_relevance(&unmeasured) > project_relevance(&measured_zero));
        assert!(project_relevance(&unmeasured) < project_relevance(&measured_full));
    }

    #[test]
    fn easy_work_is_mildly_preferred_to_hard_work() {
        let easy = Candidate { difficulty: "S".into(), time_budget_minutes: Some(15), ..candidate(1, 1) };
        let hard = Candidate { difficulty: "L".into(), ..candidate(1, 1) };
        assert!(effort_divisor(&easy) < effort_divisor(&hard));
    }

    #[test]
    fn at_most_three_items_per_project_in_the_queue() {
        let candidates: Vec<Candidate> = (1..=10).map(|id| candidate(id, 1)).collect();
        let items = rank(candidates, 50, 3);
        assert_eq!(items.len(), 3, "one project cannot fill the queue");
    }

    #[test]
    fn ordering_is_stable_and_higher_score_first() {
        let low = Candidate { issue_pain: 0.0, ..candidate(1, 1) };
        let high = Candidate { issue_pain: 50.0, linked_complaints: 4, ..candidate(2, 2) };
        let items = rank(vec![low, high], 10, 3);
        assert_eq!(items[0].id, 2);
        assert!(items[0].score >= items[1].score);
    }

    #[test]
    fn interests_boost_matching_projects_only() {
        let matched = Candidate {
            tags: vec!["rust".into()],
            interests: vec!["Rust".into()],
            ..candidate(1, 1)
        };
        let unmatched = Candidate {
            tags: vec!["python".into()],
            interests: vec!["rust".into()],
            ..candidate(2, 2)
        };
        assert!(score(&matched).personal_boost > score(&unmatched).personal_boost);
        assert!((score(&unmatched).personal_boost - 1.0).abs() < 1e-9);
    }

    #[test]
    fn first_time_boost_prefers_starter_sized_work() {
        let starter = Candidate { difficulty: "S".into(), first_time: true, ..candidate(1, 1) };
        let large = Candidate { difficulty: "L".into(), time_budget_minutes: Some(480), first_time: true, ..candidate(2, 2) };
        assert!(score(&starter).personal_boost > score(&large).personal_boost);
    }

    #[test]
    fn issue_first_preset_weights_pain_higher() {
        let c = Candidate { issue_pain: 100.0, linked_complaints: 5, variant: "issue_first".into(), ..candidate(1, 1) };
        let balanced = Candidate { variant: "balanced".into(), ..c.clone() };
        assert!(score(&c).issue_relevance > score(&balanced).issue_relevance);
    }
}
