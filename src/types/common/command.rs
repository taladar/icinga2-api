//! Command - shared fields in the various command types
//!
//! [Definition in Icinga Source](https://github.com/Icinga/icinga2/blob/master/lib/icinga/command.ti)

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::serde::{
    deserialize_optional_seconds_as_duration, serialize_optional_duration_as_seconds,
};

use super::{
    custom_var_object::{CustomVarHolder, IcingaCustomVarObject},
    function::IcingaFunction,
};

/// shared fields in the various command objects
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IcingaCommand {
    /// shared config object and custom variable fields
    #[serde(flatten)]
    pub custom_var: IcingaCustomVarObject,
    /// the descriptions of the command arguments
    pub arguments: Option<BTreeMap<String, IcingaCommandArgumentDescription>>,
    /// the actual command
    pub command: Option<IcingaCommandLine>,
    /// environment variables
    pub env: Option<BTreeMap<String, String>>,
    /// function for execution
    pub execute: IcingaFunction,
    /// command timeout
    #[serde(default)]
    #[serde(
        serialize_with = "serialize_optional_duration_as_seconds",
        deserialize_with = "deserialize_optional_seconds_as_duration"
    )]
    pub timeout: Option<time::Duration>,
}

impl CustomVarHolder for IcingaCommand {
    fn custom_var_value(&self, name: &str) -> Option<&serde_json::Value> {
        self.custom_var.custom_var_value(name)
    }
}

/// command parameters (scalar values basically)
#[derive(Debug, Clone, Hash, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(untagged)]
pub enum IcingaCommandParameter {
    /// string value
    String(String),
    /// Boolean
    Boolean(bool),
    /// Integer
    Integer(i64),
}

/// command to execute with parameters
#[derive(Debug, Clone, Hash, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(untagged)]
pub enum IcingaCommandLine {
    /// a single string for the whole command, will likely need a shell to do
    /// word splitting
    Shell(String),
    /// an icinga function
    Function(IcingaFunction),
    /// individual command and parameters
    Exec(Vec<IcingaCommandParameter>),
}

/// set_if condition in command argument description
#[derive(Debug, Clone, Hash, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(untagged)]
pub enum IcingaArgumentCondition {
    /// a string condition, most likely a boolean variable
    String(String),
    /// a function condition
    Function(IcingaFunction),
}

/// value in command argument description
#[derive(Debug, Clone, Hash, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(untagged)]
pub enum IcingaArgumentValue {
    /// a string value, possibly containing macros
    String(String),
    /// a function calculating the value
    Function(IcingaFunction),
}

/// the description of a single command argument
#[derive(Debug, Clone, Hash, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(untagged)]
pub enum IcingaCommandArgumentDescription {
    /// a simple string with the argument(s)
    String(String),
    /// an icinga function
    Function(IcingaFunction),
    /// a full description with details
    FullDescription {
        /// the description of this argument
        description: Option<String>,
        /// the default value for this argument
        value: Option<IcingaArgumentValue>,
        /// name of an argument to set
        key: Option<String>,
        /// should the key be skipped
        skip_key: Option<bool>,
        /// should the key be repeated
        repeat_key: Option<bool>,
        /// condition when to set it
        set_if: Option<IcingaArgumentCondition>,
        /// is this argument required
        required: Option<bool>,
        /// determines the order in which the arguments are used
        order: Option<u64>,
        /// separator for multiple values
        separator: Option<String>,
    },
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::types::enums::object_type::IcingaObjectType;
    use pretty_assertions::assert_eq;
    use std::error::Error;

    /// parses an argument description with the given JSON as its value and
    /// returns the parsed value
    fn parse_value(
        value: &serde_json::Value,
    ) -> Result<Option<IcingaArgumentValue>, Box<dyn Error>> {
        let description = serde_json::from_value(serde_json::json!({ "value": value }))?;
        match description {
            IcingaCommandArgumentDescription::FullDescription { value, .. } => Ok(value),
            other => Err(format!("not a full description: {other:?}").into()),
        }
    }

    #[test]
    fn argument_value_can_be_a_string() -> Result<(), Box<dyn Error>> {
        assert_eq!(
            parse_value(&serde_json::json!("$host$"))?,
            Some(IcingaArgumentValue::String("$host$".to_string()))
        );
        Ok(())
    }

    #[test]
    fn argument_value_can_be_a_function() -> Result<(), Box<dyn Error>> {
        assert_eq!(
            parse_value(&serde_json::json!({
                "arguments": [],
                "deprecated": false,
                "name": "<anonymous>",
                "side_effect_free": false,
                "type": "Function"
            }))?,
            Some(IcingaArgumentValue::Function(IcingaFunction {
                arguments: vec![],
                deprecated: false,
                name: "<anonymous>".to_string(),
                side_effect_free: false,
                object_type: IcingaObjectType::Function,
            }))
        );
        Ok(())
    }
}
