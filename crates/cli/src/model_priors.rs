//! Local pair-prior judge.
//!
//! The shipped judge is a deterministic heuristic. An optional OpenAI-compatible URL can be
//! supplied later, but no model is installed or selected here. Output is labelled and low-weight:
//! it changes which close pair is served first, never the vote outcome or an Elo rating.

const PROMPT_VERSION: &str = "pair-prior/v1";
const HEURISTIC_JUDGE: &str = "heuristic.v1";
const HTTP_JUDGE: &str = "http.v1";

#[derive(Debug, serde::Serialize)]
struct Prompt {
    a: String,
    b: String,
    prompt_version: &'static str,
}

#[derive(Debug, serde::Deserialize)]
struct Answer {
    winner: String,
    confidence: f64,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Report {
    written: usize,
    unchanged: usize,
    failed: usize,
    skipped: usize,
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "modelpriors: written={} unchanged={} failed={} skipped={}",
            self.written, self.unchanged, self.failed, self.skipped
        )
    }
}

/// Deterministic keyword score. Actionable titles win over vague ones; this is a seed, not truth.
fn title_score(title: &str) -> i32 {
    let lowered = title.to_lowercase();
    let signals = ["fix", "support", "add", "implement", "bug", "remove", "docs", "speed"];
    signals
        .iter()
        .filter(|signal| lowered.contains(**signal))
        .count() as i32
}

/// Return `true` when `a` is judged more worth comparing first.
fn heuristic_judge(a: &str, b: &str) -> (bool, f64) {
    let score_a = title_score(a);
    let score_b = title_score(b);
    let winner_is_a = score_a > score_b || (score_a == score_b && a <= b);
    let confidence = (0.5 + 0.1 * (score_a - score_b).abs() as f64).min(0.9);
    (winner_is_a, confidence)
}

/// Validate and decode a judge answer. An unknown winner or out-of-range confidence is a refusal.
fn parse_answer(text: &str) -> Result<(bool, f64), String> {
    let answer: Answer = serde_json::from_str(text).map_err(|error| format!("bad answer: {error}"))?;
    if !answer.confidence.is_finite() || !(0.0..=1.0).contains(&answer.confidence) {
        return Err("confidence outside 0..=1".to_string());
    }
    match answer.winner.as_str() {
        "a" => Ok((true, answer.confidence)),
        "b" => Ok((false, answer.confidence)),
        other => Err(format!("unknown winner {other}")),
    }
}

/// Run one bounded prior-seeding pass. Prints exactly one report line.
///
/// # Errors
/// Configuration or database failures that make the pass meaningless. A single bad judge answer
/// is counted as `failed` and the pass continues.
pub(crate) async fn run(pool: &sqlx::PgPool, args: &crate::Args) -> anyhow::Result<()> {
    let Some(project_slug) = args.value("project") else {
        anyhow::bail!("modelpriors needs --project <slug>");
    };
    let Some(project) = concord_db::projects::project_by_slug(pool, project_slug).await? else {
        anyhow::bail!("unknown project slug {project_slug}");
    };
    let limit = args
        .value("limit")
        .and_then(|text| text.parse::<i64>().ok())
        .unwrap_or(40)
        .clamp(2, 200);
    let dry_run = args.flag("dry-run");
    let judge_url = args.value("judge-url").map(str::to_string);
    let judge = judge_url.as_deref().map_or(HEURISTIC_JUDGE, |_| HTTP_JUDGE);
    let pairs = concord_db::model_priors::candidate_pairs(pool, project.id, limit).await?;
    let mut report = Report::default();
    let http = judge_url.as_ref().map(|_| {
        reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .build()
    });
    let http = match http {
        Some(Ok(client)) => Some(client),
        Some(Err(error)) => anyhow::bail!("cannot build judge client: {error}"),
        None => None,
    };

    for pair in pairs {
        let decided = if let (Some(client), Some(url)) = (http.as_ref(), judge_url.as_ref()) {
            let prompt = Prompt {
                a: pair.a_title.clone(),
                b: pair.b_title.clone(),
                prompt_version: PROMPT_VERSION,
            };
            match client.post(url).json(&prompt).send().await {
                Ok(response) => match response.text().await {
                    Ok(text) => parse_answer(&text),
                    Err(error) => Err(format!("judge response: {error}")),
                },
                Err(error) => Err(format!("judge request: {error}")),
            }
        } else {
            Ok(heuristic_judge(&pair.a_title, &pair.b_title))
        };
        let (winner_is_a, confidence) = match decided {
            Ok(value) => value,
            Err(error) => {
                report.failed += 1;
                eprintln!("modelpriors: {}: {error}", pair.a_id);
                continue;
            }
        };
        if dry_run {
            report.skipped += 1;
            continue;
        }
        if concord_db::model_priors::prior_confidence(pool, pair.a_id, pair.b_id)
            .await?
            .is_some()
        {
            report.unchanged += 1;
            continue;
        }
        let (winner, loser) = if winner_is_a {
            (pair.a_id, pair.b_id)
        } else {
            (pair.b_id, pair.a_id)
        };
        match concord_db::model_priors::write_prior(
            pool, winner, loser, judge, confidence, PROMPT_VERSION,
        )
        .await
        {
            Ok(()) => report.written += 1,
            Err(error) => {
                report.failed += 1;
                eprintln!("modelpriors: write {winner}/{loser}: {error}");
            }
        }
    }
    println!("{report}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heuristic_prefers_an_actionable_title() {
        let (a_wins, confidence) = heuristic_judge("Fix parser bug", "Reading list");
        assert!(a_wins);
        assert!((0.5..=0.9).contains(&confidence));
    }

    #[test]
    fn answer_parser_accepts_b_and_rejects_bad_values() {
        assert_eq!(parse_answer(r#"{"winner":"b","confidence":0.7}"#).unwrap(), (false, 0.7));
        assert!(parse_answer(r#"{"winner":"c","confidence":0.7}"#).is_err());
        assert!(parse_answer(r#"{"winner":"a","confidence":1.4}"#).is_err());
    }

    #[test]
    fn report_names_every_counter() {
        let text = Report::default().to_string();
        for key in ["written=", "unchanged=", "failed=", "skipped="] {
            assert!(text.contains(key), "missing {key} in {text}");
        }
    }
}
