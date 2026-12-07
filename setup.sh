#!/usr/bin/env bash

if [ $# -ne 2 ]; then
	echo "Pass day and part to fetch" >&2
	exit 1
fi

# Name
printf -v num '%02i' "$1"

# Fetch input
echo "Fetching input '${num}_input.txt'"
curl -s -o "${num}_input.txt" "https://adventofcode.com/2026/day/$1/input" --cookie cookies-adventofcode-com.txt 
# Fetch example
echo "Fetching example '${num}_example.txt'"
curl -s "https://adventofcode.com/2026/day/$1" | sed -z -e 's/.*<pre><code>//' -e 's/<\/code><\/pre>.*//' > "${num}_example.txt"
# Setup template
if [ ! -f "${num}_1.rs" ]; then
	echo "Creating solution from template '${num}_1.rs'"
	cp template.rs "${num}_1.rs"
fi
