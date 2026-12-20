use super::*;
use serde_json::json;

#[test]
fn requests_only_carry_account_actions_not_native_documents_or_provider_choices() {
    assert!(request_bytes(&json!({"step":"guest","allowStart":false})).is_ok());
    assert!(request_bytes(&json!({"step":"begin","mode":"register","email":"a@example.invalid","password":"a sufficiently long password"})).is_ok());
    for value in [json!([]), json!({"step":"upload"}), json!({"step":"guest","project":{"name":"private"}}), json!({"step":"guest","providerURL":"https://other.invalid"}), json!({"step":"verify","code":"x".repeat(LIMIT)})] {
        assert_eq!(request_bytes(&value).err(), Some(Error::InvalidRequest));
    }
}

#[test]
fn replies_keep_errors_distinct_and_never_adopt_provider_credentials() {
    let denied = reply(429, br#"{"error":"try-later"}"#).unwrap();
    assert_eq!(denied.status, 429);
    assert_eq!(denied.body["error"], "try-later");
    for bytes in [br#"{"access_token":"not-a-product-ticket"}"#.as_slice(), br#"{"refresh_token":"not-a-product-ticket"}"#.as_slice(), br#"[]"#.as_slice()] {
        assert_eq!(reply(200, bytes).err(), Some(Error::InvalidResponse));
    }
    assert_eq!(reply(302, br#"{}"#).err(), Some(Error::InvalidResponse));
    assert_eq!(reply(200, &vec![b' '; LIMIT + 1]).err(), Some(Error::InvalidResponse));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_account_agent_denies_redirects() {
    let config = ureq::Agent::config_builder().max_redirects(0).max_redirects_will_error(true).build();
    assert_eq!(config.max_redirects(), 0);
    assert!(config.max_redirects_will_error());
}
