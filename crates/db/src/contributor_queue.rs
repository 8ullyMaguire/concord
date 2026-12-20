//! The contributor queue: claimable work ranked by usefulness to more people.
//!
//! Ranking is a pure function (`score` / `rank`) over facts the database already stores, so the
//! policy can be tested without a database and the explanation quotes the same numbers that
//! ordered the list. The SQL side only fetches candidates and excludes items somebody holds.

use sqlx::{PgPool, Row};

/// One claimable work item with the signals its score is made from.
#[derive(Debug, Clone)]
pub struct Candidate {
    /// The feature id.
    pub id: i64,
    /// Owning project id.
    pub project_id: i64,
    /// Project slug.
    pub project_slug: String,
    /// Project name.
    pub project_name: String,
    /// Feature title.
    pub title: String,
    /// Board status (`ready` or `in_progress`).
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
    /// Validated complaints on the project (all time).
    pub validated_complaints: i64,
    /// Stored health score, `None` when unmeasured.
    pub health: Option<f64>,
    /// Sum of pain (severity × frequency × strategic multiplier) over linked validated complaints.
    pub issue_pain: f64,
    /// Count of linked validated complaints.
    pub linked_complaints: i64,
    /// Whether the viewer has claimed this feature before and the lease ended.
    pub previously_claimed: bool,
}

/// A ranked queue row, serialisable as the API response item.
#[derive(Debug, Clone, serde::Serialize)]
pub struct QueueItem {
    /// Always `feature`.
    pub kind: String,
    /// Feature id.
    pub id: i64,
    /// Project id.
    pub project_id: i64,
    /// Project slug.
    pub project_slug: String,
    /// Project name.
    pub project_name: String,
    /// Feature title.
    pub title: String,
    /// Board status.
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
    /// Project-level relevance factor.
    pub project_relevance: f64,
    /// Issue-level relevance factor.
    pub issue_relevance: f64,
    /// Effort divisor (lower is cheaper).
    pub effort_divisor: f64,
    /// Final score: project × issue / effort.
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
    /// Combined score.
    pub score: f64,
}

fn ln1(x: f64) -> f64 {
    x.max(0.0).ln_1p()
}

/// Relevance of the project to more people: reach × evidence of demand × openness.
#[must_use]
pub fn project_relevance(c: &Candidate) -> f64 {
    let audience = 1.0
        + 0.8 * ln1(c.stars as f64)
        + 0.4 * ln1(c.forks as f64)
        + 0.3 * ln1(c.contributors as f64)
        + 0.4 * ln1(c.members as f64);
    let demand = 1.0 + 0.6 * ln1(c.validated_complaints as f64);
    let openness = 0.5 + 0.5 * c.health.unwrap_or(0.6);
    audience * demand * openness
}

/// Relevance of the issue to more people: linked validated pain, breadth of reports.
#[must_use]
pub fn issue_relevance(c: &Candidate) -> f64 {
    (1.0 + ln1(c.issue_pain)) * (1.0 + 0.1 * ln1(c.linked_complaints as f64))
}

/// How much a first-time contribution on this item costs. Mild by design: it orders
/// equal-impact work and does not bury a critical bug because it is hard.
#[must_use]
pub fn effort_divisor(c: &Candidate) -> f64 {
    let mut effort = match c.difficulty.trim().to_uppercase().as_str() {
        "S" => 0.8,
        "L" => 1.35,
        _ => 1.0,
    };
    if let Some(minutes) = c.time_budget_minutes {
        if minutes <= 15 {
            effort *= 0.9;
        } else if minutes <= 60 {
            effort *= 0.95;
        }
    }
    effort
}

/// Score one candidate.
#[must_use]
pub fn score(c: &Candidate) -> Scored {
    let project_relevance = project_relevance(c);
    let issue_relevance = issue_relevance(c);
    let effort_divisor = effort_divisor(c);
    Scored {
        candidate: c.clone(),
        project_relevance,
        issue_relevance,
        effort_divisor,
        score: project_relevance * issue_relevance / effort_divisor,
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
    format!(
        "Useful to more people: project relevance {:.2} ({} members, {} validated complaints, {}); issue relevance {:.2} ({} linked complaints, pain {:.1}); {}.",
        s.project_relevance, c.members, c.validated_complaints, health,
        s.issue_relevance, c.linked_complaints, c.issue_pain, effort
    )
}

/// Order scored candidates by score desc, project relevance desc, then id desc.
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
            kind: "feature".to_string(),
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

/// Fetch and rank the contributor queue.
///
/// `viewer` is `None` for an anonymous visitor (no previously-claimed flag). Every live claim —
/// the caller's included — removes the item from this list; expired leases are released first.
///
/// # Errors
/// `sqlx::Error`.
pub async fn queue(
    pool: &PgPool,
    viewer: Option<i64>,
    limit: usize,
) -> Result<(Vec<QueueItem>, usize), sqlx::Error> {
    crate::feature_work::expire_leases(pool).await?;
    let limit = limit.clamp(1, 200);
    let rows = sqlx::query(
        "select f.id as id, f.project_id as project_id, p.slug as slug, p.name as name,
                f.title as title, f.status as status,
                coalesce(f.difficulty, '')::text as difficulty,
                f.time_budget_minutes as time_budget_minutes,
                coalesce(f.needs_mentor, false) as needs_mentor,
                coalesce(f.impact_ratio, 0)::double precision as impact_ratio,
                coalesce(m.stars, 0) as stars, coalesce(m.forks, 0) as forks,
                coalesce(m.contributors, 0) as contributors,
                (select count(*) from members mem where mem.project_id = p.id) as members,
                (select count(*) from complaints c where c.project_id = p.id and c.status = 'validated') as validated_complaints,
                m.health_score::double precision as health,
                coalesce((select sum(c.severity * c.frequency * c.strategic_multiplier)
                            from feature_complaints fc
                            join complaints c on c.id = fc.complaint_id
                           where fc.feature_id = f.id and c.status = 'validated'), 0)::double precision as issue_pain,
                (select count(*)
                   from feature_complaints fc
                   join complaints c on c.id = fc.complaint_id
                  where fc.feature_id = f.id and c.status = 'validated') as linked_complaints,
                ($1::bigint is not null and exists(
                    select 1 from work_item_claims h
                     where h.feature_id = f.id and h.user_id = $1)) as previously_claimed
           from features f
           join projects p on p.id = f.project_id
           left join project_metrics m on m.project_id = p.id
          where f.status in ('ready', 'in_progress')
            and p.visibility = 'public'
            and p.archived_at is null
            and not exists (
                select 1 from work_item_claims wc
                 where wc.feature_id = f.id
                   and wc.released_at is null
                   and wc.expires_at > now())",
    )
    .bind(viewer)
    .fetch_all(pool)
    .await?;
    let total = rows.len();
    let candidates: Vec<Candidate> = rows
        .into_iter()
        .map(|row| Candidate {
            id: row.get("id"),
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
        })
        .collect();
    Ok((rank(candidates, limit, 3), total))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(id: i64, project_id: i64) -> Candidate {
        Candidate {
            id,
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
}
