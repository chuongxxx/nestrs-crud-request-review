use crate::types::ParamOptionType;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};

pub type ParamsOptions = IndexMap<String, ParamOption>;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParamOption {
    pub field: Option<String>,
    #[serde(rename = "type")]
    pub type_: Option<ParamOptionType>,
    pub primary: Option<bool>,
    pub disabled: Option<bool>,
}
