use hfat_core::Outcome;

use super::Label;

#[test]
fn only_the_server_errors_the_timeout_the_duplicates_an_expiry_and_an_unnamed_label_may_have_taken_effect()
 {
    let may_have_taken_effect = [
        Label::Internal,
        Label::ServerError,
        Label::InternalServerError,
        Label::TooBusy,
        Label::ServerTimeout,
        Label::DuplicateRequest,
        Label::OrderExists,
        Label::ExpiredOrder,
        Label::Unknown("A_LABEL_OF_A_LATER_RELEASE".to_owned()),
    ];
    let refused = [
        Label::TooManyRequests,
        Label::RequestExpired,
        Label::ContractNotFound,
        Label::RpiTakerAccessNotSupported,
        Label::InvalidParam,
        Label::ConcurrencyLimitExceeded,
        Label::RequestCancelled,
        Label::RpiTakerAccessUnavailable,
    ];

    for label in &may_have_taken_effect {
        assert_eq!(label.outcome(), Outcome::Unknown, "{label}");
    }
    for label in &refused {
        assert_eq!(label.outcome(), Outcome::Rejected, "{label}");
    }
}
