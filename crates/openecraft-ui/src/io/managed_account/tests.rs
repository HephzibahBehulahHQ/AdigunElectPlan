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
    let config = native_config();
    assert_eq!(config.max_redirects(), 0);
    assert!(config.max_redirects_will_error());
}

#[test]
fn explicit_workspace_requests_have_a_separate_pinned_destination_and_budget() {
    assert_eq!(Route::Workspace.endpoint(), format!("{ENDPOINT}/workspace"));
    let create = json!({"action":"create","name":"Panel","packed":"x".repeat(LIMIT)});
    assert!(workspace_bytes("opaque",&create).is_ok());
    assert!(request_bytes(&create).is_err());
    for operation in [json!({"action":"list","owner":"b"}),json!({"action":"delete","id":"p"}),
        json!({"action":"save","id":"p","revision":1,"packed":"x".repeat(Route::Workspace.limit())}),
        json!({"action":"open","id":"p","endpoint":"other"})] {
        assert_eq!(workspace_bytes("opaque",&operation),Err(Error::InvalidRequest));
    }
    assert!(parse_reply(Route::Workspace,404,br#"{"error":"not-found"}"#).is_ok());
    assert!(reply(404,br#"{"error":"not-found"}"#).is_err());
}
