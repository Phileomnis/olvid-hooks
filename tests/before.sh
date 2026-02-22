#!/bin/bash
identity_id=$(printf "y\nN\n" | docker compose run --rm cli identity new Test)

identity_key=$(docker compose run --rm cli key new test_key $identity_id)

group_created=$(docker compose run --rm cli -i $identity_id group new standard --name e2e-tests)
discussion_id=${group_created%%:*}

echo OLVID_DISCUSSION_ID=$discussion_id > ./tests/variables.hurl
echo OLVID_IDENTITY_KEY=$identity_key >> ./tests/variables.hurl
