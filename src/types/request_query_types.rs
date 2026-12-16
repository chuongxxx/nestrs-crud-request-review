use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fmt;
use std::str::FromStr;

pub type QueryFields = Vec<String>;
pub type ComparisonOperator = String;
pub type QueryValue = Value;
pub type SCondition = Value;
pub type SFields = Value;
pub type SConditionAND = Value;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueryFilter {
    pub field: String,
    pub operator: ComparisonOperator,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<QueryValue>,
}

impl QueryFilter {
    pub fn to_search(&self) -> SFields {
        let value = match self.operator.trim_start_matches('$') {
            "isnull" | "notnull" => Value::Bool(true),
            _ => self.value.clone().unwrap_or(Value::Null),
        };
        json!({ (&self.field): { (&self.operator): value } })
    }
}

pub type QueryFilterArr = (String, ComparisonOperator, Option<QueryValue>);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum QueryFilterInput {
    Object(QueryFilter),
    Tuple(String, ComparisonOperator, Option<QueryValue>),
}

impl QueryFilterInput {
    pub fn into_filter(self) -> QueryFilter {
        match self {
            Self::Object(filter) => filter,
            Self::Tuple(field, operator, value) => QueryFilter {
                field,
                operator,
                value,
            },
        }
    }
}

impl From<QueryFilter> for QueryFilterInput {
    fn from(value: QueryFilter) -> Self {
        Self::Object(value)
    }
}

impl From<QueryFilterArr> for QueryFilterInput {
    fn from(value: QueryFilterArr) -> Self {
        Self::Tuple(value.0, value.1, value.2)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum QueryFilterMany {
    One(QueryFilterInput),
    Many(Vec<QueryFilterInput>),
}

impl QueryFilterMany {
    pub fn into_vec(self) -> Vec<QueryFilterInput> {
        match self {
            Self::One(value) => vec![value],
            Self::Many(values) => values,
        }
    }
}

impl<T> From<T> for QueryFilterMany
where
    T: Into<QueryFilterInput>,
{
    fn from(value: T) -> Self {
        Self::One(value.into())
    }
}

impl<T> From<Vec<T>> for QueryFilterMany
where
    T: Into<QueryFilterInput>,
{
    fn from(values: Vec<T>) -> Self {
        Self::Many(values.into_iter().map(Into::into).collect())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QueryJoin {
    pub field: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub select: Option<QueryFields>,
}

pub type QueryJoinArr = (String, Option<QueryFields>);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum QueryJoinInput {
    Object(QueryJoin),
    Tuple(String, Option<QueryFields>),
}

impl QueryJoinInput {
    pub fn into_join(self) -> QueryJoin {
        match self {
            Self::Object(join) => join,
            Self::Tuple(field, select) => QueryJoin { field, select },
        }
    }
}

impl From<QueryJoin> for QueryJoinInput {
    fn from(value: QueryJoin) -> Self {
        Self::Object(value)
    }
}

impl From<QueryJoinArr> for QueryJoinInput {
    fn from(value: QueryJoinArr) -> Self {
        Self::Tuple(value.0, value.1)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum QueryJoinMany {
    One(QueryJoinInput),
    Many(Vec<QueryJoinInput>),
}

impl QueryJoinMany {
    pub fn into_vec(self) -> Vec<QueryJoinInput> {
        match self {
            Self::One(value) => vec![value],
            Self::Many(values) => values,
        }
    }
}

impl<T> From<T> for QueryJoinMany
where
    T: Into<QueryJoinInput>,
{
    fn from(value: T) -> Self {
        Self::One(value.into())
    }
}

impl<T> From<Vec<T>> for QueryJoinMany
where
    T: Into<QueryJoinInput>,
{
    fn from(values: Vec<T>) -> Self {
        Self::Many(values.into_iter().map(Into::into).collect())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum QuerySortOperator {
    ASC,
    DESC,
}

impl fmt::Display for QuerySortOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ASC => f.write_str("ASC"),
            Self::DESC => f.write_str("DESC"),
        }
    }
}

impl FromStr for QuerySortOperator {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "ASC" => Ok(Self::ASC),
            "DESC" => Ok(Self::DESC),
            _ => Err(()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuerySort {
    pub field: String,
    pub order: QuerySortOperator,
}

pub type QuerySortArr = (String, QuerySortOperator);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum QuerySortInput {
    Object(QuerySort),
    Tuple(String, QuerySortOperator),
}

impl QuerySortInput {
    pub fn into_sort(self) -> QuerySort {
        match self {
            Self::Object(sort) => sort,
            Self::Tuple(field, order) => QuerySort { field, order },
        }
    }
}

impl From<QuerySort> for QuerySortInput {
    fn from(value: QuerySort) -> Self {
        Self::Object(value)
    }
}

impl From<QuerySortArr> for QuerySortInput {
    fn from(value: QuerySortArr) -> Self {
        Self::Tuple(value.0, value.1)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum QuerySortMany {
    One(QuerySortInput),
    Many(Vec<QuerySortInput>),
}

impl QuerySortMany {
    pub fn into_vec(self) -> Vec<QuerySortInput> {
        match self {
            Self::One(value) => vec![value],
            Self::Many(values) => values,
        }
    }
}

impl<T> From<T> for QuerySortMany
where
    T: Into<QuerySortInput>,
{
    fn from(value: T) -> Self {
        Self::One(value.into())
    }
}

impl<T> From<Vec<T>> for QuerySortMany
where
    T: Into<QuerySortInput>,
{
    fn from(values: Vec<T>) -> Self {
        Self::Many(values.into_iter().map(Into::into).collect())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CondOperator {
    EQUALS,
    NOT_EQUALS,
    GREATER_THAN,
    LOWER_THAN,
    GREATER_THAN_EQUALS,
    LOWER_THAN_EQUALS,
    STARTS,
    ENDS,
    CONTAINS,
    EXCLUDES,
    IN,
    NOT_IN,
    IS_NULL,
    NOT_NULL,
    BETWEEN,
    EQUALS_LOW,
    NOT_EQUALS_LOW,
    STARTS_LOW,
    ENDS_LOW,
    CONTAINS_LOW,
    EXCLUDES_LOW,
    IN_LOW,
    NOT_IN_LOW,
}

impl CondOperator {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::EQUALS => "$eq",
            Self::NOT_EQUALS => "$ne",
            Self::GREATER_THAN => "$gt",
            Self::LOWER_THAN => "$lt",
            Self::GREATER_THAN_EQUALS => "$gte",
            Self::LOWER_THAN_EQUALS => "$lte",
            Self::STARTS => "$starts",
            Self::ENDS => "$ends",
            Self::CONTAINS => "$cont",
            Self::EXCLUDES => "$excl",
            Self::IN => "$in",
            Self::NOT_IN => "$notin",
            Self::IS_NULL => "$isnull",
            Self::NOT_NULL => "$notnull",
            Self::BETWEEN => "$between",
            Self::EQUALS_LOW => "$eqL",
            Self::NOT_EQUALS_LOW => "$neL",
            Self::STARTS_LOW => "$startsL",
            Self::ENDS_LOW => "$endsL",
            Self::CONTAINS_LOW => "$contL",
            Self::EXCLUDES_LOW => "$exclL",
            Self::IN_LOW => "$inL",
            Self::NOT_IN_LOW => "$notinL",
        }
    }
}

impl fmt::Display for CondOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
