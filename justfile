# Justfile for WRS project

# Run the project with a specific file argument
run-with-file file:
    cargo run -- -f {{ file }}

# Run the project with hello_world.wrs as input
hello:
    @just run-with-file scripts/hello_world.wrs

# Format the code using rustfmt
fmt:
    cargo fmt

# Build the project
build:
    cargo build

# Run tests
test:
    cargo test
