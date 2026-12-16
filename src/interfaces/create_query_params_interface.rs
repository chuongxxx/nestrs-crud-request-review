use crate::types::{QueryFields, QueryFilterMany, QueryJoinMany, QuerySortMany, SCondition};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CreateQueryParams {
    pub fields: Option<QueryFields>,
    pub search: Option<SCondition>,
    pub filter: Option<QueryFilterMany>,
    pub or: Option<QueryFilterMany>,
    pub join: Option<QueryJoinMany>,
    pub sort: Option<QuerySortMany>,
    pub limit: Option<f64>,
    pub offset: Option<f64>,
    pub page: Option<f64>,
    pub resetCache: Option<bool>,
    pub includeDeleted: Option<f64>,
}
