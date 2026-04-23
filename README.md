# olvid hooks

Provides HTTP webhooks functionnality to Olvid messaging system to easily send Olvid messages from external applications with HTTP.

Was first built to be used as a **Grafana alerting contact point** to notify people through Olvid but I imagine it can be useful for any other system.

> [!IMPORTANT]
> This is not an official Olvid product.

## Grafana alert example
<img src="docs/assets/grafana_olvid_message.jpg" height="400">

# Usage
Prerequisites
- A discussion id of a an Olvid discussion to send messages to.
- A client identity key of an already configured Olvid bot (member of the discussion)

Please see [Olvid Bots Documentation](https://doc.bot.olvid.io/en/stable/) to know more about obtaining those.

> [!TIP]
> Swagger is available at *olvid-webhooks.yourserver.com/swagger-ui*

## Create a webhook

No UI is available (yet) in order to create webhook, but you can easily do so by making the following HTTP request:

```http
POST hooks/v1
Host: olvid-webhooks.yourserver.com
Content-Type: application/json
{
  "name": "My webhook name",
  "description": "An optional webhook description",
  "olvid_discussion_id": 1,
  "olvid_identity_key": "b9460b50-1c37-40f4-8b72-b64456c5953f"
}
```

- *olvid_discussion_id* is the id of the discussion you want the webhook to send messages to (can be a 1-1 discussion or a group).
- *olvid_identity_key* is the identity client key of the bot author of the messages.

The request will be successful if:
- all mandatory fields were provided (name, olvid_discussion_id and olvid_identity_key)
- provided olvid_discussion_id exists on the Olvid daemon (will return a 404 if that's the case)
- provided olvid_identity_key is a valid client key on the Olvid daemon (will return a 404 if that's the case)

If the request is successful, you will get the following HTTP response: 
```http
201 CREATED
Content-Type: application/json
{
  "name": "My webhook name",
  "description": "An optional webhook description",
  "discussion_id": 1,
  "endpoint_path": "/hooks/v1/82fe82a8-c5f5-4f47-8f5d-e33f8850a6de"
}
```

Save the returned *endpoint_path* (it won't be visible again) and treat it as a secret.

## Use a webhook
With the *endpoint_path* collected from the webhook creation, make the following HTTP request with a plain text body:

```http
POST hooks/v1/82fe82a8-c5f5-4f47-8f5d-e33f8850a6de
Host: olvid-webhooks.yourserver.com
My message to send
```

This should send "My message to send" to the configured discussion. 

# Deployment

## Minimal setup

**Prerequisites**
- Olvid daemon setup (documented [here](https://doc.bot.olvid.io/en/stable/index.html#installation))
- A PostgreSQL database

The app is provided as a [Docker image](https://hub.docker.com/r/phileomnis/olvid-hooks) with the web service inside listening on port 8080.

2 environment variables are required:
- DATABASE_URL => connection url to the PostgreSQL database (ex: postgres://user:pw@127.0.0.1:5432/olvid_hooks)
- OLVID_DAEMON_URL => url of the deployed Olvid daemon (ex: http://127.0.0.1:50051)

Please see [docker-compose.test.yml](docker-compose.test.yml) for a full working environment.

## Advanced configuration
### HMAC Signature
You can secure your webhooks using HMAC signature with these 2 optional environment variables:
- SIGNATURE_HTTP_HEADER => name of the http header which will contain the the signature (ex: X-Grafana-Alerting-Signature)
- HMAC_SECRET_KEY => shared secret key

Documented on [the Grafana website](https://grafana.com/docs/grafana/latest/alerting/configure-notifications/manage-contact-points/integrations/webhook-notifier/#hmac-signature)

# Security warnings
- This project is in its early stage of development and has not been roughly tested, use at your own risk

# Planned features
- UI
- Cancelling webhooks

> [!NOTE]
> No LLM was used in the development of this project. If the code is bad, it's only my fault!