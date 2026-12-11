#!/usr/bin/env bash

if [ $# -ne 1 ]; then
	echo 'Pass day' >&2
	exit 1
fi

day=${1%.rs}

# Update script
script="${day}_2.rs"
if [ ! -f "$script" ]; then
	cp "$1" "$script"
fi
ln -sf "../$script" src/main.rs

