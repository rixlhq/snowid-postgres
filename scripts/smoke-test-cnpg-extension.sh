#!/usr/bin/env bash
# Start a stock CloudNativePG PostgreSQL image with the pg_snowid extension
# image mounted the way CNPG mounts it, preload the library, and exercise it.
#
# Usage: scripts/smoke-test-cnpg-extension.sh <extension-image> <pg-major>
# Override the PostgreSQL image with POSTGRES_IMAGE.
set -euo pipefail

extension_image="${1:?usage: $0 <extension-image> <pg-major>}"
pg_major="${2:?usage: $0 <extension-image> <pg-major>}"
postgres_image="${POSTGRES_IMAGE:-ghcr.io/cloudnative-pg/postgresql:${pg_major}-standard-trixie}"

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
work_dir="$(mktemp -d "${TMPDIR:-/tmp}/pg-snowid-cnpg-smoke.XXXXXX")"
container="pg-snowid-cnpg-smoke-$$"
extract=""

cleanup() {
    if [ -n "$extract" ]; then docker rm -f "$extract" >/dev/null 2>&1 || true; fi
    docker rm -f "$container" >/dev/null 2>&1 || true
    rm -rf "$work_dir"
}
trap cleanup EXIT

# A FROM-scratch image has no command, so give docker create a dummy one.
extract="$(docker create "$extension_image" none)"
mkdir -p "$work_dir/extension"
docker cp "$extract:/lib" "$work_dir/extension/lib"
docker cp "$extract:/share" "$work_dir/extension/share"
chmod -R a+rX "$work_dir/extension"

docker run -d --name "$container" --user 26 \
    -v "$work_dir/extension:/extensions/pg_snowid:ro" \
    --entrypoint sleep "$postgres_image" infinity >/dev/null

bin_dir="/usr/lib/postgresql/${pg_major}/bin"

# The library must come from the mount, not from the base image.
if docker exec "$container" test -e "/usr/lib/postgresql/${pg_major}/lib/pg_snowid.so"; then
    echo "error: $postgres_image already contains pg_snowid.so" >&2
    exit 1
fi

docker exec "$container" "$bin_dir/initdb" -D /tmp/pgdata -U postgres --auth=trust >/dev/null
docker exec -i "$container" sh -c 'cat >> /tmp/pgdata/postgresql.conf' < "$script_dir/cnpg-extension-smoke.conf"

# PostgreSQL refuses to start if a shared_preload_libraries entry fails to load.
if ! docker exec "$container" "$bin_dir/pg_ctl" -D /tmp/pgdata -l /tmp/pgdata/server.log -w start >/dev/null; then
    docker exec "$container" cat /tmp/pgdata/server.log >&2 || true
    exit 1
fi

docker exec -i "$container" "$bin_dir/psql" -X -U postgres -d postgres < "$script_dir/cnpg-extension-smoke.sql"

if docker exec "$container" grep -E 'ERROR|FATAL|PANIC' /tmp/pgdata/server.log; then
    echo "error: server log contains errors" >&2
    exit 1
fi

echo "pg_snowid extension image works with $postgres_image"
