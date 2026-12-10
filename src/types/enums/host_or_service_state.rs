//! HostState or ServiceState by name

use serde::{Deserialize, Serialize};

use thiserror::Error;

use super::host_state::IcingaHostState;
use super::host_state::IcingaHostStateByName;
use super::service_state::IcingaServiceState;
use super::service_state::IcingaServiceStateByName;

/// HostState and ServiceState, serialized/deserialized by name
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Hash, PartialEq, Eq, PartialOrd, Ord)]
#[serde(untagged)]
pub enum IcingaHostOrServiceState {
    /// a host state
    Host(#[serde(with = "IcingaHostStateByName")] IcingaHostState),
    /// a service state
    Service(#[serde(with = "IcingaServiceStateByName")] IcingaServiceState),
}

/// error for the conversion from a numeric value to a host or service state
#[derive(Debug, Clone, Error)]
pub enum NumericToHostOrServiceStateError {
    /// the numeric value has no known meaning as a host state
    #[error("unknown numeric value to interpret as host state: {0}")]
    UnknownNumericHostState(u64),
    /// the numeric value has no known meaning as a service state
    #[error("unknown numeric value to interpret as service state: {0}")]
    UnknownNumericServiceState(u64),
}

impl IcingaHostOrServiceState {
    /// interpret a numeric state as the event stream sends it, as a service
    /// state if the event is about a service and as a host state otherwise
    ///
    /// # Errors
    ///
    /// fails if the number has no meaning as a host or service state respectively
    pub const fn from_numeric(
        state: u64,
        is_service: bool,
    ) -> Result<Self, NumericToHostOrServiceStateError> {
        Ok(match (state, is_service) {
            (0, false) => Self::Host(IcingaHostState::Up),
            (1, false) => Self::Host(IcingaHostState::Down),
            (2, false) => Self::Host(IcingaHostState::Unreachable),
            (n, false) => {
                return Err(NumericToHostOrServiceStateError::UnknownNumericHostState(n));
            }
            (0, true) => Self::Service(IcingaServiceState::Ok),
            (1, true) => Self::Service(IcingaServiceState::Warning),
            (2, true) => Self::Service(IcingaServiceState::Critical),
            (3, true) => Self::Service(IcingaServiceState::Unknown),
            (4, true) => Self::Service(IcingaServiceState::Unreachable),
            (99, true) => Self::Service(IcingaServiceState::Pending),
            (n, true) => {
                return Err(NumericToHostOrServiceStateError::UnknownNumericServiceState(n));
            }
        })
    }

    /// the numeric state as the event stream sends it
    #[must_use]
    pub const fn to_numeric(self) -> u64 {
        #[expect(
            clippy::match_same_arms,
            reason = "host and service states with the same numeric value are kept as separate arms because they represent semantically different states in Icinga"
        )]
        match self {
            Self::Host(IcingaHostState::Up) => 0,
            Self::Host(IcingaHostState::Down) => 1,
            Self::Host(IcingaHostState::Unreachable) => 2,
            Self::Service(IcingaServiceState::Ok) => 0,
            Self::Service(IcingaServiceState::Warning) => 1,
            Self::Service(IcingaServiceState::Critical) => 2,
            Self::Service(IcingaServiceState::Unknown) => 3,
            Self::Service(IcingaServiceState::Unreachable) => 4,
            Self::Service(IcingaServiceState::Pending) => 99,
        }
    }
}
