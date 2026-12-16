use crud_request::{
    ParamOption, ParamOptionType, ParamsOptions, QueryFilter, QueryMap, QueryParamValue,
    QuerySortOperator, RequestQueryBuilder, RequestQueryParser,
};
use serde_json::json;

#[test]
fn builder_matches_core_query_shapes() {
    let mut qb = RequestQueryBuilder::new();
    qb.select(vec!["id".into(), "name".into()])
        .unwrap()
        .setFilter(("age".into(), "$gte".into(), Some(json!(21))))
        .unwrap()
        .setJoin(("profile".into(), Some(vec!["avatar".into()])))
        .unwrap()
        .sortBy(("name".into(), QuerySortOperator::ASC))
        .unwrap()
        .setLimit(10.0)
        .unwrap();

    assert_eq!(
        qb.query(false),
        "fields=id,name&filter[0]=age||$gte||21&join[0]=profile||avatar&sort[0]=name,ASC&limit=10"
    );
}

#[test]
fn parser_reads_filter_join_sort_numeric_and_params() {
    let mut query = QueryMap::new();
    query.insert(
        "filter".into(),
        QueryParamValue::from(vec!["age||$gte||21"]),
    );
    query.insert(
        "join".into(),
        QueryParamValue::from(vec!["profile||avatar"]),
    );
    query.insert("sort".into(), QueryParamValue::from(vec!["name,ASC"]));
    query.insert("limit".into(), QueryParamValue::from("10"));

    let mut parser = RequestQueryParser::create();
    parser.parseQuery(query).unwrap();

    assert_eq!(
        parser.filter,
        vec![QueryFilter {
            field: "age".into(),
            operator: "$gte".into(),
            value: Some(json!(21))
        }]
    );
    assert_eq!(parser.join[0].field, "profile");
    assert_eq!(parser.join[0].select, Some(vec!["avatar".into()]));
    assert_eq!(parser.sort[0].order, QuerySortOperator::ASC);
    assert_eq!(parser.limit, Some(10.0));

    let mut params = QueryMap::new();
    params.insert("id".into(), QueryParamValue::from("42"));
    let mut options = ParamsOptions::new();
    options.insert(
        "id".into(),
        ParamOption {
            field: Some("id".into()),
            type_: Some(ParamOptionType::Number),
            primary: Some(true),
            disabled: None,
        },
    );
    parser.parseParams(params, options).unwrap();
    assert_eq!(parser.paramsFilter[0].value, Some(json!(42)));
}

#[test]
fn search_suppresses_filter_and_or_like_upstream_builder() {
    let mut qb = RequestQueryBuilder::new();
    qb.setFilter(("age".into(), "$gte".into(), Some(json!(21))))
        .unwrap()
        .search(json!({ "name": { "$eq": "Ada" } }))
        .unwrap();

    assert_eq!(qb.query(false), "s={\"name\":{\"$eq\":\"Ada\"}}");
    assert!(!qb.query(true).contains("filter%5B0%5D"));
}
#[test]
fn reused_parser_clears_filters_and_preserves_single_item_lists() {
    let mut parser = crud_request::RequestQueryParser::create();
    parser
        .parseQuery(
            [("filter".into(), "id||$in||7".into())]
                .into_iter()
                .collect(),
        )
        .unwrap();
    assert_eq!(parser.filter[0].value, Some(serde_json::json!([7])));
    parser
        .parseQuery([("s".into(), "{\"id\":1}".into())].into_iter().collect())
        .unwrap();
    assert!(parser.filter.is_empty());
    assert_eq!(parser.search, Some(serde_json::json!({"id":1})));
    parser.parseQuery(Default::default()).unwrap();
    assert!(parser.search.is_none());
    assert!(parser.filter.is_empty());
}
