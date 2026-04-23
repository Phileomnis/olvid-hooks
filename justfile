export SQLX_OFFLINE := "true"

build:
    cargo build

# Start all infrastructure dependencies
infra-up:
    docker compose up -d

# Stop all infrastructure dependencies
infra-down:
    docker compose down

# Will run integration tests
test port="9999": build _infra-up-test && _infra-down-test
    ./tests/before.sh
    hurl --test tests/e2e/*.hurl --variables-file ./tests/variables.hurl --variable APPLICATION_PORT={{port}}

run port="8080":
	RUST_LOG=debug cargo run -p olvid-webhooks

build-docker-image:
    docker build -t phileomnis/olvid-webhooks .

_infra-up-test:
    docker compose --file docker-compose.test.yml up -d --force-recreate

_infra-down-test:
    docker compose --file docker-compose.test.yml down