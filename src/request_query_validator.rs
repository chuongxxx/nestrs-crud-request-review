use crate::exceptions::RequestQueryException;
use crate::interfaces::ParamsOptions;
use crate::types::{ComparisonOperator, QueryFields, QueryFilter, QueryJoin, QuerySort};

pub const DEPRECATED_COMPARISON_OPERATORS_LIST: &[&str] = &[
    "eq", "ne", "gt", "lt", "gte", "lte", "starts", "ends", "cont", "excl", "in", "notin",
    "isnull", "notnull", "between",
];

pub const COND_OPERATORS_LIST: &[&str] = &[
    "$eq", "$ne", "$gt", "$lt", "$gte", "$lte", "$starts", "$ends", "$cont", "$excl", "$in",
    "$notin", "$isnull", "$notnull", "$between", "$eqL", "$neL", "$startsL", "$endsL", "$contL",
    "$exclL", "$inL", "$notinL",
];

pub const SORT_ORDERS_LIST: &[&str] = &["ASC", "DESC"];

pub fn comparison_operators_list() -> Vec<&'static str> {
    DEPRECATED_COMPARISON_OPERATORS_LIST
        .iter()
        .copied()
        .chain(COND_OPERATORS_LIST.iter().copied())
        .collect()
}

pub fn validateFields(fields: &QueryFields) -> Result<(), RequestQueryException> {
    if fields.iter().all(|field| !field.is_empty()) {
        Ok(())
    } else {
        Err(RequestQueryException::new(
            "Invalid fields. Array of strings expected",
        ))
    }
}

pub fn validateCondition(val: &QueryFilter, cond: &str) -> Result<(), RequestQueryException> {
    if val.field.trim().is_empty() {
        return Err(RequestQueryException::new(format!(
            "Invalid field type in {cond} condition. String expected"
        )));
    }
    validateComparisonOperator(&val.operator)
}

pub fn validateComparisonOperator(
    operator: &ComparisonOperator,
) -> Result<(), RequestQueryException> {
    if comparison_operators_list()
        .iter()
        .any(|candidate| candidate == operator)
    {
        Ok(())
    } else {
        Err(RequestQueryException::new(format!(
            "Invalid comparison operator. {} expected",
            comparison_operators_list().join(",")
        )))
    }
}

pub fn validateJoin(join: &QueryJoin) -> Result<(), RequestQueryException> {
    if join.field.trim().is_empty() {
        return Err(RequestQueryException::new(
            "Invalid join field. String expected",
        ));
    }
    if let Some(select) = &join.select
        && select.iter().any(|field| field.is_empty())
    {
        return Err(RequestQueryException::new(
            "Invalid join select. Array of strings expected",
        ));
    }
    Ok(())
}

pub fn validateSort(sort: &QuerySort) -> Result<(), RequestQueryException> {
    if sort.field.trim().is_empty() {
        return Err(RequestQueryException::new(
            "Invalid sort field. String expected",
        ));
    }
    let order = sort.order.to_string();
    if SORT_ORDERS_LIST.iter().any(|candidate| candidate == &order) {
        Ok(())
    } else {
        Err(RequestQueryException::new(format!(
            "Invalid sort order. {} expected",
            SORT_ORDERS_LIST.join(",")
        )))
    }
}

pub fn validateNumeric(val: f64, num: &str) -> Result<(), RequestQueryException> {
    if val.is_finite() {
        Ok(())
    } else {
        Err(RequestQueryException::new(format!(
            "Invalid {num}. Number expected"
        )))
    }
}

pub fn validateParamOption(
    options: &ParamsOptions,
    name: &str,
) -> Result<(), RequestQueryException> {
    let Some(option) = options.get(name) else {
        return Err(RequestQueryException::new("Invalid param option in Crud"));
    };

    if option.disabled.unwrap_or(false) {
        return Ok(());
    }

    if option.field.is_none() || option.type_.is_none() {
        Err(RequestQueryException::new("Invalid param option in Crud"))
    } else {
        Ok(())
    }
}

pub fn validateUUID(str_: &str, name: &str) -> Result<(), RequestQueryException> {
    fn is_hex_segment(value: &str, len: usize) -> bool {
        value.len() == len && value.bytes().all(|b| b.is_ascii_hexdigit())
    }

    let parts: Vec<&str> = str_.split('-').collect();
    let valid = parts.len() == 5
        && is_hex_segment(parts[0], 8)
        && is_hex_segment(parts[1], 4)
        && is_hex_segment(parts[2], 4)
        && is_hex_segment(parts[3], 4)
        && is_hex_segment(parts[4], 12);

    if valid {
        Ok(())
    } else {
        Err(RequestQueryException::new(format!(
            "Invalid param {name}. UUID string expected"
        )))
    }
}
