use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ParamName {
    Single(String),
    Aliases(Vec<String>),
}

impl ParamName {
    pub fn first(&self) -> String {
        match self {
            Self::Single(value) => value.clone(),
            Self::Aliases(values) => values.first().cloned().unwrap_or_default(),
        }
    }

    pub fn matches(&self, value: &str) -> bool {
        match self {
            Self::Single(name) => name == value,
            Self::Aliases(names) => names.iter().any(|name| name == value),
        }
    }
}

impl From<&str> for ParamName {
    fn from(value: &str) -> Self {
        Self::Single(value.to_owned())
    }
}

impl From<String> for ParamName {
    fn from(value: String) -> Self {
        Self::Single(value)
    }
}

impl From<Vec<&str>> for ParamName {
    fn from(values: Vec<&str>) -> Self {
        Self::Aliases(values.into_iter().map(str::to_owned).collect())
    }
}

impl From<Vec<String>> for ParamName {
    fn from(values: Vec<String>) -> Self {
        Self::Aliases(values)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParamNamesMap {
    pub fields: ParamName,
    pub search: ParamName,
    pub filter: ParamName,
    pub or: ParamName,
    pub join: ParamName,
    pub sort: ParamName,
    pub limit: ParamName,
    pub offset: ParamName,
    pub page: ParamName,
    pub cache: ParamName,
    pub includeDeleted: ParamName,
}

impl Default for ParamNamesMap {
    fn default() -> Self {
        Self {
            fields: ParamName::from(vec!["fields", "select"]),
            search: ParamName::from("s"),
            filter: ParamName::from("filter"),
            or: ParamName::from("or"),
            join: ParamName::from("join"),
            sort: ParamName::from("sort"),
            limit: ParamName::from(vec!["limit", "per_page"]),
            offset: ParamName::from("offset"),
            page: ParamName::from("page"),
            cache: ParamName::from("cache"),
            includeDeleted: ParamName::from("include_deleted"),
        }
    }
}

impl ParamNamesMap {
    pub fn get(&self, key: &str) -> &ParamName {
        match key {
            "fields" => &self.fields,
            "search" => &self.search,
            "filter" => &self.filter,
            "or" => &self.or,
            "join" => &self.join,
            "sort" => &self.sort,
            "limit" => &self.limit,
            "offset" => &self.offset,
            "page" => &self.page,
            "cache" => &self.cache,
            "includeDeleted" | "include_deleted" => &self.includeDeleted,
            _ => &self.filter,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RequestQueryBuilderOptions {
    pub delim: String,
    pub delimStr: String,
    pub paramNamesMap: ParamNamesMap,
}

impl Default for RequestQueryBuilderOptions {
    fn default() -> Self {
        Self {
            delim: "||".to_owned(),
            delimStr: ",".to_owned(),
            paramNamesMap: ParamNamesMap::default(),
        }
    }
}
