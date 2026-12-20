-- Contributor queue v2: per-project lease length, reminders, complaint claims,
-- contributor preferences and the A/B variant recorded on each claim.
alter table projects add column if not exists claim_lease_days integer not null default 14;
alter table projects drop constraint if exists projects_claim_lease_days_check;
alter table projects add constraint projects_claim_lease_days_check
    check (claim_lease_days between 1 and 90);

alter table work_item_claims add column if not exists reminded_at timestamptz;
alter table work_item_claims add column if not exists variant text not null default 'balanced';

create table if not exists complaint_claims (
    complaint_id bigint not null,
    user_id bigint not null,
    claimed_at timestamptz not null default now(),
    released_at timestamptz,
    expires_at timestamptz not null default now() + interval '14 days',
    reminded_at timestamptz,
    variant text not null default 'balanced',
    primary key (complaint_id, user_id)
);
create unique index if not exists complaint_claims_active
    on complaint_claims (complaint_id) where released_at is null;
create index if not exists complaint_claims_expiry
    on complaint_claims (expires_at) where released_at is null;

create table if not exists contributor_preferences (
    user_id bigint primary key,
    interests text[] not null default '{}',
    languages text[] not null default '{}',
    updated_at timestamptz not null default now()
);

alter table complaint_claims
    add constraint fk_complaint_claims_complaint_id foreign key (complaint_id) references complaints(id);
alter table complaint_claims
    add constraint fk_complaint_claims_user_id foreign key (user_id) references users(id);
alter table contributor_preferences
    add constraint fk_contributor_preferences_user_id foreign key (user_id) references users(id);
