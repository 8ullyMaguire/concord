-- Work-item claims are leases, not permanent reservations. An abandoned claim must
-- expire so the item can come back into the contributor queue.
alter table work_item_claims add column if not exists expires_at timestamptz;
update work_item_claims
   set expires_at = claimed_at + interval '14 days'
 where expires_at is null;
alter table work_item_claims alter column expires_at set default now() + interval '14 days';
alter table work_item_claims alter column expires_at set not null;
create index if not exists work_item_claims_expiry
    on work_item_claims (expires_at) where released_at is null;
