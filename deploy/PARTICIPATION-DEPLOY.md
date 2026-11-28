# Deploy preparation — configurable participation (NOT executed)

Everything here is prepared only. Do not run any command below until the owner explicitly
authorizes a deploy. The live service is still `concord-rs 0.0.0+3aabe34+vendor`.

## What will change

- New binary containing commits `17c492e` and `637d09e`.
- Installed config at `/home/alvaro/.config/concord/participation.toml`, copied from the tracked
  `deploy/participation.toml.example`.
- Installed unit gains `Environment=CONCORD_CONFIG=/home/alvaro/.config/concord/participation.toml`
  from the tracked `deploy/concord-rs.service`.

The example file carries the implemented defaults, so installing it should not change behaviour:
graduated mode, 25/100/500, 30-day `mau_window`, guest floors 1.0/0.5, overview card on.

## 0. Preconditions

- Explicit deploy authorization.
- Run ON thinkcentre, from the source checkout. Release linking has deadlocked in `futex_do_wait`
  on this host before; use the isolated CARGO_HOME and a quiet host window.
- No credential values are needed: the service's env file already carries secrets.

```bash
whoami                                  # alvaro
hostname                                # M720q or thinkcentre
cd /personal/documents/code/rust/concord
git log -1 --oneline                    # must name 637d09e or newer
```

## 1. Build the release binary

```bash
cd /personal/documents/code/rust/concord
CARGO_HOME=/home/alvaro/.cargo-concord CARGO_BUILD_JOBS=4 \
  CONCORD_VERSION="concord-rs 0.0.0+$(git rev-parse --short HEAD)+vendor" \
  cargo build --offline --release -p concord-cli --locked
```

Expected: `Finished release [optimized] target(s) in ...` and no `error:`. If cargo sits at 0% CPU
in `futex_do_wait`, stop it and retry on a quiet host. Do not substitute the stale Nov-21 binary.

Resolve the built path rather than guessing it:

```bash
BIN=$(cargo metadata --format-version 1 --no-deps | \
  python3 -c 'import sys,json;print(json.load(sys.stdin)["target_directory"])')/release/concord-cli
test -x "$BIN" && stat -c '%n %s %y' "$BIN"
```

## 2. Install the config file

```bash
cd /personal/documents/code/rust/concord
if [ -f /home/alvaro/.config/concord/participation.toml ]; then
  cp /home/alvaro/.config/concord/participation.toml \
     /home/alvaro/.config/concord/participation.toml.bak.$(date +%Y%m%d)
fi
install -m 600 deploy/participation.toml.example \
  /home/alvaro/.config/concord/participation.toml
```

## 3. Install the unit declaration

```bash
cd /personal/documents/code/rust/concord
cp /home/alvaro/.config/systemd/user/concord-rs.service \
   /home/alvaro/.config/systemd/user/concord-rs.service.bak.$(date +%Y%m%d)
cp deploy/concord-rs.service /home/alvaro/.config/systemd/user/concord-rs.service
systemctl --user daemon-reload
systemctl --user show concord-rs.service -p Environment --value | tr ' ' '\n' | grep CONCORD_CONFIG
```

Expected: `CONCORD_CONFIG=/home/alvaro/.config/concord/participation.toml`.

## 4. Install the binary and restart

```bash
cd /personal/documents/code/rust/concord
cp /home/alvaro/concord-deploy/concord-rs \
   /home/alvaro/concord-deploy/concord-rs.bak.$(date +%Y%m%d)
cp "$BIN" /home/alvaro/concord-deploy/concord-rs.new
chmod 755 /home/alvaro/concord-deploy/concord-rs.new
systemctl --user stop concord-rs.service
mv /home/alvaro/concord-deploy/concord-rs.new /home/alvaro/concord-deploy/concord-rs
systemctl --user start concord-rs.service
sleep 4
systemctl --user is-active concord-rs.service
```

Expected: `active`. If the service fails, use the rollback below before debugging.

## 5. Verify the served SHA and the new status fields

```bash
curl -s http://127.0.0.1:8006/api/v1/version; echo
curl -s http://127.0.0.1:8006/api/v1/guest | python3 -m json.tool
```

Expected `version`: `concord-rs 0.0.0+<the SHA built in step 1>+vendor`, not `3aabe34`.

Expected `/guest` additions:

- `participation_mode: "graduated"`
- `participation_tier: "open"` at the measured live MAU of about 12
- `guest_can_vote: true`
- `guest_floor: 1.0`
- `participation_input`: the 30-day count used for the decision
- `activity_metric: "mau_window"`
- `activity_window_days: 30`
- `config_source: "/home/alvaro/.config/concord/participation.toml"`

Also confirm the public hostname, not only loopback:

```bash
curl -s -m 8 https://concord.polarisocial.xyz/api/v1/version; echo
```

## Rollback

```bash
DATE=YYYYMMDD   # the stamp printed by the backup commands above
systemctl --user stop concord-rs.service
cp /home/alvaro/concord-deploy/concord-rs.bak.$DATE /home/alvaro/concord-deploy/concord-rs
cp /home/alvaro/.config/systemd/user/concord-rs.service.bak.$DATE \
   /home/alvaro/.config/systemd/user/concord-rs.service
systemctl --user daemon-reload
systemctl --user start concord-rs.service
sleep 4
curl -s http://127.0.0.1:8006/api/v1/version; echo
```

Expected after rollback: `concord-rs 0.0.0+3aabe34+vendor`. The old binary ignores the config file,
so leaving the installed TOML in place is harmless; restoring the unit removes the env declaration.
