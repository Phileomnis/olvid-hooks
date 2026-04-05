#!/bin/bash
# Create Olvid identity called "Test"
identity_id=$(printf "y\nN\n" | docker compose --file docker-compose.test.yml run --rm cli identity new Test)
echo $identity_id

# Create identity key for created identity
identity_key=$(docker compose --file docker-compose.test.yml run --rm cli key new test_key $identity_id)

# Create discussion group ans retrieve related discussion id
group_created=$(docker compose --file docker-compose.test.yml run --rm cli -i $identity_id group new standard --name e2e-tests)
discussion_id=${group_created%%:*}

echo OLVID_DISCUSSION_ID=$discussion_id > ./tests/variables.hurl
echo OLVID_IDENTITY_KEY=$identity_key >> ./tests/variables.hurl
