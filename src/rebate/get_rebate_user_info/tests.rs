use super::RebateUserInfoAnswer;
use crate::test_support::signed::signing_client;
use crate::test_support::{Answer, MockTransport};

/// The answer is the example that Gate prints for this route, a bare object, so its values are
/// Gate's and not a recorded answer. The signed canary replaces it with a recorded answer. The
/// request has no parameter, so the specification check and the canary coverage check own its
/// method, its path and its authentication.
#[tokio::test]
async fn the_object_form_of_the_example_decodes_into_exact_values() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/rebate/vendor_examples/get_rebate_user_info.json"),
        &[],
    ));

    let answer = signing_client(transport)
        .rebate()
        .get_rebate_user_info()
        .await
        .unwrap();

    let info = match answer.data {
        RebateUserInfoAnswer::Object(info) => info,
        other => panic!("an object should decode as one rebate information: {other:?}"),
    };
    assert_eq!(info.invite_uid, Some(987));
}

/// The array form of Gate's `OpenAPI` schema. The answer is built from that schema and Gate's
/// example, so its values are test data.
#[tokio::test]
async fn the_array_form_of_the_schema_decodes_as_its_elements() {
    let transport = MockTransport::replying(Answer::json(
        include_str!("../../../tests/fixtures/rebate/constructed/get_rebate_user_info_array.json"),
        &[],
    ));

    let answer = signing_client(transport)
        .rebate()
        .get_rebate_user_info()
        .await
        .unwrap();

    let infos = match answer.data {
        RebateUserInfoAnswer::Array(infos) => infos,
        other => panic!("an array should decode as its elements: {other:?}"),
    };
    assert_eq!(infos.len(), 1);
    assert_eq!(infos[0].invite_uid, Some(987));
}
