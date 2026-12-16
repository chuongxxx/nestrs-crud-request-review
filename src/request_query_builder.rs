use crate::exceptions::RequestQueryException;
use crate::interfaces::{CreateQueryParams, ParamNamesMap, RequestQueryBuilderOptions};
use crate::request_query_validator::{
    validateCondition, validateFields, validateJoin, validateNumeric, validateSort,
};
use crate::types::{
    QueryFields, QueryFilterInput, QueryFilterMany, QueryJoinInput, QueryJoinMany, QuerySortInput,
    QuerySortMany, SCondition,
};
use indexmap::IndexMap;
use serde_json::Value;
use std::sync::{LazyLock, RwLock};

static OPTIONS: LazyLock<RwLock<RequestQueryBuilderOptions>> =
    LazyLock::new(|| RwLock::new(RequestQueryBuilderOptions::default()));

#[derive(Debug, Clone, PartialEq)]
pub enum QueryObjectValue {
    String(String),
    Number(f64),
    Array(Vec<String>),
    Undefined,
}

impl QueryObjectValue {
    fn as_query_parts(&self, key: &str) -> Vec<(String, String)> {
        match self {
            Self::String(value) => vec![(key.to_owned(), value.clone())],
            Self::Number(value) => vec![(key.to_owned(), format_number(*value))],
            Self::Array(values) => values
                .iter()
                .enumerate()
                .map(|(index, value)| (format!("{key}[{index}]"), value.clone()))
                .collect(),
            Self::Undefined => Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RequestQueryBuilder {
    pub queryObject: IndexMap<String, QueryObjectValue>,
    pub queryString: String,
    paramNames: IndexMap<String, String>,
}

impl Default for RequestQueryBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl RequestQueryBuilder {
    pub fn new() -> Self {
        let mut this = Self {
            queryObject: IndexMap::new(),
            queryString: String::new(),
            paramNames: IndexMap::new(),
        };
        this.setParamNames();
        this
    }

    pub fn setOptions(options: RequestQueryBuilderOptions) {
        *OPTIONS.write().expect("crud-request options lock poisoned") = options;
    }

    pub fn getOptions() -> RequestQueryBuilderOptions {
        OPTIONS
            .read()
            .expect("crud-request options lock poisoned")
            .clone()
    }

    pub fn create(params: Option<CreateQueryParams>) -> Result<Self, RequestQueryException> {
        let mut qb = Self::new();
        if let Some(params) = params {
            qb.createFromParams(params)?;
        }
        Ok(qb)
    }

    pub fn options(&self) -> RequestQueryBuilderOptions {
        Self::getOptions()
    }

    pub fn setParamNames(&mut self) {
        let options = Self::getOptions();
        let map = options.paramNamesMap;
        self.paramNames.clear();
        self.paramNames
            .insert("fields".to_owned(), map.fields.first());
        self.paramNames
            .insert("search".to_owned(), map.search.first());
        self.paramNames
            .insert("filter".to_owned(), map.filter.first());
        self.paramNames.insert("or".to_owned(), map.or.first());
        self.paramNames.insert("join".to_owned(), map.join.first());
        self.paramNames.insert("sort".to_owned(), map.sort.first());
        self.paramNames
            .insert("limit".to_owned(), map.limit.first());
        self.paramNames
            .insert("offset".to_owned(), map.offset.first());
        self.paramNames.insert("page".to_owned(), map.page.first());
        self.paramNames
            .insert("cache".to_owned(), map.cache.first());
        self.paramNames
            .insert("includeDeleted".to_owned(), map.includeDeleted.first());
    }

    pub fn query(&mut self, encode: bool) -> String {
        if self
            .queryObject
            .contains_key(self.param_name("search").as_str())
        {
            let filter = self.param_name("filter");
            let or = self.param_name("or");
            self.queryObject.insert(filter, QueryObjectValue::Undefined);
            self.queryObject.insert(or, QueryObjectValue::Undefined);
        }

        let mut parts = Vec::new();
        for (key, value) in &self.queryObject {
            for (part_key, part_value) in value.as_query_parts(key) {
                let key = if encode {
                    encode_component(&part_key)
                } else {
                    part_key
                };
                let value = if encode {
                    encode_component(&part_value)
                } else {
                    part_value
                };
                parts.push(format!("{key}={value}"));
            }
        }
        self.queryString = parts.join("&");
        self.queryString.clone()
    }

    pub fn select(&mut self, fields: QueryFields) -> Result<&mut Self, RequestQueryException> {
        if !fields.is_empty() {
            validateFields(&fields)?;
            let param = self.param_name("fields");
            self.queryObject.insert(
                param,
                QueryObjectValue::String(fields.join(&self.options().delimStr)),
            );
        }
        Ok(self)
    }

    pub fn search(&mut self, s: SCondition) -> Result<&mut Self, RequestQueryException> {
        if s.is_object() {
            let param = self.param_name("search");
            self.queryObject
                .insert(param, QueryObjectValue::String(s.to_string()));
        }
        Ok(self)
    }

    pub fn setFilter<T>(&mut self, f: T) -> Result<&mut Self, RequestQueryException>
    where
        T: Into<QueryFilterMany>,
    {
        self.setCondition(f.into(), "filter")?;
        Ok(self)
    }

    pub fn setOr<T>(&mut self, f: T) -> Result<&mut Self, RequestQueryException>
    where
        T: Into<QueryFilterMany>,
    {
        self.setCondition(f.into(), "or")?;
        Ok(self)
    }

    pub fn setJoin<T>(&mut self, j: T) -> Result<&mut Self, RequestQueryException>
    where
        T: Into<QueryJoinMany>,
    {
        let additions = j
            .into()
            .into_vec()
            .into_iter()
            .map(|item| self.addJoin(item))
            .collect::<Result<Vec<_>, _>>()?;
        let param = self.checkQueryObjectParam("join", Some(Vec::new()));
        match self.queryObject.get_mut(&param) {
            Some(QueryObjectValue::Array(values)) => values.extend(additions),
            _ => {
                self.queryObject
                    .insert(param, QueryObjectValue::Array(additions));
            }
        }
        Ok(self)
    }

    pub fn sortBy<T>(&mut self, s: T) -> Result<&mut Self, RequestQueryException>
    where
        T: Into<QuerySortMany>,
    {
        let additions = s
            .into()
            .into_vec()
            .into_iter()
            .map(|item| self.addSortBy(item))
            .collect::<Result<Vec<_>, _>>()?;
        let param = self.checkQueryObjectParam("sort", Some(Vec::new()));
        match self.queryObject.get_mut(&param) {
            Some(QueryObjectValue::Array(values)) => values.extend(additions),
            _ => {
                self.queryObject
                    .insert(param, QueryObjectValue::Array(additions));
            }
        }
        Ok(self)
    }

    pub fn setLimit(&mut self, n: f64) -> Result<&mut Self, RequestQueryException> {
        self.setNumeric(n, "limit")?;
        Ok(self)
    }

    pub fn setOffset(&mut self, n: f64) -> Result<&mut Self, RequestQueryException> {
        self.setNumeric(n, "offset")?;
        Ok(self)
    }

    pub fn setPage(&mut self, n: f64) -> Result<&mut Self, RequestQueryException> {
        self.setNumeric(n, "page")?;
        Ok(self)
    }

    pub fn resetCache(&mut self) -> Result<&mut Self, RequestQueryException> {
        self.setNumeric(0.0, "cache")?;
        Ok(self)
    }

    pub fn setIncludeDeleted(&mut self, n: f64) -> Result<&mut Self, RequestQueryException> {
        self.setNumeric(n, "includeDeleted")?;
        Ok(self)
    }

    pub fn cond<T>(&self, f: T, cond: &str) -> Result<String, RequestQueryException>
    where
        T: Into<QueryFilterInput>,
    {
        let filter = f.into().into_filter();
        validateCondition(&filter, cond)?;
        let d = self.options().delim;

        let value = filter
            .value
            .as_ref()
            .filter(|value| has_value(value))
            .map(|value| format!("{d}{}", value_to_query_string(value)))
            .unwrap_or_default();

        Ok(format!("{}{}{}{}", filter.field, d, filter.operator, value))
    }

    fn addJoin(&self, j: QueryJoinInput) -> Result<String, RequestQueryException> {
        let join = j.into_join();
        validateJoin(&join)?;
        let d = self.options().delim;
        let ds = self.options().delimStr;
        let select = join
            .select
            .filter(|select| !select.is_empty())
            .map(|select| format!("{d}{}", select.join(&ds)))
            .unwrap_or_default();
        Ok(format!("{}{}", join.field, select))
    }

    fn addSortBy(&self, s: QuerySortInput) -> Result<String, RequestQueryException> {
        let sort = s.into_sort();
        validateSort(&sort)?;
        Ok(format!(
            "{}{}{}",
            sort.field,
            self.options().delimStr,
            sort.order
        ))
    }

    fn createFromParams(
        &mut self,
        params: CreateQueryParams,
    ) -> Result<&mut Self, RequestQueryException> {
        if let Some(fields) = params.fields {
            self.select(fields)?;
        }
        if let Some(search) = params.search {
            self.search(search)?;
        }
        if let Some(filter) = params.filter {
            self.setCondition(filter, "filter")?;
        }
        if let Some(or) = params.or {
            self.setCondition(or, "or")?;
        }
        if let Some(join) = params.join {
            self.setJoin(join)?;
        }
        if let Some(limit) = params.limit {
            self.setLimit(limit)?;
        }
        if let Some(offset) = params.offset {
            self.setOffset(offset)?;
        }
        if let Some(page) = params.page {
            self.setPage(page)?;
        }
        if let Some(sort) = params.sort {
            self.sortBy(sort)?;
        }
        if params.resetCache.unwrap_or(false) {
            self.resetCache()?;
        }
        if let Some(include_deleted) = params.includeDeleted {
            self.setIncludeDeleted(include_deleted)?;
        }
        Ok(self)
    }

    fn checkQueryObjectParam(&mut self, cond: &str, defaults: Option<Vec<String>>) -> String {
        let param = self.param_name(cond);
        if !self.queryObject.contains_key(&param)
            && let Some(values) = defaults
        {
            self.queryObject
                .insert(param.clone(), QueryObjectValue::Array(values));
        }
        param
    }

    fn setCondition(
        &mut self,
        f: QueryFilterMany,
        cond: &str,
    ) -> Result<(), RequestQueryException> {
        let additions = f
            .into_vec()
            .into_iter()
            .map(|item| self.cond(item, cond))
            .collect::<Result<Vec<_>, _>>()?;
        let param = self.checkQueryObjectParam(cond, Some(Vec::new()));
        match self.queryObject.get_mut(&param) {
            Some(QueryObjectValue::Array(values)) => values.extend(additions),
            _ => {
                self.queryObject
                    .insert(param, QueryObjectValue::Array(additions));
            }
        }
        Ok(())
    }

    fn setNumeric(&mut self, n: f64, cond: &str) -> Result<(), RequestQueryException> {
        validateNumeric(n, cond)?;
        let param = self.param_name(cond);
        self.queryObject.insert(param, QueryObjectValue::Number(n));
        Ok(())
    }

    fn param_name(&self, cond: &str) -> String {
        self.paramNames
            .get(cond)
            .cloned()
            .unwrap_or_else(|| ParamNamesMap::default().get(cond).first())
    }
}

fn has_value(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::String(value) => !value.is_empty(),
        Value::Array(values) => !values.is_empty(),
        _ => true,
    }
}

fn value_to_query_string(value: &Value) -> String {
    match value {
        Value::String(value) => value.clone(),
        Value::Number(number) => number.to_string(),
        Value::Bool(value) => value.to_string(),
        Value::Array(values) => values
            .iter()
            .map(value_to_query_string)
            .collect::<Vec<_>>()
            .join(","),
        Value::Null => String::new(),
        Value::Object(_) => value.to_string(),
    }
}

fn format_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        value.to_string()
    }
}

fn encode_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        let keep = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~');
        if keep {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}
