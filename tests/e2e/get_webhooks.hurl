# Create webhooks before getting them
POST http://localhost:{{ APPLICATION_PORT }}/hooks/v1
{
    "name": "Test Name 1",
    "olvid_discussion_id": {{ OLVID_DISCUSSION_ID }},
    "olvid_identity_key": "{{ OLVID_IDENTITY_KEY }}"
}
HTTP 201

POST http://localhost:{{ APPLICATION_PORT }}/hooks/v1
{
    "name": "Test Name 2",
    "olvid_discussion_id": {{ OLVID_DISCUSSION_ID }},
    "olvid_identity_key": "{{ OLVID_IDENTITY_KEY }}"
}
HTTP 201

POST http://localhost:{{ APPLICATION_PORT }}/hooks/v1
{
    "name": "Test Name 3",
    "olvid_discussion_id": {{ OLVID_DISCUSSION_ID }},
    "olvid_identity_key": "{{ OLVID_IDENTITY_KEY }}"
}
HTTP 201

# Get all webhooks
GET http://localhost:{{ APPLICATION_PORT }}/hooks/v1
HTTP 200
[Asserts]
jsonpath "$" count >= 3