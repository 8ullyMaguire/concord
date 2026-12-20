# Contributor queue — leases and people-first ranking

**Status:** implemented 2026-12-20.
**Builds on:** `docs/specs/contribution-feed-spec.md` (CF-1…CF-3) and the existing
`work_item_claims` contract.

## 1. The problem

A first-time visitor to `/contribute` sees a server-rendered, unranked dump of work
items capped at 40 rows and grouped by project. Three things are missing:

1. **A pickable list.** The page is a catalogue, not a queue: a signed-in contributor
   cannot pick an item there, and the project page's claim button is the only action.
2. **Leases.** A claim is held forever. A contributor who forgets an item blocks it
   indefinitely for everybody else, with no way for the system to notice.
3. **People-first ranking.** Items are ordered by id/kind; there is no cross-project
   ordering by who the work helps, and no explanation of why an item appears first.

## 2. Rules

### 2.1 Claim = lease

- A claim is a lease of **14 days** (`work_item_claims.expires_at`).
- An expired live claim is released lazily by `expire_leases` (sets `released_at`) at
  the start of every claim / work-item / queue read. No background job is required.
- Claiming an item you already hold is a **renewal** (201, extends `expires_at`); it is
  not a 409. Claiming an item another live holder holds is still 409.
- `POST /api/v1/projects/{slug}/features/{feature}/claim/renew` explicitly renews;
  `DELETE .../claim` releases early.
- A released or expired claim stays as history. A queue row reports
  `previously_claimed: true` when the caller has history on that feature and the item
  is available again — the "reappears in case you forgot" case.
- A lease never changes the feature's status; the board still owns movement.

### 2.2 The queue

`GET /api/v1/contribute/queue?limit=50` (optional auth):

- only work items a person can claim: features in `ready` or `in_progress`, in
  public, non-archived projects;
- excludes items with a live claim by somebody else, and items with a live claim by
  the caller (the caller picked them; they are removed from the caller's list);
- after expiry they return automatically, marked `previously_claimed` when applicable;
- ordered by the people-first score below, with at most **3 items per project** in the
  returned list so one large project cannot occupy the whole queue;
- each row carries its factors (`project_relevance`, `issue_relevance`, `score`) and a
  plain-English `why` string.

The `/contribute` page renders this same queue on the server (using the `concord_nav`
session when present) and adds a Claim control wired to the existing claim route; a
successful claim removes the row until its lease expires.

### 2.3 Ranking — useful to more people first

Two factors, multiplied, then divided by effort.

**Project relevance** (`project_relevance`), from facts already stored:

```
audience = 1
  + 0.8 * ln(1 + stars)
  + 0.4 * ln(1 + forks)
  + 0.3 * ln(1 + contributors)
  + 0.4 * ln(1 + members)
demand   = 1 + 0.6 * ln(1 + validated_complaints)   -- all time, validated only
openness = 0.5 + 0.5 * coalesce(health_score, 0.6)  -- unmeasured is neutral, not dead
project_relevance = audience * demand * openness
```

Audience is reach (who is touched); demand is evidence that real people are hurting;
openness keeps a project nobody maintains from sitting at the top. Stars are one term
among four rather than the score, because stars measure attention, not users.

**Issue relevance** (`issue_relevance`):

```
pain   = coalesce(sum(severity * frequency * strategic_multiplier)
                  over linked validated complaints, 0)
linked = count of linked validated complaints
issue_relevance = (1 + ln(1 + pain)) * (1 + 0.1 * ln(1 + linked))
```

A systemic issue linked to many validated complaints outranks a one-off issue, even if
both are ready. An issue with no linked complaint still has a floor of 1.0 (unknown is
not zero).

**Effort divisor** (mild: it orders equal-impact work, it does not bury a critical bug):

```
difficulty: S -> 0.8, M/null -> 1.0, L -> 1.35
time budget: <= 15 min -> *0.9, <= 60 min -> *0.95
score = project_relevance * issue_relevance / effort
```

Order: `score` desc, then `project_relevance` desc, then feature id desc. Ties are
stable. Every factor comes from a stored column; no new telemetry and no per-user
tracking is introduced.

## 3. Data

Migration `0005_work_item_leases.sql`:

```sql
alter table work_item_claims add column if not exists expires_at timestamptz;
update work_item_claims set expires_at = claimed_at + interval '14 days'
 where expires_at is null;
alter table work_item_claims alter column expires_at set default now() + interval '14 days';
alter table work_item_claims alter column expires_at set not null;
create index if not exists work_item_claims_expiry
    on work_item_claims (expires_at) where released_at is null;
```

The existing partial unique index `work_item_claims_active` remains the rule for one
live claim per feature.

## 4. API surface

```
GET  /api/v1/contribute/queue?limit=50             optional auth, ranked & personalised
POST /api/v1/projects/{slug}/features/{feature}/claim        claim or renew own lease
POST /api/v1/projects/{slug}/features/{feature}/claim/renew  explicit renewal
DELETE /api/v1/projects/{slug}/features/{feature}/claim      release
GET  /api/v1/projects/{slug}/work-items                     now reports claimed_until
```

`POST .../claim` returns the work item now carrying `claimed_until`.

## 5. Non-goals

- Reminder notifications before expiry (the expiry + reappear flag is the first cut).
- Automatic renewal on commits/comments; renewal is an explicit action for now.
- Claiming complaints (the claims table is feature-scoped; complaint validation stays
  a separate act).
- Fixing the seeded `phase` issue import's draft status (separate task).
