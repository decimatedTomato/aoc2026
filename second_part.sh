#!/usr/bin/env bash

if [ $# -ne 1 ]; then
	echo 'Pass day' >&2
	exit 1
fi

day=${1%.rs}
script="${day}_2.rs"
cp "$1" "$script"
ln -sf "../$script" src/main.rs

