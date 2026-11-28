# GitHub issue mirror — deployment sheet

NOT EXECUTED in the implementation session. These are exact commands for the owner to run after
approval. The weekly job is a read-only mirror; it never writes to GitHub.

## Prepare

```sh
ssh thinkcentre
cd /personal/documents/code/rust/concord
git pull --ff-only
git status -sb                         # expect: ## page-review, clean
```

Back up the database before the first write:

```sh
set -a; . /home/alvaro/.config/concord/.env; set +a
pg_dump -Fc -f /home/alvaro/concord-deploy/github-issues-before-$(date +%Y%m%d-%H%M%S).dump
```

## Build and stage

```sh
cd /personal/documents/code/rust/concord
SHA=$(git rev-parse --short HEAD)
CARGO_HOME=/home/alvaro/.cargo-concord CARGO_BUILD_JOBS=4 \
  CONCORD_VERSION="concord-rs 0.0.0+${SHA}+vendor" \
  cargo build --offline --release -p concord-cli --locked
BIN=$(cargo metadata --format-version 1 --no-deps | python3 -c 'import sys,json;print(json.load(sys.stdin)["target_directory"])')/release/concord-cli
stat -c '%n %s %y' "$BIN"
cp -p /home/alvaro/concord-deploy/concord-rs /home/alvaro/concord-deploy/concord-rs.bak.$(date +%Y%m%d-%H%M%S)
cp "$BIN" /home/alvaro/concord-deploy/concord-rs.new
chmod 755 /home/alvaro/concord-deploy/concord-rs.new
```

## Install allowlist and units

```sh
install -d -m 755 /home/alvaro/concord-deploy/seed
install -m 644 seed/github_repos.json /home/alvaro/concord-deploy/seed/github_repos.json
cmp seed/github_repos.json /home/alvaro/concord-deploy/seed/github_repos.json && echo allowlist-ok

install -m 644 deploy/concord-rs-github-issues.service /home/alvaro/.config/systemd/user/concord-rs-github-issues.service
install -m 644 deploy/concord-rs-github-issues.timer /home/alvaro/.config/systemd/user/concord-rs-github-issues.timer
systemctl --user daemon-reload
systemctl --user enable --now concord-rs-github-issues.timer
systemctl --user list-timers concord-rs-github-issues.timer --no-pager
```

## Swap the binary and rehearse

```sh
systemctl --user stop concord-rs.service
mv /home/alvaro/concord-deploy/concord-rs.new /home/alvaro/concord-deploy/concord-rs
systemctl --user start concord-rs.service
systemctl --user is-active concord-rs.service
curl -s http://127.0.0.1:8006/api/v1/version; echo

/home/alvaro/concord-deploy/concord-rs githubissues --sync --dry-run --file /home/alvaro/concord-deploy/seed/github_repos.json
```

Expected first rehearsal with the shipped empty allowlist:
`githubissues: new=0 updated=0 unchanged=0 deferred=0 failed=0 skipped=1 cap_reached=0`.

## First real run and verification

Only after the owner has added repositories to the allowlist and read the dry-run counters:

```sh
systemctl --user start concord-rs-github-issues.service
journalctl --user -u concord-rs-github-issues.service --no-pager -n 20
psql "$DATABASE_URL" -c "select origin, count(*) from features group by origin order by 2 desc"
```

The import must show `origin = import.github`, and no `create_feature` audit row for the machine author.

## Rollback

```sh
systemctl --user stop concord-rs.service
cp -p /home/alvaro/concord-deploy/concord-rs.bak.<stamp> /home/alvaro/concord-deploy/concord-rs
systemctl --user start concord-rs.service
systemctl --user disable --now concord-rs-github-issues.timer
rm -f /home/alvaro/.config/systemd/user/concord-rs-github-issues.{service,timer}
systemctl --user daemon-reload
```
