use crate::exceptions::RequestQueryException;
use crate::interfaces::{ParamsOptions, ParsedRequestParams, RequestQueryBuilderOptions};
use crate::request_query_builder::RequestQueryBuilder;
use crate::request_query_validator::{
    validateCondition, validateJoin, validateNumeric, validateParamOption, validateSort,
    validateUUID,
};
use crate::types::{
    ComparisonOperator, ParamOptionType, QueryFields, QueryFilter, QueryJoin, QuerySort,
    QuerySortOperator, QueryValue, SCondition, SConditionAND, SFields,
};
use chrono::{DateTime, NaiveDate, NaiveDateTime, SecondsFormat, Utc};
use indexmap::IndexMap;
use serde_json::{Map, Number, Value};
use std::str::FromStr;

pub type QueryMap = IndexMap<String, QueryParamValue>;

#[derive(Debug, Clone, PartialEq)]
pub enum QueryParamValue {
    String(String),
    Array(Vec<String>),
}

impl QueryParamValue {
    pub fn values(&self) -> Vec<String> {
        match self {
            Self::String(value) => vec![value.clone()],
            Self::Array(values) => values.clone(),
        }
    }

    pub fn first(&self) -> Option<String> {
        match self {
            Self::String(value) => Some(value.clone()),
            Self::Array(values) => values.first().cloned(),
        }
    }
}

impl From<&str> for QueryParamValue {
    fn from(value: &str) -> Self {
        Self::String(value.to_owned())
    }
}

impl From<String> for QueryParamValue {
    fn from(value: String) -> Self {
        Self::String(value)
    }
}

impl From<Vec<String>> for QueryParamValue {
    fn from(value: Vec<String>) -> Self {
        Self::Array(value)
    }
}

impl From<Vec<&str>> for QueryParamValue {
    fn from(value: Vec<&str>) -> Self {
        Self::Array(value.into_iter().map(str::to_owned).collect())
    }
}

#[derive(Debug, Clone, Default)]
pub struct RequestQueryParser {
    pub fields: QueryFields,
    pub paramsFilter: Vec<QueryFilter>,
    pub authPersist: Option<Value>,
    pub classTransformOptions: Option<Value>,
    pub search: Option<SCondition>,
    pub filter: Vec<QueryFilter>,
    pub or: Vec<QueryFilter>,
    pub join: Vec<QueryJoin>,
    pub sort: Vec<QuerySort>,
    pub limit: Option<f64>,
    pub offset: Option<f64>,
    pub page: Option<f64>,
    pub cache: Option<f64>,
    pub includeDeleted: Option<f64>,
    _params: QueryMap,
    _query: QueryMap,
    _paramNames: Vec<String>,
    _paramsOptions: ParamsOptions,
    options: Option<RequestQueryBuilderOptions>,
}

impl RequestQueryParser {
    pub fn create() -> Self {
        Self::default()
    }

    pub fn with_options(options: RequestQueryBuilderOptions) -> Self {
        Self {
            options: Some(options),
            ..Self::default()
        }
    }

    pub fn getParsed(&self) -> ParsedRequestParams {
        ParsedRequestParams {
            fields: self.fields.clone(),
            paramsFilter: self.paramsFilter.clone(),
            authPersist: self.authPersist.clone(),
            classTransformOptions: self.classTransformOptions.clone(),
            search: self.search.clone(),
            filter: self.filter.clone(),
            or: self.or.clone(),
            join: self.join.clone(),
            sort: self.sort.clone(),
            limit: self.limit,
            offset: self.offset,
            page: self.page,
            cache: self.cache,
            includeDeleted: self.includeDeleted,
        }
    }

    pub fn parseQuery(&mut self, query: QueryMap) -> Result<&mut Self, RequestQueryException> {
        self._paramNames = query.keys().cloned().collect();
        self._query = query;
        self.filter.clear();
        self.or.clear();

        let search_data = self
            .getParamNames("search")
            .first()
            .and_then(|name| self._query.get(name))
            .and_then(QueryParamValue::first);
        self.search = self.parseSearchQueryParam(search_data.as_deref())?;

        if self.search.is_none() {
            self.filter =
                self.parseQueryParam("filter", |this, data| this.conditionParser("filter", data))?;
            self.or = self.parseQueryParam("or", |this, data| this.conditionParser("or", data))?;
        }

        self.fields = self
            .parseQueryParam("fields", |this, data| Ok(this.fieldsParser(data)))?
            .into_iter()
            .next()
            .unwrap_or_default();
        self.join = self.parseQueryParam("join", |this, data| this.joinParser(data))?;
        self.sort = self.parseQueryParam("sort", |this, data| this.sortParser(data))?;
        self.limit = self
            .parseQueryParam("limit", |this, data| this.numericParser("limit", data))?
            .into_iter()
            .next();
        self.offset = self
            .parseQueryParam("offset", |this, data| this.numericParser("offset", data))?
            .into_iter()
            .next();
        self.page = self
            .parseQueryParam("page", |this, data| this.numericParser("page", data))?
            .into_iter()
            .next();
        self.cache = self
            .parseQueryParam("cache", |this, data| this.numericParser("cache", data))?
            .into_iter()
            .next();
        self.includeDeleted = self
            .parseQueryParam("includeDeleted", |this, data| {
                this.numericParser("includeDeleted", data)
            })?
            .into_iter()
            .next();

        Ok(self)
    }

    pub fn parseParams(
        &mut self,
        params: QueryMap,
        options: ParamsOptions,
    ) -> Result<&mut Self, RequestQueryException> {
        // Do not retain filters from a preceding parse on failure.
        self.paramsFilter.clear();
        self._params = params;
        self._paramsOptions = options;
        let names: Vec<String> = self._params.keys().cloned().collect();
        let mut filters = Vec::new();
        for name in names {
            if let Some(filter) = self.paramParser(&name)? {
                filters.push(filter);
            }
        }
        self.paramsFilter = filters;
        Ok(self)
    }

    pub fn setAuthPersist(&mut self, persist: Option<Value>) {
        self.authPersist = Some(persist.unwrap_or_else(|| Value::Object(Map::new())));
    }

    pub fn setClassTransformOptions(&mut self, options: Option<Value>) {
        self.classTransformOptions = Some(options.unwrap_or_else(|| Value::Object(Map::new())));
    }

    pub fn convertFilterToSearch(&self, filter: &QueryFilter) -> SFields {
        filter.to_search()
    }

    fn _options(&self) -> RequestQueryBuilderOptions {
        self.options
            .clone()
            .unwrap_or_else(RequestQueryBuilder::getOptions)
    }

    fn getParamNames(&self, type_: &str) -> Vec<String> {
        let options = self._options();
        let configured = options.paramNamesMap.get(type_);
        self._paramNames
            .iter()
            .filter(|name| configured.matches(name) || bracketed_param_matches(configured, name))
            .cloned()
            .collect()
    }

    fn getParamValues<T, F>(
        &self,
        value: &QueryParamValue,
        mut parser: F,
    ) -> Result<Vec<T>, RequestQueryException>
    where
        F: FnMut(&str) -> Result<T, RequestQueryException>,
    {
        let mut parsed = Vec::new();
        for value in value.values().into_iter().filter(|value| !value.is_empty()) {
            parsed.push(parser(&value)?);
        }
        Ok(parsed)
    }

    fn parseQueryParam<T, F>(
        &self,
        type_: &str,
        mut parser: F,
    ) -> Result<Vec<T>, RequestQueryException>
    where
        F: FnMut(&Self, &str) -> Result<T, RequestQueryException>,
    {
        let mut result = Vec::new();
        for name in self.getParamNames(type_) {
            if let Some(value) = self._query.get(&name) {
                result.extend(self.getParamValues(value, |data| parser(self, data))?);
            }
        }
        Ok(result)
    }

    fn parseValue(&self, val: &str) -> QueryValue {
        match serde_json::from_str::<Value>(val) {
            Ok(Value::Object(_) | Value::Array(_)) => Value::String(val.to_owned()),
            Ok(Value::Number(number)) if !is_canonical_js_number(&number, val) => {
                Value::String(val.to_owned())
            }
            Ok(value) => value,
            Err(_) => Value::String(normalize_iso_date(val).unwrap_or_else(|| val.to_owned())),
        }
    }

    fn fieldsParser(&self, data: &str) -> QueryFields {
        data.split(&self._options().delimStr)
            .map(str::to_owned)
            .collect()
    }

    fn parseSearchQueryParam(
        &self,
        d: Option<&str>,
    ) -> Result<Option<SCondition>, RequestQueryException> {
        let Some(data) = d else {
            return Ok(None);
        };

        match serde_json::from_str::<Value>(data) {
            Ok(value) if value.is_object() => Ok(Some(value)),
            _ => Err(RequestQueryException::new(
                "Invalid search param. JSON expected",
            )),
        }
    }

    fn conditionParser(
        &self,
        cond: &str,
        data: &str,
    ) -> Result<QueryFilter, RequestQueryException> {
        let is_array_value = [
            "in", "notin", "between", "$in", "$notin", "$between", "$inL", "$notinL",
        ];
        let is_empty_value = ["isnull", "notnull", "$isnull", "$notnull"];
        let options = self._options();
        let param: Vec<&str> = data.split(&options.delim).collect();
        let field = param.first().copied().unwrap_or_default().to_owned();
        let operator = param.get(1).copied().unwrap_or_default().to_owned();
        let raw_value = param.get(2).copied().unwrap_or_default();

        let value = if is_array_value.iter().any(|name| name == &operator) {
            Value::Array(
                raw_value
                    .split(&options.delimStr)
                    .map(|value| self.parseValue(value))
                    .collect(),
            )
        } else {
            self.parseValue(raw_value)
        };

        if !is_empty_value.iter().any(|name| name == &operator) && !has_value(&value) {
            return Err(RequestQueryException::new(format!("Invalid {cond} value")));
        }

        let condition = QueryFilter {
            field,
            operator: operator as ComparisonOperator,
            value: Some(value),
        };
        validateCondition(&condition, cond)?;
        Ok(condition)
    }

    fn joinParser(&self, data: &str) -> Result<QueryJoin, RequestQueryException> {
        let options = self._options();
        let param: Vec<&str> = data.split(&options.delim).collect();
        let join = QueryJoin {
            field: param.first().copied().unwrap_or_default().to_owned(),
            select: param
                .get(1)
                .filter(|value| !value.is_empty())
                .map(|value| value.split(&options.delimStr).map(str::to_owned).collect()),
        };
        validateJoin(&join)?;
        Ok(join)
    }

    fn sortParser(&self, data: &str) -> Result<QuerySort, RequestQueryException> {
        let options = self._options();
        let param: Vec<&str> = data.split(&options.delimStr).collect();
        let order = param
            .get(1)
            .and_then(|value| QuerySortOperator::from_str(value).ok())
            .ok_or_else(|| RequestQueryException::new("Invalid sort order. ASC,DESC expected"))?;
        let sort = QuerySort {
            field: param.first().copied().unwrap_or_default().to_owned(),
            order,
        };
        validateSort(&sort)?;
        Ok(sort)
    }

    fn numericParser(&self, num: &str, data: &str) -> Result<f64, RequestQueryException> {
        let val = self.parseValue(data);
        let Some(number) = value_to_f64(&val) else {
            return Err(RequestQueryException::new(format!(
                "Invalid {num}. Number expected"
            )));
        };
        validateNumeric(number, num)?;
        Ok(number)
    }

    fn paramParser(&self, name: &str) -> Result<Option<QueryFilter>, RequestQueryException> {
        validateParamOption(&self._paramsOptions, name)?;
        let option = &self._paramsOptions[name];
        if option.disabled.unwrap_or(false) {
            return Ok(None);
        }

        // Path parameters are scalar; never silently drop a parent scope.
        let raw_value = match self._params.get(name) {
            Some(QueryParamValue::String(value)) if !value.is_empty() => value.clone(),
            _ => return Err(RequestQueryException::new(format!(
                "Invalid param {name}. Non-empty scalar expected"
            ))),
        };

        let mut value = Value::String(raw_value.clone());
        match option.type_ {
            Some(ParamOptionType::Number) => {
                value = self.parseValue(&raw_value);
                let Some(number) = value_to_f64(&value) else {
                    return Err(RequestQueryException::new(format!(
                        "Invalid param {name}. Number expected"
                    )));
                };
                validateNumeric(number, &format!("param {name}"))?;
            }
            Some(ParamOptionType::Uuid) => {
                validateUUID(&raw_value, name)?;
            }
            _ => {}
        }

        Ok(Some(QueryFilter {
            field: option.field.clone().unwrap_or_default(),
            operator: "$eq".to_owned(),
            value: Some(value),
        }))
    }
}

// NestJSX preserves input text if JavaScript's non-grouped number rendering
// differs from it. Never convert a value outside the safe-integer interval
// to a JSON number that a JavaScript client may round.
fn is_canonical_js_number(number: &Number, input: &str) -> bool {
    const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;
    let Some(number) = number.as_f64() else {
        return false;
    };
    if number.abs() > MAX_SAFE_INTEGER {
        return false;
    }
    let rendered = format!("{number:.3}");
    rendered.trim_end_matches('0').trim_end_matches('.') == input
}

fn normalize_iso_date(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    if bytes.len() < 10
        || !bytes[..4].iter().all(u8::is_ascii_digit)
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes[5..7]
            .iter()
            .chain(&bytes[8..10])
            .all(u8::is_ascii_digit)
    {
        return None;
    }
    let utc = if bytes.len() == 10 {
        NaiveDate::parse_from_str(input, "%Y-%m-%d")
            .ok()?
            .and_hms_opt(0, 0, 0)?
            .and_utc()
    } else {
        if bytes.len() < 19 || bytes[10] != b'T' {
            return None;
        }
        if let Ok(datetime) = DateTime::parse_from_rfc3339(input) {
            datetime.with_timezone(&Utc)
        } else if bytes.len() > 23
            && matches!(bytes[bytes.len() - 5], b'+' | b'-')
            && bytes[bytes.len() - 4..].iter().all(u8::is_ascii_digit)
        {
            let split = bytes.len() - 2;
            let with_colon = format!("{}:{}", &input[..split], &input[split..]);
            DateTime::parse_from_rfc3339(&with_colon)
                .ok()?
                .with_timezone(&Utc)
        } else {
            // Interpret timezone-free dates deterministically, never via the
            // server's local timezone. Explicit offsets are preserved as instants.
            NaiveDateTime::parse_from_str(input, "%Y-%m-%dT%H:%M:%S%.f")
                .ok()?
                .and_utc()
        }
    };
    Some(utc.to_rfc3339_opts(SecondsFormat::Millis, true))
}

fn bracketed_param_matches(configured: &crate::interfaces::ParamName, value: &str) -> bool {
    match configured {
        crate::interfaces::ParamName::Single(name) => value.starts_with(&format!("{name}[")),
        crate::interfaces::ParamName::Aliases(names) => names
            .iter()
            .any(|name| value.starts_with(&format!("{name}["))),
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

fn value_to_f64(value: &Value) -> Option<f64> {
    match value {
        Value::Number(number) => number.as_f64(),
        _ => None,
    }
}

#[allow(dead_code)]
fn number_value(value: f64) -> Value {
    Number::from_f64(value)
        .map(Value::Number)
        .unwrap_or(Value::Null)
}

#[allow(dead_code)]
fn _type_alias_compat(_: SConditionAND) {}
