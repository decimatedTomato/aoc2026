#!/usr/bin/env bash

if [ $# -ne 1 ]; then
	echo "Pass day" >&2
	exit 1
fi

# Name
printf -v num '%02i' "$1"

# Fetch input
if [ ! -f cookies-adventofcode-com.txt ]; then
	echo 'Need a cookie' >&2
	exit 1
fi
echo "Fetching input '${num}_input.txt'"
curl -s -o "${num}_input.txt" "https://adventofcode.com/2026/day/$1/input" --cookie cookies-adventofcode-com.txt 
# Fetch example
echo "Fetching example '${num}_example.txt'"
curl -s "https://adventofcode.com/2026/day/$1" | sed -z -e 's/.*<pre><code>//' -e 's/<\/code><\/pre>.*//' > "${num}_example.txt"
# Setup template
script="$num.rs"
if [ ! -f "$script" ]; then
	echo "Creating solution from template '$script'"
	cp template.rs "$script"
fi
# Link current day to main.rs
echo "Creating symlink"
mkdir -p src
ln -sf "../$script" src/main.rs

