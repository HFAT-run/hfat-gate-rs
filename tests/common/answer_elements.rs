//! How many list elements an answer holds, so that the public canary can tell a list read that
//! decoded something from one that decoded nothing.

use serde_json::Value;

/// How many elements of a list `body` holds, or `None` when it is not JSON.
///
/// - a list answer is a root array, or an object whose members named in `list_members` are arrays
///   (`data` in `{"code":0,"data":[...]}`). Its elements are those arrays together.
/// - every other answer is one record, whatever it holds, so an order book with two empty sides
///   and the `{}` of a ping count one.
///
/// Why the caller names the members: the shape of `{"code":0,"data":[]}` is that of a record with
/// one empty list, and only the venue knows which of the two it sends.
pub fn answer_elements(body: &[u8], list_members: &[&str]) -> Option<usize> {
    match serde_json::from_slice::<Value>(body).ok()? {
        Value::Array(elements) => Some(elements.len()),
        Value::Object(members) => {
            let lists: Vec<usize> = list_members
                .iter()
                .filter_map(|name| members.get(*name)?.as_array())
                .map(Vec::len)
                .collect();
            Some(if lists.is_empty() {
                1
            } else {
                lists.iter().sum()
            })
        }
        Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_) => Some(1),
    }
}
