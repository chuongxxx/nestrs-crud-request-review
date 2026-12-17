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

#[test]
fn normalizes_iso_dates_to_utc_with_milliseconds() {
    let mut parser = RequestQueryParser::create();
    parser
        .parseQuery(
            [(
                "filter".into(),
                vec![
                    "createdAt||$gte||2026-01-02T01:00:00+01:00",
                    "updatedAt||$lte||2026-06-04T05:30:00.125+0530",
                    "date||$eq||2026-01-02",
                    "invalid||$eq||2026-02-30",
                ]
                .into(),
            )]
            .into_iter()
            .collect(),
        )
        .unwrap();
    let values: Vec<_> = parser
        .filter
        .iter()
        .map(|filter| filter.value.clone().unwrap())
        .collect();
    assert_eq!(
        values,
        vec![
            json!("2026-01-02T00:00:00.000Z"),
            json!("2026-06-04T00:00:00.125Z"),
            json!("2026-01-02T00:00:00.000Z"),
            json!("2026-02-30"),
        ]
    );
}

#[test]
fn preserves_large_and_noncanonical_numeric_text() {
    let mut parser = RequestQueryParser::create();
    parser
        .parseQuery(
            [(
                "filter".into(),
                vec![
                    "id||$eq||9007199254740993",
                    "id||$in||7,9007199254740993",
                    "negative||$eq||-9007199254740993",
                    "fixed||$eq||1.50",
                    "decimal||$eq||1.125",
                    "precise||$eq||1.1234",
                    "literal||$eq||[1,2]",
                ]
                .into(),
            )]
            .into_iter()
            .collect(),
        )
        .unwrap();
    let values: Vec<_> = parser
        .filter
        .iter()
        .map(|filter| filter.value.clone().unwrap())
        .collect();
    assert_eq!(
        values,
        vec![
            json!("9007199254740993"),
            json!([7, "9007199254740993"]),
            json!("-9007199254740993"),
            json!("1.50"),
            json!(1.125),
            json!("1.1234"),
            json!("[1,2]"),
        ]
    );
}

#[test]
fn rejects_array_search_and_retains_safe_reuse_behavior() {
    let mut parser = RequestQueryParser::create();
    assert!(
        parser
            .parseQuery([("s".into(), "[1,2]".into())].into_iter().collect())
            .is_err()
    );
    parser
        .parseQuery(
            [
                ("page".into(), "3".into()),
                ("filter".into(), "age||$gte||21".into()),
            ]
            .into_iter()
            .collect(),
        )
        .unwrap();
    parser.parseQuery(Default::default()).unwrap();
    assert!(parser.filter.is_empty());
    assert_eq!(parser.page, None);
}

#[test]
fn nested_route_params_reject_ambiguous_parent_and_clear_stale_filters() {
    let mut parser = RequestQueryParser::create();
    let options: ParamsOptions = [
        ("companyId".into(), ParamOption {
            field: Some("company_id".into()),
            type_: Some(ParamOptionType::Uuid),
            primary: Some(false),
            disabled: Some(false),
        }),
        ("id".into(), ParamOption {
            field: Some("id".into()),
            type_: Some(ParamOptionType::Number),
            primary: Some(true),
            disabled: Some(false),
        }),
    ].into_iter().collect();
    let company = "550e8400-e29b-41d4-a716-446655440000";
    let params: QueryMap = [
        ("companyId".into(), QueryParamValue::from(company)),
        ("id".into(), QueryParamValue::from("42")),
    ].into_iter().collect();
    parser.parseParams(params, options.clone()).unwrap();
    assert_eq!(parser.paramsFilter.len(), 2);
    assert_eq!(parser.paramsFilter[0].field, "company_id");
    assert_eq!(parser.paramsFilter[0].value, Some(serde_json::json!(company)));
    assert_eq!(parser.paramsFilter[1].value, Some(serde_json::json!(42)));
    for invalid in [
        QueryParamValue::Array(vec![company.into(), company.into()]),
        QueryParamValue::Array(vec![]),
        QueryParamValue::from(""),
        QueryParamValue::from("invalid-uuid"),
    ] {
        let params: QueryMap = [("companyId".into(), invalid)].into_iter().collect();
        assert!(parser.parseParams(params, options.clone()).is_err());
        assert!(parser.paramsFilter.is_empty());
    }
    let params: QueryMap = [("companyId".into(), QueryParamValue::from(company))].into_iter().collect();
    parser.parseParams(params, options).unwrap();
    assert_eq!(parser.paramsFilter.len(), 1);
}
