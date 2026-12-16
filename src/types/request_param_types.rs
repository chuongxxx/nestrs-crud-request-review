use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ParamOptionType {
    Number,
    String,
    Uuid,
}

impl fmt::Display for ParamOptionType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
            Self::Number => "number",
            Self::String => "string",
            Self::Uuid => "uuid",
        };
        f.write_str(value)
    }
}

impl FromStr for ParamOptionType {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "number" => Ok(Self::Number),
            "string" => Ok(Self::String),
            "uuid" => Ok(Self::Uuid),
            _ => Err(()),
        }
    }
}
