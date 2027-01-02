#!/usr/bin/env bash
# T46–T48 on a Linux Docker host. No host service or installation data is changed.
set -euo pipefail
caddy= edge= network=
trap 'echo "Deployment test failed on line $LINENO" >&2' ERR
cd "$(dirname "$0")/../.."
work=$(mktemp -d)
project="mylink-ops-${work##*.}"
project=${project,,}
image="$project-mylink"
export MYLINK_TLS_DIR="$work/tls"
export MYLINK_HTTP_PORT=127.0.0.1: MYLINK_HTTPS_PORT=127.0.0.1:
export MYLINK_PROXY_NETWORK="$project-edge"
export MYLINK_ROOT_SECRET_PATH="$work/password" MYLINK_ROOT_USERNAME=operator
mkdir "$work/docker" "$work/tls"
# Isolate env_file and interpolation from any existing operator credentials.
cp deploy/docker/*.yaml deploy/docker/nginx.conf "$work/docker/"
base() { docker compose --env-file /dev/null -p "$project" -f "$work/docker/compose.yaml" "$@"; }
deployment() { base -f "$work/docker/$edge.yaml" "$@"; }
cleanup() {
    if [[ -n ${caddy:-} ]]; then docker rm -f "$caddy" >/dev/null; fi
    if [[ -n ${edge:-} ]]; then deployment down -v --timeout 1; fi
    if [[ -n ${network:-} ]]; then docker network rm "$network" >/dev/null; fi
    docker image rm "$image" >/dev/null 2>&1 || true
    rm -r -- "$work"
}
trap cleanup EXIT

test "$(base config --services)" = mylink
if [[ $# == 1 ]]; then
    docker image tag "$1" "$image"
else
    docker build -f deploy/docker/Dockerfile -t "$image" .
fi
umask 077
printf '  SyntheticPrivatePassword  \r\n' >"$MYLINK_ROOT_SECRET_PATH"
setfacl -m u:10001:r "$MYLINK_ROOT_SECRET_PATH"
openssl req -x509 -newkey rsa:2048 -nodes -keyout "$work/tls/privkey.pem" \
    -out "$work/tls/fullchain.pem" -days 1 -subj /CN=localhost -addext subjectAltName=DNS:localhost 2>/dev/null

https() { curl -4 -sS --max-time 8 --cacert "$work/tls/fullchain.pem" "$@"; }
post() { https -H 'X-MyLink: 1' -H 'Content-Type: application/json' "$@"; }
verify_login() {
    https --retry 15 --retry-delay 1 --retry-all-errors -f "$url/api/health" >/dev/null
    post -f -D "$work/headers" -c "$work/cookies" \
        -H 'X-Forwarded-Proto: http' -H 'X-Forwarded-For: 203.0.113.5,203.0.113.6' \
        -d '{"name":"operator","password":"  SyntheticPrivatePassword  "}' "$url/api/login" | grep -q '"role":"root"'
    grep -qi 'set-cookie: __Host-mylink=.*HttpOnly.*Secure' "$work/headers"
    https -f -b "$work/cookies" "$url/api/audit" >"$work/audit"
    python3 - "$work/audit" <<'PY'
import json,sys
events=json.load(open(sys.argv[1]))
assert [e["action"] for e in events].count("root.initialize")==1
PY
}
cat >"$work/tls/Caddyfile" <<'CADDY'
{
    log {
        output discard
    }
}
localhost {
    tls /test/fullchain.pem /test/privkey.pem
    reverse_proxy mylink:3000
}
CADDY

for edge in nginx external; do
    if [[ $edge == external ]]; then
        network=$(docker network create "$MYLINK_PROXY_NETWORK")
        caddy=$(docker run -d --network "$network" -p 127.0.0.1::443 -p 127.0.0.1::80 \
            -v "$work/tls:/test:ro" caddy:2-alpine caddy run --config /test/Caddyfile)
        MYLINK_TRUSTED_PROXY=$(docker inspect -f '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}' "$caddy")
        export MYLINK_TRUSTED_PROXY
    fi
    deployment -f "$work/docker/bootstrap.yaml" up -d --no-build
    app=$(deployment ps -q mylink)
    test -z "$(docker port "$app")"
    if [[ $edge == external ]]; then proxy=$caddy; else proxy=$(deployment ps -q proxy); fi
    url="https://localhost:$(docker port "$proxy" 443/tcp | cut -d: -f2)"
    verify_login
    http="http://localhost:$(docker port "$proxy" 80/tcp | cut -d: -f2)"
    test "$(curl -4 -sS -o /dev/null -w '%{http_code}' "$http/")" = 308
    test "$(https -o /dev/null -w '%{http_code}' -H 'Cookie: SyntheticPrivateCookie' \
        -H 'Referer: https://localhost/SyntheticPrivateLink' "$url/SyntheticPrivateRoute?SyntheticPrivateQuery")" = 404
    # The delay survives replacement. Keep it separate from the root login checked below.
    first=$(post -H 'X-Forwarded-For: 192.0.2.1' -d '{"name":"SyntheticPrivateProbe","password":"SyntheticPrivateBad"}' "$url/api/login")
    second=$(post -H 'X-Forwarded-For: 192.0.2.2' -d '{"name":"SyntheticPrivateProbe"}' "$url/api/delay")
    python3 - "$first" "$second" <<'PY'
import json,sys
a,b=map(json.loads,sys.argv[1:])
assert a['deadline']>a['now'] and a['deadline']==b['deadline']
PY
    # Another container on the network cannot impersonate the proxy with headers.
    net=$(docker inspect -f '{{range $name,$v := .NetworkSettings.Networks}}{{$name}}{{end}}' "$app")
    docker run --rm --network "$net" nginx:stable-alpine sh -c \
        'wget -S -O - --header="X-Forwarded-Proto: https" --header="X-Forwarded-For: 192.0.2.1" http://mylink:3000/api/health 2>&1 | grep -q "403"'

    # Cross both the stock Nginx body limit and the JSON extractor limit.
    post -f -b "$work/cookies" -d '{"file_name":"SyntheticPrivateFile","bytes":2097152,"reference":"SyntheticPrivateReference","password":"SyntheticPrivateSharePassword"}' \
        "$url/api/uploads" >"$work/reservation"
    upload=$(python3 -c 'import json,sys; print(json.load(sys.stdin)["upload_id"])' <"$work/reservation")
    head -c 2097152 /dev/zero | https -f -X PUT -H 'X-MyLink: 1' -b "$work/cookies" \
        --data-binary @- "$url/api/uploads/$upload" >"$work/published"
    share=$(python3 -c 'import json,sys; print(json.load(sys.stdin)["share_id"])' <"$work/published")

    route=$(python3 -c 'import json,sys; print(json.load(sys.stdin)["route"])' <"$work/published")
    https -f -D "$work/preview-headers" "$url$route" >"$work/preview"
    grep -q '<title>MyLink</title>' "$work/preview"
    grep -qi 'referrer-policy: no-referrer' "$work/preview-headers"
    https -f "$url/api/receive$route" >"$work/locked"
    grep -q '"state":"protected"' "$work/locked"
    if grep -qE "SyntheticPrivate|$share" "$work"/{preview,preview-headers,locked}; then exit 1; fi
    post -f -c "$work/recipient" -D "$work/unlock-headers" -d '{"password":"SyntheticPrivateSharePassword"}' \
        "$url/api/receive$route" >"$work/unlocked"
    grep -qi 'set-cookie: __Host-mylink-unlock=.*HttpOnly.*Secure' "$work/unlock-headers"
    grep -q 'SyntheticPrivateFile' "$work/unlocked"
    if grep -qE "SyntheticPrivateReference|$share" "$work"/{unlock-headers,unlocked}; then exit 1; fi

    # Stop the service to drain its queue, then pad the log with one JSON record
    # to the 10 MB boundary. The next startup must rotate before writing.
    deployment stop --timeout 5 mylink
    docker logs "$app" >"$work/before" 2>&1
    python3 - "$work/before" >"$work/padding" <<'PY'
import os, sys
print('{}' + ' ' * (10_000_000 - os.path.getsize(sys.argv[1]) - 3))
PY
    deployment run -T --rm --no-deps --entrypoint sh mylink -ec '
        cd /app/data/logs
        cat >> mylink.jsonl
        for n in 1 2 3 4 5; do echo "$n" > "mylink.jsonl.$n"; done
    ' <"$work/padding"
    deployment up -d --no-build --force-recreate --timeout 5 mylink
    app=$(deployment ps -q mylink)
    verify_login
    https -f "$url$route" | grep -q '<title>MyLink</title>'
    https -f -b "$work/recipient" "$url/api/receive$route" | grep -q 'SyntheticPrivateFile'
    https -f "$url/api/receive$route" | grep -q '"state":"protected"'
    test "$(post -o "$work/rejected" -w '%{http_code}' -d '{"password":"SyntheticPrivateWrong"}' \
        "$url/api/receive$route")" = 429
    if grep -qE "SyntheticPrivate|$share" "$work/rejected"; then exit 1; fi
    https -f -b "$work/cookies" "$url/api/shares/$share" >"$work/restored"
    python3 - "$work/published" "$work/restored" <<'PY'
import json,sys
published, restored = (json.load(open(p)) for p in sys.argv[1:])
assert all(restored[k] == v for k, v in published.items())
assert restored['bytes'] == 2097152
PY
    https -f -b "$work/cookies" -X DELETE -H 'X-MyLink: 1' "$url/api/admin/shares/$share"
    https -f -b "$work/cookies" "$url/api/audit" >"$work/audit"
    deployment stop --timeout 5 mylink
    docker logs "$app" >"$work/after" 2>&1
    docker cp "$app:/app/data/logs" "$work/$edge"
    https --max-time 15 -o /dev/null -w '%{http_code}' "$url/SyntheticPrivateUpstream" | grep -q '^5'
    docker logs "$proxy" >"$work/proxy" 2>&1
    if grep -q SyntheticPrivate "$work"/{proxy,audit,before,after} "$work/$edge"/*; then exit 1; fi
    python3 - "$work" "$edge" <<'PY'
import json, pathlib, sys
root = pathlib.Path(sys.argv[1])
logs = root / sys.argv[2]
assert len(list(logs.iterdir())) == 6
for n in range(2, 6):
    assert (logs / f'mylink.jsonl.{n}').read_text().strip() == str(n - 1)
archive = (logs / 'mylink.jsonl.1').read_bytes()
assert len(archive) == 10_000_000
before = (root / 'before').read_bytes()
assert archive.startswith(before)
assert json.loads(archive[len(before):]) == {}
assert (logs / 'mylink.jsonl').read_bytes() == (root / 'after').read_bytes()
publication = json.loads((root / 'published').read_bytes())
upload = json.loads((root / 'reservation').read_bytes())['upload_id']
share = publication['share_id']
assert any(e['target'] == share and e['action'] == 'share.cancel'
           for e in json.loads((root / 'audit').read_bytes()))
secret = next(line.split('\t')[-1] for line in (root / 'recipient').read_text().splitlines() if '__Host-mylink-unlock' in line)
for file in [root / f for f in ('proxy','before','after','audit')]:
    text = file.read_text()
    assert secret and secret not in text and upload not in text and publication['route'] not in text
ids = set()
for name in ('before', 'after'):
    events = [json.loads(line) for line in (root / name).read_bytes().splitlines()]
    assert any(e['operation'] == 'session.login' and e['status'] == 200 for e in events)
    operation = 'share.publish' if name == 'before' else 'share.cancel'
    assert any(e.get('share_id') == share and e['operation'] == operation for e in events)
    if name == 'before':
        assert any(e.get('status') == 403 for e in events)
    for event in events:
        if 'request_id' in event:
            assert event['request_id'] not in ids
            ids.add(event['request_id'])
PY
    deployment down -v --timeout 1
    echo "$edge passed HTTPS, forwarding, rotation, replacement, redaction and audit checks"
done
