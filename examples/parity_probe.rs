use crud_request::{
    ParamOption, ParamOptionType, ParamsOptions, QueryMap, QuerySortOperator, RequestQueryBuilder,
    RequestQueryException, RequestQueryParser,
};
use serde_json::{Value, json};

fn query(value: &Value) -> QueryMap {
    value
        .as_object()
        .unwrap()
        .iter()
        .map(|(key, value)| {
            let item = if let Some(text) = value.as_str() {
                text.into()
            } else {
                value
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|item| item.as_str().unwrap())
                    .collect::<Vec<_>>()
                    .into()
            };
            (key.clone(), item)
        })
        .collect()
}

fn probe(input: Value) -> Result<Value, RequestQueryException> {
    let operation = input["operation"].as_str().unwrap_or("parse");
    let mut parser = RequestQueryParser::create();
    if operation == "build" {
        let mut builder = RequestQueryBuilder::new();
        builder
            .select(vec!["id".into(), "label".into()])?
            .setFilter(("label".into(), "$eq".into(), Some(json!("Café & tea"))))?
            .setJoin(("team".into(), Some(vec!["title".into()])))?
            .sortBy(("label".into(), QuerySortOperator::ASC))?
            .setLimit(10.0)?;
        return Ok(json!([builder.query(false), builder.query(true)]));
    }
    if operation == "reuse" {
        parser.parseQuery(query(&input["initial"]))?;
    }
    if operation == "params" {
        let mut opts = ParamsOptions::new();
        opts.insert(
            "id".into(),
            ParamOption {
                field: Some("entityId".into()),
                type_: Some(ParamOptionType::Number),
                primary: Some(true),
                disabled: None,
            },
        );
        parser.parseParams(query(&input["query"]), opts)?;
    } else {
        parser.parseQuery(query(&input["query"]))?;
    }
    let p = parser.getParsed();
    Ok(json!({
        "fields": p.fields, "paramsFilter": p.paramsFilter,
        "search": p.search, "filter": p.filter, "or": p.or,
        "join": p.join, "sort": p.sort, "limit": p.limit,
        "page": p.page, "offset": p.offset,
        "includeDeleted": p.includeDeleted, "cache": p.cache
    }))
}

fn main() {
    let input = serde_json::from_str(&std::env::args().nth(1).unwrap()).unwrap();
    let out = match probe(input) {
        Ok(value) => json!({"value": value}),
        Err(error) => json!({"error": error.to_string()}),
    };
    println!("{out}");
}
