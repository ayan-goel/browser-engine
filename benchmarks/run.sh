#!/bin/sh
set -eu
export LC_ALL=C
cd "$(dirname "$0")/.."
. tests/rust/env.sh

if [ "$(uname -s)" != Linux ] || [ ! -x /usr/bin/time ]; then
    echo 'This baseline needs Linux and GNU /usr/bin/time.' >&2
    exit 1
fi
sha256sum --quiet --check tests/fixtures/SHA256SUMS
cargo build --locked --offline --release --target-dir target -p engine --example offline -j 1
binary=target/release/examples/offline

# Keep hostnames, user paths, command lines and environment variables out
# of the report. A dirty run is useful for development only.
revision=$(git rev-parse HEAD)
state=clean
if [ -n "$(git status --porcelain)" ]; then state=dirty; fi
echo "# revision=$revision tree=$state utc=$(date -u +%FT%TZ)"
echo "# os=$(uname -srm) cpu_count=$(nproc) locale=$LC_ALL"
awk -F ': ' '/^model name/ {print "# cpu=" $2; exit}' /proc/cpuinfo
awk '/^MemTotal:/ {print "# memory_kib=" $2}' /proc/meminfo
awk '/^Cpus_allowed_list:/ {print "# affinity=" $2}' /proc/self/status
governor=/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor
power=unavailable
if [ -r "$governor" ]; then power=$(cat "$governor"); fi
echo "# cpu0_governor=$power profile=release toolchain=$(rustc -V) $(cargo -V)"
echo "# manifest_sha256=$(sha256sum tests/fixtures/SHA256SUMS | cut -d ' ' -f 1)"
echo "# viewport=1024x480 scale=1 resize_width=320 cache=fresh_document network_requests=0"

# Separate serial processes avoid inheriting a larger case's RSS high-water
# mark. GNU time covers warm-ups, validation and teardown, unlike frame_ns.
awk '{print "# start_load_1m=" $1}' /proc/loadavg
for name in index guide color 1000 10000 100000; do
    /usr/bin/time -f "# case=$name peak_rss_kib=%M user_s=%U system_s=%S" \
        "$binary" "$name" "$@" 2>&1
done
awk '{print "# end_load_1m=" $1}' /proc/loadavg
echo '# complete'
