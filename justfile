export SQLX_OFFLINE := "true"

build:
    cargo build

# Start all infrastructure dependencies
infra-up:
    docker compose up -d

# Stop all infrastructure dependencies
infra-down:
    docker compose down

test port="3000": infra-up
    ./tests/before.sh
    hurl --test tests/rest/*.hurl --variables-file ./tests/variables.hurl --variable APPLICATION_PORT={{port}}

run port="8080":
	RUST_LOG=debug cargo run -p olvid-webhooks

build-docker-image:
    docker build -t phileomnis/olvid-webhooks .