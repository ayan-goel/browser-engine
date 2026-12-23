#!/bin/sh
# Reuse the two release libraries from line-speed.sh, keeping the allocator
# hooks and their thread-local counters out of each timing process.
set -eu
scratch=$1
for side in base candidate; do
    dir=$scratch/$side
    for case in latin mixed marks limit index guide color 1000 10000 100000; do
        "$dir/alloc" "$case" allocations
    done > "$dir/alloc.txt"
done
cmp "$scratch/base/alloc.txt" "$scratch/candidate/alloc.txt"
cat "$scratch/candidate/alloc.txt"
