# fractic-aws-secrets

Fetches a secret from AWS Secrets Manager and returns selected keys of the
JSON object it holds.

## Use

```rust,no_run
# async fn example() -> Result<(), fractic_server_error::ServerError> {
use fractic_aws_secrets::SecretsUtil;

let secrets = SecretsUtil::new("eu-west-1".to_string()).await;
let values = secrets
    .load_secrets("my-app/production", &["DB_URL"], &["SENTRY_DSN"])
    .await?;

let db_url = values["DB_URL"].as_str();
let sentry_dsn = values.get("SENTRY_DSN");
# Ok(())
# }
```

`SecretsUtil::new` takes the region of the secret, and the credentials come
from the default AWS credential chain. Every `load_secrets` call fetches the
secret again.

The secret must be a string that parses as a JSON object, or the call fails
with `SecretsParsingError`. The first list names the keys that must be
present, and a missing one fails with `SecretsKeyNotFound`. The second list
names optional keys, which are left out of the result when the secret does
not have them. Each value is returned as the `serde_json::Value` it is in the
secret, so a nested object stays an object and a `null` stays a `null`.

## Status

Beta. The interface is the crate root: every public name is imported as
`fractic_aws_secrets::<Name>`. It can still change between versions.
