# Create webhook without description
POST http://localhost:{{ APPLICATION_PORT }}/hooks/v1
{
    "name": "Test Name",
    "olvid_discussion_id": {{ OLVID_DISCUSSION_ID }},
    "olvid_identity_key": "{{ OLVID_IDENTITY_KEY }}"
}
HTTP 201
[Asserts]
jsonpath "$.name" == "Test Name"
jsonpath "$.description" == null
jsonpath "$.discussion_id" == {{ OLVID_DISCUSSION_ID }}
jsonpath "$.endpoint_path" matches "/hooks/v1/*"

# Create webhook with description
POST http://localhost:{{ APPLICATION_PORT }}/hooks/v1
{
    "name": "Test Name",
    "description": "Simple description",
    "olvid_discussion_id": {{ OLVID_DISCUSSION_ID }},
    "olvid_identity_key": "{{ OLVID_IDENTITY_KEY }}"
}
HTTP 201
[Asserts]
jsonpath "$.name" == "Test Name"
jsonpath "$.description" == "Simple description"
jsonpath "$.discussion_id" == {{ OLVID_DISCUSSION_ID }}
jsonpath "$.endpoint_path" matches "/hooks/v1/*"

# Create webhook with a non existing identity
POST http://localhost:{{ APPLICATION_PORT }}/hooks/v1
{
    "name": "Test Name",
    "olvid_discussion_id": {{ OLVID_DISCUSSION_ID }},
    "olvid_identity_key": "abcd23d2-973b-4f57-9deb-f452378197b8"
}
HTTP 404
[Asserts]
jsonpath "$.error" == "Provided identity does not exist"

# Create webhook with a non existing discussion
POST http://localhost:{{ APPLICATION_PORT }}/hooks/v1
{
    "name": "Test Name",
    "olvid_discussion_id": 42,
    "olvid_identity_key": "{{ OLVID_IDENTITY_KEY }}"
}
HTTP 404
[Asserts]
jsonpath "$.error" == "Provided discussion does not exist"