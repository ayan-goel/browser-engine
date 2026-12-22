#!/bin/sh
set -eu
export LC_ALL=C
echo "# before=dc631483d6943b4c262bacc4a986a3b2a94b16a0 after=5783bc7a6fbcaae53db04d0246d3f394d0493b4d"
echo "# macOS=$(sw_vers -productVersion) build=$(sw_vers -buildVersion) cpu=$(sysctl -n machdep.cpu.brand_string) arch=$(uname -m) cpus=$(sysctl -n hw.ncpu) memory_bytes=$(sysctl -n hw.memsize)"
echo "# $(rustc -V) $(cargo -V) release CARGO_INCREMENTAL=$CARGO_INCREMENTAL locale=$LC_ALL nice=15"
echo "# fixture_manifest_sha256=$(shasum -a 256 dc63148/tests/fixtures/SHA256SUMS | cut -d ' ' -f 1)"
echo "# viewport=1024x480 scale=1 resize_width=320 cache=fresh_document requests=0"
echo "# start=$(date -u +%FT%TZ) $(pmset -g batt | head -1) $(pmset -g | grep lowpowermode | xargs) load=$(sysctl -n vm.loadavg)"
nice -n 15 python3 style-memory.py
echo "# end=$(date -u +%FT%TZ) $(pmset -g batt | head -1) $(pmset -g | grep lowpowermode | xargs) load=$(sysctl -n vm.loadavg)"
