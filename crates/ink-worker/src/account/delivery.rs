//! What the forms tell the visitor after one send (`mail-delivery`,
//! `DeliveryOutcome`). `Unknown` means that the provider maybe accepted
//! the message: the forms must not say that it failed, and never send it
//! again by themselves.

use mail_delivery::DeliveryOutcome;

/// Was the message sent?
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sent {
    /// The provider accepted it.
    Yes,
    /// The outcome is unknown: it may arrive.
    Maybe,
    /// The provider refused it, or it was never sent.
    No,
}

/// The answer of one send; `None` when nothing was sent (the kit refused
/// an input before the send).
pub fn sent(outcome: Option<&DeliveryOutcome>) -> Sent {
    match outcome {
        Some(DeliveryOutcome::Accepted { .. }) => Sent::Yes,
        Some(DeliveryOutcome::Unknown { .. }) => Sent::Maybe,
        Some(DeliveryOutcome::Rejected { .. }) | None => Sent::No,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mail_delivery::UnknownReason;

    #[test]
    fn an_unknown_outcome_is_maybe_sent() {
        for reason in [
            UnknownReason::Timeout,
            UnknownReason::Network,
            UnknownReason::ProviderUnavailable,
            UnknownReason::AmbiguousStatus,
        ] {
            assert_eq!(
                sent(Some(&DeliveryOutcome::Unknown { reason })),
                Sent::Maybe
            );
        }
        assert_eq!(
            sent(Some(&DeliveryOutcome::Rejected { status: 422 })),
            Sent::No
        );
        assert_eq!(sent(None), Sent::No);
        let accepted = mail_delivery::classify_mailpit_response(200, None, br#"{"ID":"a1"}"#);
        assert_eq!(sent(Some(&accepted)), Sent::Yes);
    }
}
