//! Event Stream Type: AcknowledgementCleared
//!
//! [Official Documentation](https://icinga.com/docs/icinga-2/latest/doc/12-icinga2-api/#event-stream-type-acknowledgementcleared)
//!
//! [Definition in Icinga Source](https://github.com/Icinga/icinga2/blob/master/lib/icinga/apievents.cpp#L232=)

use serde::{Deserialize, Serialize};

use crate::serde::{deserialize_icinga_timestamp, serialize_icinga_timestamp};
use crate::types::enums::acknowledgement_type::IcingaAcknowledgementType;
use crate::types::enums::host_or_service_state::{
    IcingaHostOrServiceState, NumericToHostOrServiceStateError,
};
use crate::types::enums::state_type::IcingaStateType;
use crate::types::names::{IcingaHostName, IcingaServiceName};

/// the AcknowledgementCleared event type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(
    try_from = "IcingaEventAcknowledgementClearedNumericState",
    into = "IcingaEventAcknowledgementClearedNumericState"
)]
pub struct IcingaEventAcknowledgementCleared {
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
    /// the type of acknowledgement
    pub acknowledgement_type: IcingaAcknowledgementType,
}

/// helper type to deserialize [IcingaEventAcknowledgementCleared] with the
/// numeric state Icinga sends and then convert it to the correct enum
#[derive(Debug, Clone, Serialize, Deserialize)]
struct IcingaEventAcknowledgementClearedNumericState {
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
    /// the type of acknowledgement
    acknowledgement_type: IcingaAcknowledgementType,
}

impl TryFrom<IcingaEventAcknowledgementClearedNumericState> for IcingaEventAcknowledgementCleared {
    type Error = NumericToHostOrServiceStateError;

    fn try_from(value: IcingaEventAcknowledgementClearedNumericState) -> Result<Self, Self::Error> {
        let state = IcingaHostOrServiceState::from_numeric(value.state, value.service.is_some())?;
        Ok(Self {
            timestamp: value.timestamp,
            host: value.host,
            service: value.service,
            state,
            state_type: value.state_type,
            acknowledgement_type: value.acknowledgement_type,
        })
    }
}

impl From<IcingaEventAcknowledgementCleared> for IcingaEventAcknowledgementClearedNumericState {
    fn from(value: IcingaEventAcknowledgementCleared) -> Self {
        Self {
            timestamp: value.timestamp,
            host: value.host,
            service: value.service,
            state: value.state.to_numeric(),
            state_type: value.state_type,
            acknowledgement_type: value.acknowledgement_type,
        }
    }
}

#[cfg(test)]
mod test {
    use std::error::Error;

    use pretty_assertions::assert_eq;

    use crate::types::enums::host_or_service_state::IcingaHostOrServiceState;
    use crate::types::enums::service_state::IcingaServiceState;
    use crate::types::event_stream::IcingaEvent;

    /// An AcknowledgementCleared event as Icinga sends it, with the state as a number.
    const EVENT: &str = r#"{"type":"AcknowledgementCleared","timestamp":1793358819.43,"host":"host1","service":"service1","state":0,"state_type":1,"acknowledgement_type":0}"#;

    #[test]
    fn decodes_numeric_service_state() -> Result<(), Box<dyn Error>> {
        let jd = &mut serde_json::Deserializer::from_str(EVENT);
        let event: IcingaEvent = serde_path_to_error::deserialize(jd)?;
        let IcingaEvent::AcknowledgementCleared(event) = event else {
            return Err(format!("expected an AcknowledgementCleared event, got {event:?}").into());
        };
        assert_eq!(
            event.state,
            IcingaHostOrServiceState::Service(IcingaServiceState::Ok),
            "0 is OK for a service, not Up",
        );
        Ok(())
    }
}
