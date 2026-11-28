alter table feature_evidence add column if not exists detail jsonb;

comment on column feature_evidence.detail is
    'Optional provenance/payload; model priors store judge, confidence and prompt_version here.';
