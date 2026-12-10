//! Event Stream Type: AcknowledgementSet
//!
//! [Official Documentation](https://icinga.com/docs/icinga-2/latest/doc/12-icinga2-api/#event-stream-type-acknowledgementset)
//!
//! [Definition in Icinga Source](https://github.com/Icinga/icinga2/blob/master/lib/icinga/apievents.cpp#L191=)

use serde::{Deserialize, Serialize};

use crate::serde::{deserialize_icinga_timestamp, serialize_icinga_timestamp};
use crate::types::enums::acknowledgement_type::IcingaAcknowledgementType;
use crate::types::enums::host_or_service_state::{
    IcingaHostOrServiceState, NumericToHostOrServiceStateError,
};
use crate::types::enums::state_type::IcingaStateType;
use crate::types::names::{IcingaHostName, IcingaServiceName};

/// the AcknowledgementSet event type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    try_from = "IcingaEventAcknowledgementSetNumericState",
    into = "IcingaEventAcknowledgementSetNumericState"
)]
pub struct IcingaEventAcknowledgementSet {
    /// when the event happened
    pub timestamp: time::OffsetDateTime,
    /// host on which  the event happened
    pub host: IcingaHostName,
    /// service for which the event happened, if not specified this is a host event
    pub service: Option<IcingaServiceName>,
    /// the state of the host or service
    pub state: IcingaHostOrServiceState,
    /// the type of the state (soft/hard)
    pub state_type: IcingaStateType,
    /// the author of the acknowledgement
    pub author: String,
    /// the text of the acknowledgement comment
    pub comment: String,
    /// the type of acknowledgement
    pub acknowledgement_type: IcingaAcknowledgementType,
    /// Whether a notification of the Acknowledgement type will be sent.
    pub notify: bool,
    /// whether the comment persists after expiry of this acknowledgement
    pub persistent: bool,
    /// when the notification will expire
    pub expiry: time::OffsetDateTime,
}

/// helper type to deserialize [IcingaEventAcknowledgementSet] with the numeric
/// state Icinga sends and then convert it to the correct enum
#[derive(Debug, Clone, Serialize, Deserialize)]
struct IcingaEventAcknowledgementSetNumericState {
    /// when the event happened
    #[serde(
        serialize_with = "serialize_icinga_timestamp",
        deserialize_with = "deserialize_icinga_timestamp"
    )]
    timestamp: time::OffsetDateTime,
    /// host on which  the event happened
    host: IcingaHostName,
    /// service for which the event happened, if not specified this is a host event
    service: Option<IcingaServiceName>,
    /// the numeric state of the host or service
    state: u64,
    /// the type of the state (soft/hard)
    state_type: IcingaStateType,
    /// the author of the acknowledgement
    author: String,
    /// the text of the acknowledgement comment
    comment: String,
    /// the type of acknowledgement
    acknowledgement_type: IcingaAcknowledgementType,
    /// Whether a notification of the Acknowledgement type will be sent.
    notify: bool,
    /// whether the comment persists after expiry of this acknowledgement
    persistent: bool,
    /// when the notification will expire
    #[serde(
        serialize_with = "serialize_icinga_timestamp",
        deserialize_with = "deserialize_icinga_timestamp"
    )]
    expiry: time::OffsetDateTime,
}

impl TryFrom<IcingaEventAcknowledgementSetNumericState> for IcingaEventAcknowledgementSet {
    type Error = NumericToHostOrServiceStateError;

    fn try_from(value: IcingaEventAcknowledgementSetNumericState) -> Result<Self, Self::Error> {
        let state = IcingaHostOrServiceState::from_numeric(value.state, value.service.is_some())?;
        Ok(Self {
            timestamp: value.timestamp,
            host: value.host,
            service: value.service,
            state,
            state_type: value.state_type,
            author: value.author,
            comment: value.comment,
            acknowledgement_type: value.acknowledgement_type,
            notify: value.notify,
            persistent: value.persistent,
            expiry: value.expiry,
        })
    }
}

impl From<IcingaEventAcknowledgementSet> for IcingaEventAcknowledgementSetNumericState {
    fn from(value: IcingaEventAcknowledgementSet) -> Self {
        Self {
            timestamp: value.timestamp,
            host: value.host,
            service: value.service,
            state: value.state.to_numeric(),
            state_type: value.state_type,
            author: value.author,
            comment: value.comment,
            acknowledgement_type: value.acknowledgement_type,
            notify: value.notify,
            persistent: value.persistent,
            expiry: value.expiry,
        }
    }
}

#[cfg(test)]
mod test {
    use std::error::Error;

    use pretty_assertions::assert_eq;

    use crate::types::enums::acknowledgement_type::IcingaAcknowledgementType;
    use crate::types::enums::host_or_service_state::IcingaHostOrServiceState;
    use crate::types::enums::host_state::IcingaHostState;
    use crate::types::enums::service_state::IcingaServiceState;
    use crate::types::event_stream::IcingaEvent;
    use crate::types::names::IcingaServiceName;

    /// An AcknowledgementSet event as Icinga sends it, with the state as a number.
    const EVENT: &str = r#"{"type":"AcknowledgementSet","timestamp":1793358819.43,"host":"host1","service":"service1","state":2,"state_type":1,"author":"admin","comment":"looking into it","acknowledgement_type":1,"notify":true,"persistent":false,"expiry":0}"#;

    #[test]
    fn decodes_numeric_service_state() -> Result<(), Box<dyn Error>> {
        let jd = &mut serde_json::Deserializer::from_str(EVENT);
        let event: IcingaEvent = serde_path_to_error::deserialize(jd)?;
        let IcingaEvent::AcknowledgementSet(event) = event else {
            return Err(format!("expected an AcknowledgementSet event, got {event:?}").into());
        };
        assert_eq!(
            event.service,
            Some(IcingaServiceName("service1".to_owned()))
        );
        assert_eq!(
            event.state,
            IcingaHostOrServiceState::Service(IcingaServiceState::Critical)
        );
        assert_eq!(event.author, "admin");
        assert_eq!(event.comment, "looking into it");
        assert_eq!(
            event.acknowledgement_type,
            IcingaAcknowledgementType::Normal
        );
        Ok(())
    }

    #[test]
    fn decodes_numeric_host_state() -> Result<(), Box<dyn Error>> {
        let host_event = EVENT
            .replace(r#""service":"service1","#, "")
            .replace(r#""state":2"#, r#""state":1"#);
        let jd = &mut serde_json::Deserializer::from_str(&host_event);
        let event: IcingaEvent = serde_path_to_error::deserialize(jd)?;
        let IcingaEvent::AcknowledgementSet(event) = event else {
            return Err(format!("expected an AcknowledgementSet event, got {event:?}").into());
        };
        assert_eq!(event.service, None);
        assert_eq!(
            event.state,
            IcingaHostOrServiceState::Host(IcingaHostState::Down)
        );
        Ok(())
    }
}
