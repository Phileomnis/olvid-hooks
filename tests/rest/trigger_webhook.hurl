# Create webhook before trying to trigger it
POST http://localhost:{{ APPLICATION_PORT }}/hooks/v1
{
    "name": "Test Name",
    "olvid_discussion_id": {{ OLVID_DISCUSSION_ID }},
    "olvid_identity_key": "{{ OLVID_IDENTITY_KEY }}"
}
HTTP 201
[Captures]
webhook_endpoint: jsonpath "$.endpoint_path"

POST http://localhost:{{ APPLICATION_PORT }}{{webhook_endpoint}}
X-Grafana-Alerting-Signature: 3fbb06e841dfe045556edeac62845b1660b20cb03b8d67d5a00abacb0d221f04
[Options]
`"My message"`
HTTP 201