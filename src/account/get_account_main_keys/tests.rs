use super::{AccountKeyInfo, AccountKeyInfoAnswer, AccountKeyInfoKey, AccountKeyInfoKeyObject};
use crate::account::enums::{KeyMode, KeyPermissionName, KeyState};
use crate::test_support::signed::signing_client;
use crate::test_support::{Answer, MockTransport};

/// The answer is the example that Gate prints for this route, an array, so its values are Gate's
/// and not a recorded answer. The signed canary replaces it with a recorded answer. The request has
/// no parameter, so the specification check and the canary coverage check own its method, its path
/// and its authentication.
#[tokio::test]
async fn the_array_form_of_the_example_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/account/vendor_examples/get_account_main_keys.json"),
        &[],
    ));

    let answer = signing_client(transport)
        .account()
        .get_account_main_keys()
        .await
        .unwrap();

    let keys = match answer.data {
        AccountKeyInfoAnswer::Array(keys) => keys,
        other => panic!("an array should decode as its elements: {other:?}"),
    };
    assert_eq!(keys.len(), 2);
    let first = &keys[0];
    assert_eq!(first.state, Some(KeyState::Normal));
    assert_eq!(first.mode, Some(KeyMode::Classic));
    assert_eq!(first.name.as_deref(), Some("test1"));
    assert_eq!(first.user_id, Some(1));
    assert_eq!(
        first.key,
        Some(AccountKeyInfoKey::Masked("c5dcfbf1f3a7*****".to_owned()))
    );
    let permissions: Vec<_> = first
        .perms
        .as_ref()
        .unwrap()
        .iter()
        .map(|permission| (permission.name.clone(), permission.read_only))
        .collect();
    assert_eq!(
        permissions,
        [
            (Some(KeyPermissionName::Account), Some(false)),
            (Some(KeyPermissionName::Spot), Some(false)),
        ]
    );
    assert_eq!(first.created_at, Some(1_753_030_929));
    assert_eq!(first.update_at, Some(1_756_300_567));
    assert_eq!(first.updated_at, None);
    assert_eq!(keys[1].name.as_deref(), Some("test2"));
    assert_eq!(
        keys[1].key,
        Some(AccountKeyInfoKey::Masked("52fd0035f665*****".to_owned()))
    );
}

/// The object form of Gate's `OpenAPI` schema, with the key as an object, the schema's spelling
/// `updated_at` and the times as text. The answer is built from that schema, so its values are test
/// data. The three times differ, so a swap of two fields fails.
#[tokio::test]
async fn the_object_form_of_the_schema_decodes_as_one_key() {
    let transport = MockTransport::replying(Answer::json(
        include_str!(
            "../../../tests/fixtures/account/constructed/get_account_main_keys_object.json"
        ),
        &[],
    ));

    let answer = signing_client(transport)
        .account()
        .get_account_main_keys()
        .await
        .unwrap();

    assert!(
        matches!(answer.data, AccountKeyInfoAnswer::Object(_)),
        "an object should decode as one key: {:?}",
        answer.data
    );
    let [key] = answer.data.items() else {
        panic!("an object should give one item: {:?}", answer.data);
    };
    assert_eq!(key.state, Some(KeyState::Locked));
    assert_eq!(key.mode, Some(KeyMode::LegacyUnified));
    assert_eq!(
        key.key,
        Some(AccountKeyInfoKey::Object(AccountKeyInfoKeyObject {
            mode: Some(KeyMode::LegacyUnified)
        }))
    );
    assert_eq!(key.ip_whitelist, Some(vec!["203.0.113.7".to_owned()]));
    let groups: Vec<_> = key
        .perms
        .as_ref()
        .unwrap()
        .iter()
        .map(|permission| permission.name.clone())
        .collect();
    assert_eq!(
        groups,
        [
            Some(KeyPermissionName::Wallet),
            Some(KeyPermissionName::Futures),
            Some(KeyPermissionName::Rebate),
        ]
    );
    assert_eq!(key.created_at, Some(1_753_030_001));
    assert_eq!(key.updated_at, Some(1_753_030_002));
    assert_eq!(key.update_at, None);
    assert_eq!(key.last_access, Some(1_753_030_003));
}

#[test]
fn debug_prints_the_key_and_the_ip_whitelist_as_redacted() {
    let body = r#"{"key": "c5dcfbf1f3a7*****", "ip_whitelist": ["203.0.113.7"]}"#;
    let info: AccountKeyInfo = serde_json::from_str(body).unwrap();

    let printed = format!("{info:?}");
    let printed_key = format!("{:?}", info.key);

    assert!(!printed.contains("c5dcfbf1f3a7"), "{printed}");
    assert!(!printed.contains("203.0.113.7"), "{printed}");
    assert!(printed.contains("key: Some(<redacted>)"), "{printed}");
    assert!(
        printed.contains("ip_whitelist: Some(<redacted>)"),
        "{printed}"
    );
    assert_eq!(printed_key, "Some(Masked(<redacted>))");
}
