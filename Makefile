all: build run

build: src/*.rs
	cargo build

run: build
	cargo run

clean:
	rm -rf dist/*
