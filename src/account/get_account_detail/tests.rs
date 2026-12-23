use super::AccountDetail;
use crate::account::enums::{CopyTradingRole, KeyMode};
use crate::test_support::signed::signing_client;
use crate::test_support::{Answer, MockTransport};

const VENDOR_EXAMPLE: &str =
    include_str!("../../../tests/fixtures/account/vendor_examples/get_account_detail.json");

/// The answer is the example that Gate prints for this route, so its values are Gate's and not a
/// recorded answer. The signed canary replaces it with a recorded answer. The request has no
/// parameter, so the specification check and the canary coverage check own its method, its path
/// and its authentication.
#[tokio::test]
async fn the_answer_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(VENDOR_EXAMPLE, &[]));

    let answer = signing_client(transport)
        .account()
        .get_account_detail()
        .await
        .unwrap();

    let detail = answer.data;
    assert_eq!(detail.user_id, Some(1_667_201_533));
    assert_eq!(detail.tier, Some(2));
    assert_eq!(detail.ip_whitelist, Some(vec!["127.0.0.1".to_owned()]));
    assert_eq!(detail.currency_pairs, Some(vec!["USDT_BTC".to_owned()]));
    assert_eq!(detail.key.unwrap().mode, Some(KeyMode::Classic));
    assert_eq!(detail.copy_trading_role, Some(CopyTradingRole::Leader));
}

#[test]
fn debug_prints_the_ip_whitelist_as_redacted() {
    let detail: AccountDetail = serde_json::from_str(VENDOR_EXAMPLE).unwrap();

    let printed = format!("{detail:?}");

    assert!(!printed.contains("127.0.0.1"), "{printed}");
    assert!(
        printed.contains("ip_whitelist: Some(<redacted>)"),
        "{printed}"
    );
}
