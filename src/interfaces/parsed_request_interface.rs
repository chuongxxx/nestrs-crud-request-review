use crate::types::{QueryFields, QueryFilter, QueryJoin, QuerySort, SCondition};
use serde_json::{Value, json};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParsedRequestParams {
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
}

impl ParsedRequestParams {
    /// Resolve the upstream precedence of `s`, `filter`, and `or`.
    /// Route parameter conditions are applied separately by the backend.
    pub fn resolved_search(&self) -> Option<SCondition> {
        if let Some(search) = &self.search {
            return Some(search.clone());
        }

        let group = |filters: &[QueryFilter]| {
            filters
                .iter()
                .map(QueryFilter::to_search)
                .collect::<Vec<_>>()
        };
        match (self.filter.as_slice(), self.or.as_slice()) {
            ([], []) => None,
            (filters, []) => Some(json!({ "$and": group(filters) })),
            ([], filters) => Some(json!({ "$or": group(filters) })),
            (filters, alternatives) => Some(json!({ "$or": [
                { "$and": group(filters) },
                { "$and": group(alternatives) },
            ] })),
        }
    }
}
